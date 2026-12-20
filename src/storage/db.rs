use anyhow::{Context, Result};
use chrono::Utc;
use rusqlite::{Connection, params};
use std::fs;
use std::path::{Path, PathBuf};

use super::config::data_dir;

#[derive(Debug, Clone)]
pub struct ConversationSummary {
    pub id: i64,
    pub title: String,
    pub provider_id: String,
    pub model: String,
    pub updated_at: String,
    pub pinned: bool,
    pub parent_conversation_id: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct ChatMessage {
    pub id: i64,
    pub conversation_id: i64,
    pub role: String,
    pub content: String,
    pub model: Option<String>,
    pub stats_json: Option<String>,
    pub created_at: String,
}

pub struct HistoryDb {
    conn: Connection,
}

impl HistoryDb {
    pub fn open_default() -> Result<Self> {
        let dir = data_dir();
        fs::create_dir_all(&dir)?;
        Self::open(&dir.join("history.db"))
    }

    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)
            .with_context(|| format!("failed to open sqlite db {}", path.display()))?;
        let db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    pub fn db_path() -> PathBuf {
        data_dir().join("history.db")
    }

    fn init_schema(&self) -> Result<()> {
        self.conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA journal_mode = WAL;
             PRAGMA busy_timeout = 5000;
             CREATE TABLE IF NOT EXISTS conversations (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 title TEXT NOT NULL,
                 provider_id TEXT NOT NULL,
                 model TEXT NOT NULL,
                 created_at TEXT NOT NULL,
                 updated_at TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS messages (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 conversation_id INTEGER NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
                 role TEXT NOT NULL,
                 content TEXT NOT NULL,
                 model TEXT,
                 stats_json TEXT,
                 created_at TEXT NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_messages_conv ON messages(conversation_id, id);",
        )?;
        let mut has_model = false;
        let mut has_stats = false;
        {
            let mut stmt = self.conn.prepare("PRAGMA table_info(messages)")?;
            let cols = stmt.query_map([], |row| row.get::<_, String>(1))?;
            for name in cols.flatten() {
                if name == "model" {
                    has_model = true;
                } else if name == "stats_json" {
                    has_stats = true;
                }
            }
        }
        if !has_model {
            self.conn
                .execute("ALTER TABLE messages ADD COLUMN model TEXT", [])?;
        }
        if !has_stats {
            self.conn
                .execute("ALTER TABLE messages ADD COLUMN stats_json TEXT", [])?;
        }
        let mut has_pinned = false;
        let mut has_parent = false;
        {
            let mut stmt = self.conn.prepare("PRAGMA table_info(conversations)")?;
            let cols = stmt.query_map([], |row| row.get::<_, String>(1))?;
            for name in cols.flatten() {
                if name == "pinned" {
                    has_pinned = true;
                } else if name == "parent_conversation_id" {
                    has_parent = true;
                }
            }
        }
        if !has_pinned {
            self.conn.execute(
                "ALTER TABLE conversations ADD COLUMN pinned INTEGER NOT NULL DEFAULT 0",
                [],
            )?;
        }
        if !has_parent {
            self.conn.execute(
                "ALTER TABLE conversations ADD COLUMN parent_conversation_id INTEGER",
                [],
            )?;
        }
        let mut has_sync_id = false;
        {
            let mut stmt = self.conn.prepare("PRAGMA table_info(conversations)")?;
            let cols = stmt.query_map([], |row| row.get::<_, String>(1))?;
            for name in cols.flatten() {
                if name == "sync_id" {
                    has_sync_id = true;
                }
            }
        }
        if !has_sync_id {
            self.conn
                .execute("ALTER TABLE conversations ADD COLUMN sync_id TEXT", [])?;
        }
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS sync_tombstones (
                sync_id TEXT PRIMARY KEY,
                deleted_at TEXT NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_conversations_sync_id ON conversations(sync_id);",
        )?;
        // Backfill missing sync_id values on existing local chats so E2EE sync is lossless.
        let missing_ids: Vec<i64> = {
            let mut stmt = self
                .conn
                .prepare("SELECT id FROM conversations WHERE sync_id IS NULL OR sync_id = ''")?;
            let mut out = Vec::new();
            for row in stmt.query_map([], |r| r.get::<_, i64>(0))? {
                out.push(row?);
            }
            out
        };
        for cid in missing_ids {
            let sid = crate::telemetry::generate_uuid_v4();
            self.conn.execute(
                "UPDATE conversations SET sync_id = ?1 WHERE id = ?2",
                params![sid, cid],
            )?;
        }
        Ok(())
    }

    pub fn checkpoint_wal(&self) {
        let _ = self.conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
    }

    pub fn create_conversation(
        &self,
        title: &str,
        provider_id: &str,
        model: &str,
    ) -> Result<i64> {
        let now = Utc::now().to_rfc3339();
        let sync_id = crate::telemetry::generate_uuid_v4();
        self.conn.execute(
            "INSERT INTO conversations (title, provider_id, model, created_at, updated_at, sync_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![title, provider_id, model, now, now, sync_id],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn get_conversation(&self, id: i64) -> Result<Option<ConversationSummary>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, provider_id, model, updated_at, pinned, parent_conversation_id
             FROM conversations WHERE id = ?1",
        )?;
        let mut rows = stmt.query_map(params![id], map_summary)?;
        Ok(rows.next().transpose()?)
    }

    pub fn rename_conversation(&self, id: i64, title: &str) -> Result<()> {
        let clean = title.trim();
        if clean.is_empty() {
            return Ok(());
        }
        self.conn.execute(
            "UPDATE conversations SET title = ?1 WHERE id = ?2",
            params![clean, id],
        )?;
        Ok(())
    }

    pub fn set_conversation_pinned(&self, id: i64, pinned: bool) -> Result<()> {
        self.conn.execute(
            "UPDATE conversations SET pinned = ?1 WHERE id = ?2",
            params![if pinned { 1i64 } else { 0i64 }, id],
        )?;
        Ok(())
    }

    pub fn update_conversation_meta(
        &self,
        id: i64,
        title: Option<&str>,
        provider_id: &str,
        model: &str,
    ) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        if let Some(t) = title {
            self.conn.execute(
                "UPDATE conversations SET title = ?1, provider_id = ?2, model = ?3, updated_at = ?4 WHERE id = ?5",
                params![t, provider_id, model, now, id],
            )?;
        } else {
            self.conn.execute(
                "UPDATE conversations SET provider_id = ?1, model = ?2, updated_at = ?3 WHERE id = ?4",
                params![provider_id, model, now, id],
            )?;
        }
        Ok(())
    }

    pub fn add_message(&self, conversation_id: i64, role: &str, content: &str) -> Result<i64> {
        self.add_message_with_meta(conversation_id, role, content, None, None)
    }

    pub fn add_message_with_meta(
        &self,
        conversation_id: i64,
        role: &str,
        content: &str,
        model: Option<&str>,
        stats_json: Option<&str>,
    ) -> Result<i64> {
        let now = Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO messages (conversation_id, role, content, model, stats_json, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![conversation_id, role, content, model, stats_json, now],
        )?;
        let msg_id = self.conn.last_insert_rowid();
        self.conn.execute(
            "UPDATE conversations SET updated_at = ?1 WHERE id = ?2",
            params![now, conversation_id],
        )?;
        Ok(msg_id)
    }

    pub fn upsert_regenerated_assistant(
        &self,
        conversation_id: i64,
        content: &str,
        model: Option<&str>,
        stats_json: Option<&str>,
    ) -> Result<i64> {
        let _ = self.delete_last_message_if_role(conversation_id, "assistant");
        self.add_message_with_meta(conversation_id, "assistant", content, model, stats_json)
    }

    pub fn list_conversations(&self, query: &str) -> Result<Vec<ConversationSummary>> {
        let (rows, _) = self.list_conversations_paged(query, 100, 0)?;
        Ok(rows)
    }

    /// Queries conversations (including message bodies when `query` is non-empty) with pagination.
    /// Returns `(page, has_more)`.
    pub fn list_conversations_paged(
        &self,
        query: &str,
        limit: usize,
        offset: usize,
    ) -> Result<(Vec<ConversationSummary>, bool)> {
        let trimmed = query.trim();
        let fetch_limit = limit.clamp(1, 200) as i64 + 1;
        let offset_i = offset as i64;
        let mut out = Vec::new();
        if trimmed.is_empty() {
            let mut stmt = self.conn.prepare(
                "SELECT id, title, provider_id, model, updated_at, pinned, parent_conversation_id
                 FROM conversations
                 ORDER BY pinned DESC, updated_at DESC, id DESC
                 LIMIT ?1 OFFSET ?2",
            )?;
            let rows = stmt.query_map(params![fetch_limit, offset_i], map_summary)?;
            for r in rows {
                out.push(r?);
            }
        } else {
            let pattern = format!("%{trimmed}%");
            let mut stmt = self.conn.prepare(
                "SELECT DISTINCT c.id, c.title, c.provider_id, c.model, c.updated_at, c.pinned, c.parent_conversation_id
                 FROM conversations c
                 LEFT JOIN messages m ON m.conversation_id = c.id
                 WHERE c.title LIKE ?1 OR m.content LIKE ?1
                 ORDER BY c.pinned DESC, c.updated_at DESC, c.id DESC
                 LIMIT ?2 OFFSET ?3",
            )?;
            let rows = stmt.query_map(params![pattern, fetch_limit, offset_i], map_summary)?;
            for r in rows {
                out.push(r?);
            }
        }
        let max_len = limit.clamp(1, 200);
        let has_more = out.len() > max_len;
        if has_more {
            out.truncate(max_len);
        }
        Ok((out, has_more))
    }

    pub fn get_messages(&self, conversation_id: i64) -> Result<Vec<ChatMessage>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, conversation_id, role, content, model, stats_json, created_at
             FROM messages
             WHERE conversation_id = ?1
             ORDER BY id ASC",
        )?;
        let rows = stmt.query_map(params![conversation_id], |row| {
            Ok(ChatMessage {
                id: row.get(0)?,
                conversation_id: row.get(1)?,
                role: row.get(2)?,
                content: row.get(3)?,
                model: row.get(4)?,
                stats_json: row.get(5)?,
                created_at: row.get(6)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    /// Returns up to `limit` most recent user messages in chronological `(id, content)` order.
    pub fn recent_user_messages(&self, limit: usize) -> Result<Vec<(i64, String)>> {
        let lim = limit.clamp(1, 500) as i64;
        let mut stmt = self.conn.prepare(
            "SELECT id, content FROM messages WHERE role = 'user' ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![lim], |row| Ok((row.get(0)?, row.get(1)?)))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        out.reverse();
        Ok(out)
    }

    /// Counts user messages stored with `id > after_id`.
    pub fn count_user_messages_since(&self, after_id: i64) -> Result<usize> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM messages WHERE role = 'user' AND id > ?1",
            params![after_id],
            |row| row.get(0),
        )?;
        Ok(count.max(0) as usize)
    }

    /// Copies the first `keep` messages of `source` into a new conversation titled `title`
    /// (one transaction) and returns its id. The original chat is left untouched, so editing an
    /// earlier prompt never destroys the replies that followed it.
    pub fn branch_conversation(&self, source: i64, keep: usize, title: &str) -> Result<i64> {
        let src = self
            .get_conversation(source)?
            .context("conversation to branch from no longer exists")?;
        let msgs = self.get_messages(source)?;
        let tx = self.conn.unchecked_transaction()?;
        let new_id = self.create_conversation(title, &src.provider_id, &src.model)?;
        self.conn.execute(
            "UPDATE conversations SET parent_conversation_id = ?1 WHERE id = ?2",
            params![source, new_id],
        )?;
        for m in msgs.into_iter().take(keep) {
            self.add_message_with_meta(
                new_id,
                &m.role,
                &m.content,
                m.model.as_deref(),
                m.stats_json.as_deref(),
            )?;
        }
        tx.commit()?;
        Ok(new_id)
    }

    pub fn delete_conversation(&self, id: i64) -> Result<()> {
        let sync_id: Option<String> = self
            .conn
            .query_row(
                "SELECT sync_id FROM conversations WHERE id = ?1",
                params![id],
                |r| r.get(0),
            )
            .ok();
        if let Some(sid) = sync_id.filter(|s| !s.trim().is_empty()) {
            let now = Utc::now().to_rfc3339();
            let _ = self.conn.execute(
                "INSERT INTO sync_tombstones (sync_id, deleted_at) VALUES (?1, ?2)
                 ON CONFLICT(sync_id) DO UPDATE SET deleted_at = excluded.deleted_at",
                params![sid, now],
            );
        }
        self.conn
            .execute("DELETE FROM conversations WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn export_conversations_for_sync(&self) -> Result<Vec<SyncedConversation>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, COALESCE(sync_id, ''), title, provider_id, model, updated_at, pinned
             FROM conversations
             ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, i64>(6).unwrap_or(0) != 0,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (id, mut sync_id, title, provider_id, model, updated_at, pinned) = row?;
            if sync_id.trim().is_empty() {
                sync_id = crate::telemetry::generate_uuid_v4();
                let _ = self.conn.execute(
                    "UPDATE conversations SET sync_id = ?1 WHERE id = ?2",
                    params![sync_id, id],
                );
            }
            let messages = self
                .get_messages(id)?
                .into_iter()
                .map(|m| SyncedMessage {
                    role: m.role,
                    content: m.content,
                    model: m.model,
                    stats_json: m.stats_json,
                    created_at: m.created_at,
                })
                .collect();
            out.push(SyncedConversation {
                sync_id,
                title,
                provider_id,
                model,
                updated_at,
                pinned,
                messages,
            });
        }
        Ok(out)
    }

    pub fn list_sync_tombstones(&self) -> Result<Vec<(String, String)>> {
        let mut stmt = self
            .conn
            .prepare("SELECT sync_id, deleted_at FROM sync_tombstones")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn import_synced_conversation(&self, remote: &SyncedConversation) -> Result<()> {
        let existing: Option<(i64, String)> = self
            .conn
            .query_row(
                "SELECT id, updated_at FROM conversations WHERE sync_id = ?1",
                params![remote.sync_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .ok();

        let tx = self.conn.unchecked_transaction()?;
        if let Some((local_id, local_updated_at)) = existing {
            let local_msg_cnt = self.get_messages(local_id)?.len();
            if local_updated_at == remote.updated_at && local_msg_cnt == remote.messages.len() {
                tx.commit()?;
                return Ok(());
            }
            if local_updated_at > remote.updated_at && local_msg_cnt != remote.messages.len() {
                // Concurrent local edit is newer -> preserve remote copy as conflict branch.
                let branch_title = format!("{} (cloud branch)", remote.title);
                let branch_sid = crate::telemetry::generate_uuid_v4();
                tx.execute(
                    "INSERT INTO conversations (title, provider_id, model, created_at, updated_at, pinned, parent_conversation_id, sync_id)
                     VALUES (?1, ?2, ?3, ?4, ?4, 0, ?5, ?6)",
                    params![
                        branch_title,
                        remote.provider_id,
                        remote.model,
                        remote.updated_at,
                        local_id,
                        branch_sid
                    ],
                )?;
                let new_id = self.conn.last_insert_rowid();
                for m in &remote.messages {
                    tx.execute(
                        "INSERT INTO messages (conversation_id, role, content, model, stats_json, created_at)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                        params![new_id, m.role, m.content, m.model, m.stats_json, m.created_at],
                    )?;
                }
                tx.commit()?;
                return Ok(());
            }
            tx.execute(
                "UPDATE conversations SET title = ?1, provider_id = ?2, model = ?3, updated_at = ?4, pinned = ?5 WHERE id = ?6",
                params![
                    remote.title,
                    remote.provider_id,
                    remote.model,
                    remote.updated_at,
                    if remote.pinned { 1i64 } else { 0i64 },
                    local_id
                ],
            )?;
            tx.execute(
                "DELETE FROM messages WHERE conversation_id = ?1",
                params![local_id],
            )?;
            for m in &remote.messages {
                tx.execute(
                    "INSERT INTO messages (conversation_id, role, content, model, stats_json, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![local_id, m.role, m.content, m.model, m.stats_json, m.created_at],
                )?;
            }
        } else {
            tx.execute(
                "INSERT INTO conversations (title, provider_id, model, created_at, updated_at, pinned, sync_id)
                 VALUES (?1, ?2, ?3, ?4, ?4, ?5, ?6)",
                params![
                    remote.title,
                    remote.provider_id,
                    remote.model,
                    remote.updated_at,
                    if remote.pinned { 1i64 } else { 0i64 },
                    remote.sync_id
                ],
            )?;
            let new_id = self.conn.last_insert_rowid();
            for m in &remote.messages {
                tx.execute(
                    "INSERT INTO messages (conversation_id, role, content, model, stats_json, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![new_id, m.role, m.content, m.model, m.stats_json, m.created_at],
                )?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn apply_synced_tombstone(&self, sync_id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM conversations WHERE sync_id = ?1", params![sync_id])?;
        self.conn
            .execute("DELETE FROM sync_tombstones WHERE sync_id = ?1", params![sync_id])?;
        Ok(())
    }

    pub fn delete_last_message_if_role(&self, conversation_id: i64, role: &str) -> Result<bool> {
        let last: Option<(i64, String)> = self
            .conn
            .query_row(
                "SELECT id, role FROM messages WHERE conversation_id = ?1 ORDER BY id DESC LIMIT 1",
                params![conversation_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .ok();
        if let Some((msg_id, msg_role)) = last {
            if msg_role == role {
                self.conn
                    .execute("DELETE FROM messages WHERE id = ?1", params![msg_id])?;
                return Ok(true);
            }
        }
        Ok(false)
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SyncedMessage {
    pub role: String,
    pub content: String,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub stats_json: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SyncedConversation {
    pub sync_id: String,
    pub title: String,
    pub provider_id: String,
    pub model: String,
    pub updated_at: String,
    #[serde(default)]
    pub pinned: bool,
    pub messages: Vec<SyncedMessage>,
}

fn map_summary(row: &rusqlite::Row<'_>) -> rusqlite::Result<ConversationSummary> {
    Ok(ConversationSummary {
        id: row.get(0)?,
        title: row.get(1)?,
        provider_id: row.get(2)?,
        model: row.get(3)?,
        updated_at: row.get(4)?,
        pinned: row.get::<_, i64>(5).unwrap_or(0) != 0,
        parent_conversation_id: row.get(6).unwrap_or(None),
    })
}

pub fn derive_title_from_prompt(prompt: &str) -> String {
    let parts = crate::attachments::extract_prompt_parts(prompt);
    let source = parts.text.trim();
    if source.is_empty() {
        if let Some(first_img) = parts.images.first() {
            let label = format!("Image: {}", first_img.filename);
            return if label.chars().count() <= 48 {
                label
            } else {
                format!("{}…", label.chars().take(47).collect::<String>())
            };
        }
    }
    let cleaned = source
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with("```"))
        .unwrap_or(source);
    let stripped = cleaned
        .trim_start_matches(|c: char| matches!(c, '#' | '>' | '-' | '*' | '`'))
        .trim();
    let single_line: String = stripped
        .replace('`', "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if single_line.is_empty() {
        return "New Chat".to_string();
    }
    if single_line.chars().count() <= 48 {
        return single_line;
    }
    let prefix: String = single_line.chars().take(48).collect();
    let cut = prefix
        .rfind(' ')
        .filter(|&idx| idx >= 24)
        .map(|idx| prefix[..idx].trim_end())
        .unwrap_or(prefix.trim_end());
    format!("{cut}…")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crud_and_search_work() {
        let db = HistoryDb::open(Path::new(":memory:")).unwrap();
        let c1 = db
            .create_conversation("Find directory in Linux", "openai", "gpt-4o-mini")
            .unwrap();
        db.add_message(c1, "user", "how to find a directory inside linux")
            .unwrap();
        db.add_message(c1, "assistant", "Use `find / -type d -name dirname`.")
            .unwrap();

        let c2 = db
            .create_conversation("Rust async", "anthropic", "claude-sonnet-4")
            .unwrap();
        db.add_message(c2, "user", "explain tokio spawn").unwrap();

        let all = db.list_conversations("").unwrap();
        assert_eq!(all.len(), 2);

        let search_msg = db.list_conversations("find / -type d").unwrap();
        assert_eq!(search_msg.len(), 1);
        assert_eq!(search_msg[0].id, c1);

        let msgs = db.get_messages(c1).unwrap();
        assert_eq!(msgs.len(), 2);
        assert_eq!(msgs[0].role, "user");

        assert!(db.delete_last_message_if_role(c1, "assistant").unwrap());
        assert!(!db.delete_last_message_if_role(c1, "assistant").unwrap());
        assert_eq!(db.get_messages(c1).unwrap().len(), 1);

        db.delete_conversation(c1).unwrap();
        assert_eq!(db.list_conversations("").unwrap().len(), 1);
    }

    #[test]
    fn branching_copies_a_prefix_and_keeps_the_original() {
        let db = HistoryDb::open(Path::new(":memory:")).unwrap();
        let c = db.create_conversation("Topic", "openai", "gpt").unwrap();
        db.add_message(c, "user", "q1").unwrap();
        db.add_message_with_meta(c, "assistant", "a1", Some("gpt"), Some("{}"))
            .unwrap();
        db.add_message(c, "user", "q2").unwrap();
        db.add_message(c, "assistant", "a2").unwrap();

        let b = db.branch_conversation(c, 2, "Topic (branch)").unwrap();
        let copied = db.get_messages(b).unwrap();
        assert_eq!(copied.len(), 2);
        assert_eq!(copied[1].content, "a1");
        assert_eq!(copied[1].model.as_deref(), Some("gpt"));
        assert_eq!(db.get_messages(c).unwrap().len(), 4);
        let b_meta = db.get_conversation(b).unwrap().unwrap();
        assert_eq!(b_meta.title, "Topic (branch)");
        assert_eq!(b_meta.parent_conversation_id, Some(c));
        assert!(db.branch_conversation(9999, 1, "x").is_err());

        // Rename & pin ordering
        db.rename_conversation(c, "Renamed Topic").unwrap();
        assert_eq!(db.get_conversation(c).unwrap().unwrap().title, "Renamed Topic");
        db.set_conversation_pinned(c, true).unwrap();
        let listed = db.list_conversations("").unwrap();
        assert_eq!(listed[0].id, c);
        assert!(listed[0].pinned);
        assert_eq!(
            derive_title_from_prompt("## `How to` debug systemd units cleanly"),
            "How to debug systemd units cleanly"
        );
    }

    #[test]
    fn paged_history_and_body_search_beyond_limit() {
        let db = HistoryDb::open(Path::new(":memory:")).unwrap();
        let old = db.create_conversation("Archive Note", "p", "m").unwrap();
        db.add_message(old, "assistant", "needle-in-old-body-token-999")
            .unwrap();
        for i in 0..105 {
            let id = db
                .create_conversation(&format!("Recent #{i}"), "p", "m")
                .unwrap();
            db.add_message(id, "user", "routine chat").unwrap();
        }
        let (page1, has_more1) = db.list_conversations_paged("", 50, 0).unwrap();
        assert_eq!(page1.len(), 50);
        assert!(has_more1);
        let (page3, has_more3) = db.list_conversations_paged("", 50, 100).unwrap();
        assert_eq!(page3.len(), 6);
        assert!(!has_more3);

        let (found, more_found) = db
            .list_conversations_paged("needle-in-old-body-token-999", 50, 0)
            .unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, old);
        assert!(!more_found);
    }

    #[test]
    fn recent_user_messages_and_counts_since_id() {
        let db = HistoryDb::open(Path::new(":memory:")).unwrap();
        let c = db.create_conversation("Chat", "p", "m").unwrap();
        db.add_message(c, "user", "first").unwrap();
        db.add_message(c, "assistant", "reply 1").unwrap();
        db.add_message(c, "user", "second").unwrap();
        db.add_message(c, "user", "third").unwrap();

        let recent = db.recent_user_messages(2).unwrap();
        assert_eq!(recent.len(), 2);
        assert_eq!(recent[0].1, "second");
        assert_eq!(recent[1].1, "third");
        assert!(recent[0].0 < recent[1].0);

        assert_eq!(db.count_user_messages_since(0).unwrap(), 3);
        assert_eq!(db.count_user_messages_since(recent[0].0).unwrap(), 1);
        assert_eq!(db.count_user_messages_since(recent[1].0).unwrap(), 0);
    }
}
