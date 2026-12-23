//! Cloud Phase 2: Zero-Knowledge End-to-End Encrypted (E2EE) Cross-Device Sync.
//!
//! Uses `PBKDF2-HMAC-SHA256` (210,000 rounds via `ring::pbkdf2`) with the user's sync
//! passphrase and per-account server KDF salt to derive a local 256-bit master encryption key,
//! then encrypts/decrypts conversations and non-secret preferences with `AES-256-GCM`
//! (random 96-bit nonce + AAD binding `(user_id, record_kind, record_id)`).
//!
//! The cloud server (`hyprpilot-telemetry-server`) receives **only ciphertext**, never API keys
//! or plaintext prompts/replies.

use anyhow::{Context, Result, bail};
use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use ring::{
    aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey},
    pbkdf2,
    rand::{SecureRandom, SystemRandom},
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::num::NonZeroU32;
use std::time::Duration;

use crate::storage::config::{AppConfig, PortalEntry};
use crate::storage::db::{HistoryDb, SyncedConversation};

const KDF_ROUNDS: u32 = 210_000;
const PORTABLE_SETTINGS_RECORD_ID: &str = "portable_prefs";

fn default_true_sync() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortableSettingsSync {
    pub default_view: String,
    pub active_provider_id: String,
    pub active_portal_id: String,
    pub web_search_enabled: bool,
    pub smart_context: bool,
    #[serde(default = "default_true_sync")]
    pub workspace_context: bool,
    #[serde(default = "default_true_sync")]
    pub adaptive_profile: bool,
    #[serde(default)]
    pub failover_provider_order: Vec<String>,
    pub theme_mode: String,
    pub custom_system_prompt: String,
    pub portals: Vec<PortalEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_profile: Option<crate::profile::UserProfile>,
}

impl PortableSettingsSync {
    pub fn from_config(cfg: &AppConfig) -> Self {
        Self::from_config_and_profile(cfg, None)
    }

    pub fn from_config_and_profile(
        cfg: &AppConfig,
        user_profile: Option<crate::profile::UserProfile>,
    ) -> Self {
        Self {
            default_view: cfg.default_view.clone(),
            active_provider_id: cfg.active_provider_id.clone(),
            active_portal_id: cfg.active_portal_id.clone(),
            web_search_enabled: cfg.web_search_enabled,
            smart_context: cfg.smart_context,
            workspace_context: cfg.workspace_context,
            adaptive_profile: cfg.adaptive_profile,
            failover_provider_order: cfg.failover_provider_order.clone(),
            theme_mode: cfg.theme_mode.clone(),
            custom_system_prompt: cfg.custom_system_prompt.clone(),
            portals: cfg.portals.clone(),
            user_profile,
        }
    }

    pub fn apply_to(&self, cfg: &mut AppConfig) {
        cfg.default_view = self.default_view.clone();
        cfg.active_provider_id = self.active_provider_id.clone();
        cfg.active_portal_id = self.active_portal_id.clone();
        cfg.web_search_enabled = self.web_search_enabled;
        cfg.smart_context = self.smart_context;
        cfg.workspace_context = self.workspace_context;
        cfg.adaptive_profile = self.adaptive_profile;
        cfg.failover_provider_order = self.failover_provider_order.clone();
        cfg.theme_mode = self.theme_mode.clone();
        cfg.custom_system_prompt = self.custom_system_prompt.clone();
        if !self.portals.is_empty() {
            cfg.portals = self.portals.clone();
        }
    }
}

/// Merges a decrypted remote `UserProfile` with the local copy, keeping the newer snapshot and
/// never discarding non-empty `user_notes` when the other side is empty.
pub fn merge_synced_profile(
    local: Option<crate::profile::UserProfile>,
    remote: &crate::profile::UserProfile,
) -> crate::profile::UserProfile {
    let Some(mut loc) = local else {
        return remote.clone();
    };
    if remote.updated_at_unix > loc.updated_at_unix {
        let mut merged = remote.clone();
        if merged.user_notes.trim().is_empty() && !loc.user_notes.trim().is_empty() {
            merged.user_notes = loc.user_notes;
        }
        merged
    } else {
        if loc.user_notes.trim().is_empty() && !remote.user_notes.trim().is_empty() {
            loc.user_notes = remote.user_notes.clone();
        }
        loc
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedSyncRecord {
    pub record_kind: String,
    pub record_id: String,
    pub lamport_ts: i64,
    pub ciphertext_b64: String,
    pub nonce_b64: String,
    #[serde(default)]
    pub deleted: bool,
    #[serde(default)]
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SyncAuthResponse {
    pub user_id: String,
    pub username: String,
    pub kdf_salt_b64: String,
    pub access_token: String,
}

#[derive(Debug, Clone, Deserialize)]
struct SyncPullResponse {
    server_ts: i64,
    records: Vec<EncryptedSyncRecord>,
    #[allow(dead_code)]
    has_more: bool,
}

#[derive(Debug, Clone, Deserialize)]
struct SyncPushResponse {
    accepted: usize,
    server_ts: i64,
}

#[derive(Debug, Clone)]
pub struct SyncReport {
    pub pushed: usize,
    pub pulled: usize,
    pub server_ts: i64,
}

pub fn resolve_sync_endpoint(cfg: &AppConfig) -> String {
    let raw = if !cfg.sync_endpoint.trim().is_empty() {
        cfg.sync_endpoint.trim()
    } else if !cfg.telemetry_endpoint.trim().is_empty() {
        cfg.telemetry_endpoint.trim()
    } else {
        crate::telemetry::DEFAULT_TELEMETRY_ENDPOINT
    };
    raw.trim_end_matches('/').to_string()
}

pub fn derive_master_key(passphrase: &str, kdf_salt_b64: &str) -> Result<[u8; 32]> {
    if passphrase.is_empty() {
        bail!("Sync passphrase must not be empty");
    }
    let raw_salt = B64
        .decode(kdf_salt_b64.trim().as_bytes())
        .context("invalid KDF salt from server")?;
    let mut domain_salt = Vec::with_capacity(18 + raw_salt.len());
    domain_salt.extend_from_slice(b"hyprpilot-e2ee-v1:");
    domain_salt.extend_from_slice(&raw_salt);

    let mut key = [0u8; 32];
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        NonZeroU32::new(KDF_ROUNDS).unwrap(),
        &domain_salt,
        passphrase.as_bytes(),
        &mut key,
    );
    Ok(key)
}

pub fn decode_master_key(key_b64: &str) -> Result<[u8; 32]> {
    let bytes = B64
        .decode(key_b64.trim().as_bytes())
        .context("invalid cached sync master key")?;
    if bytes.len() != 32 {
        bail!("unexpected sync key length");
    }
    let mut out = [0u8; 32];
    out.copy_from_slice(&bytes);
    Ok(out)
}

pub fn encrypt_json<T: Serialize>(key: &[u8; 32], aad_str: &str, value: &T) -> Result<(String, String)> {
    let mut plaintext = serde_json::to_vec(value)?;
    let mut nonce_bytes = [0u8; 12];
    SystemRandom::new()
        .fill(&mut nonce_bytes)
        .map_err(|_| anyhow::anyhow!("CSPRNG failure generating AES nonce"))?;

    let unbound = UnboundKey::new(&AES_256_GCM, key)
        .map_err(|_| anyhow::anyhow!("failed to initialize AES-256-GCM key"))?;
    let aead = LessSafeKey::new(unbound);
    let nonce = Nonce::assume_unique_for_key(nonce_bytes);
    aead.seal_in_place_append_tag(nonce, Aad::from(aad_str.as_bytes()), &mut plaintext)
        .map_err(|_| anyhow::anyhow!("AES-256-GCM encryption failed"))?;

    Ok((B64.encode(plaintext), B64.encode(nonce_bytes)))
}

pub fn decrypt_json<T: DeserializeOwned>(
    key: &[u8; 32],
    aad_str: &str,
    ciphertext_b64: &str,
    nonce_b64: &str,
) -> Result<T> {
    let mut buf = B64
        .decode(ciphertext_b64.trim().as_bytes())
        .context("invalid base64 ciphertext")?;
    let nonce_raw = B64
        .decode(nonce_b64.trim().as_bytes())
        .context("invalid base64 nonce")?;
    let nonce = Nonce::try_assume_unique_for_key(&nonce_raw)
        .map_err(|_| anyhow::anyhow!("invalid 96-bit AES-GCM nonce"))?;

    let unbound = UnboundKey::new(&AES_256_GCM, key)
        .map_err(|_| anyhow::anyhow!("failed to initialize AES-256-GCM key"))?;
    let aead = LessSafeKey::new(unbound);
    let plaintext = aead
        .open_in_place(nonce, Aad::from(aad_str.as_bytes()), &mut buf)
        .map_err(|_| anyhow::anyhow!("decryption failed — wrong sync passphrase or tampered data"))?;

    serde_json::from_slice(plaintext).context("invalid JSON inside decrypted sync record")
}

fn device_label() -> String {
    let env = crate::context::detect_environment();
    format!("{}-{}", env.os_family, env.arch)
}

pub fn register_account_blocking(
    cfg: &mut AppConfig,
    username: &str,
    password: &str,
    passphrase: &str,
) -> Result<SyncAuthResponse> {
    auth_account_blocking(cfg, "/v1/auth/register", username, password, passphrase)
}

pub fn login_account_blocking(
    cfg: &mut AppConfig,
    username: &str,
    password: &str,
    passphrase: &str,
) -> Result<SyncAuthResponse> {
    auth_account_blocking(cfg, "/v1/auth/login", username, password, passphrase)
}

fn auth_account_blocking(
    cfg: &mut AppConfig,
    route: &str,
    username: &str,
    password: &str,
    passphrase: &str,
) -> Result<SyncAuthResponse> {
    let endpoint = resolve_sync_endpoint(cfg);
    let effective_pass = if passphrase.trim().is_empty() {
        password
    } else {
        passphrase
    };
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let resp: SyncAuthResponse = rt.block_on(async {
        let client = reqwest::Client::builder()
            .user_agent(format!("HyprPilot/{}", crate::APP_VERSION))
            .timeout(Duration::from_secs(15))
            .build()?;
        let r = client
            .post(format!("{endpoint}{route}"))
            .json(&serde_json::json!({
                "username": username.trim(),
                "password": password,
                "device_name": device_label(),
            }))
            .send()
            .await
            .context("failed to reach HyprPilot cloud server")?;
        if !r.status().is_success() {
            let code = r.status();
            let txt = r.text().await.unwrap_or_default();
            bail!("{txt} (HTTP {code})");
        }
        r.json::<SyncAuthResponse>()
            .await
            .context("invalid auth response from cloud server")
    })?;

    let master_key = derive_master_key(effective_pass, &resp.kdf_salt_b64)?;
    cfg.sync_enabled = true;
    cfg.sync_endpoint = endpoint;
    cfg.sync_username = resp.username.clone();
    cfg.sync_user_id = resp.user_id.clone();
    cfg.sync_kdf_salt_b64 = resp.kdf_salt_b64.clone();
    cfg.sync_access_token = resp.access_token.clone();
    cfg.sync_key_b64 = B64.encode(master_key);
    cfg.sync_cursor = 0;
    cfg.save()?;
    Ok(resp)
}

pub fn logout_account_blocking(cfg: &mut AppConfig) -> Result<()> {
    let endpoint = resolve_sync_endpoint(cfg);
    let tok = cfg.sync_access_token.clone();
    if !tok.is_empty() {
        if let Ok(rt) = tokio::runtime::Builder::new_current_thread().enable_all().build() {
            let _ = rt.block_on(async {
                let client = reqwest::Client::builder()
                    .timeout(Duration::from_secs(6))
                    .build()?;
                let _ = client
                    .post(format!("{endpoint}/v1/auth/logout"))
                    .bearer_auth(tok)
                    .send()
                    .await;
                Ok::<(), anyhow::Error>(())
            });
        }
    }
    cfg.sync_enabled = false;
    cfg.sync_username.clear();
    cfg.sync_user_id.clear();
    cfg.sync_kdf_salt_b64.clear();
    cfg.sync_access_token.clear();
    cfg.sync_key_b64.clear();
    cfg.sync_cursor = 0;
    cfg.save()?;
    Ok(())
}

pub async fn sync_now_async(
    http: &reqwest::Client,
    db: &HistoryDb,
    cfg: &mut AppConfig,
) -> Result<SyncReport> {
    if !cfg.sync_enabled || cfg.sync_access_token.trim().is_empty() {
        bail!("Cloud sync is not signed in");
    }
    let key = decode_master_key(&cfg.sync_key_b64)?;
    let endpoint = resolve_sync_endpoint(cfg);
    let user_id = cfg.sync_user_id.clone();
    let token = cfg.sync_access_token.clone();

    // 1. Pull encrypted delta records since cursor first so remote state merges cleanly
    let pull_url = format!("{endpoint}/v1/sync/pull?since_ts={}&limit=200", cfg.sync_cursor);
    let pull_resp = http
        .get(&pull_url)
        .bearer_auth(&token)
        .timeout(Duration::from_secs(15))
        .send()
        .await
        .context("cloud sync pull failed")?;
    if !pull_resp.status().is_success() {
        let code = pull_resp.status();
        let txt = pull_resp.text().await.unwrap_or_default();
        bail!("Sync pull rejected (HTTP {code}): {txt}");
    }
    let pulled_body: SyncPullResponse = pull_resp.json().await?;
    let mut pulled_cnt = 0usize;
    let mut next_cursor = cfg.sync_cursor.max(pulled_body.server_ts);

    for rec in &pulled_body.records {
        next_cursor = next_cursor.max(rec.lamport_ts);
        let aad = format!("{user_id}:{}:{}", rec.record_kind, rec.record_id);
        if rec.deleted {
            if rec.record_kind == "conversation" {
                db.apply_synced_tombstone(&rec.record_id)?;
                pulled_cnt += 1;
            }
            continue;
        }
        match rec.record_kind.as_str() {
            "conversation" => {
                let conv: SyncedConversation =
                    decrypt_json(&key, &aad, &rec.ciphertext_b64, &rec.nonce_b64)?;
                db.import_synced_conversation(&conv)?;
                pulled_cnt += 1;
            }
            "settings" => {
                let prefs: PortableSettingsSync =
                    decrypt_json(&key, &aad, &rec.ciphertext_b64, &rec.nonce_b64)?;
                prefs.apply_to(cfg);
                if let Some(ref remote_prof) = prefs.user_profile {
                    let merged = merge_synced_profile(
                        crate::profile::UserProfile::load_if_present(),
                        remote_prof,
                    );
                    let _ = merged.save();
                }
                pulled_cnt += 1;
            }
            _ => {}
        }
    }

    // 2. Push encrypted local conversations, tombstones, and non-secret portable settings
    let mut out_records = Vec::new();
    for conv in db.export_conversations_for_sync()? {
        let aad = format!("{user_id}:conversation:{}", conv.sync_id);
        let (ct, nonce) = encrypt_json(&key, &aad, &conv)?;
        out_records.push(EncryptedSyncRecord {
            record_kind: "conversation".into(),
            record_id: conv.sync_id,
            lamport_ts: next_cursor + 1,
            ciphertext_b64: ct,
            nonce_b64: nonce,
            deleted: false,
            updated_at_ms: chrono::Utc::now().timestamp_millis(),
        });
    }
    for (sid, _) in db.list_sync_tombstones()? {
        out_records.push(EncryptedSyncRecord {
            record_kind: "conversation".into(),
            record_id: sid,
            lamport_ts: next_cursor + 1,
            ciphertext_b64: String::new(),
            nonce_b64: String::new(),
            deleted: true,
            updated_at_ms: chrono::Utc::now().timestamp_millis(),
        });
    }
    let prefs = PortableSettingsSync::from_config_and_profile(
        cfg,
        crate::profile::UserProfile::load_if_present(),
    );
    let prefs_aad = format!("{user_id}:settings:{PORTABLE_SETTINGS_RECORD_ID}");
    let (prefs_ct, prefs_nonce) = encrypt_json(&key, &prefs_aad, &prefs)?;
    out_records.push(EncryptedSyncRecord {
        record_kind: "settings".into(),
        record_id: PORTABLE_SETTINGS_RECORD_ID.into(),
        lamport_ts: next_cursor + 1,
        ciphertext_b64: prefs_ct,
        nonce_b64: prefs_nonce,
        deleted: false,
        updated_at_ms: chrono::Utc::now().timestamp_millis(),
    });

    let mut total_pushed = 0usize;
    for chunk in out_records.chunks(45) {
        let push_resp = http
            .post(format!("{endpoint}/v1/sync/push"))
            .bearer_auth(&token)
            .timeout(Duration::from_secs(20))
            .json(&serde_json::json!({ "records": chunk }))
            .send()
            .await
            .context("cloud sync push failed")?;
        if !push_resp.status().is_success() {
            let code = push_resp.status();
            let txt = push_resp.text().await.unwrap_or_default();
            bail!("Sync push rejected (HTTP {code}): {txt}");
        }
        let body: SyncPushResponse = push_resp.json().await?;
        total_pushed += body.accepted;
        next_cursor = next_cursor.max(body.server_ts);
    }

    cfg.sync_cursor = next_cursor;
    let _ = cfg.save();

    Ok(SyncReport {
        pushed: total_pushed,
        pulled: pulled_cnt,
        server_ts: next_cursor,
    })
}

pub fn sync_now_blocking(db: &HistoryDb, cfg: &mut AppConfig) -> Result<SyncReport> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let http = reqwest::Client::builder()
        .user_agent(format!("HyprPilot/{}", crate::APP_VERSION))
        .build()?;
    rt.block_on(sync_now_async(&http, db, cfg))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e2ee_aes_gcm_roundtrip_and_tamper_detection() {
        let salt = B64.encode([7u8; 16]);
        let key = derive_master_key("correct horse battery staple", &salt).unwrap();
        let wrong_key = derive_master_key("wrong passphrase", &salt).unwrap();

        let payload = serde_json::json!({ "title": "Secret Chat", "msg": "hello world" });
        let aad = "user-123:conversation:rec-456";
        let (ct, nonce) = encrypt_json(&key, aad, &payload).unwrap();

        assert!(!ct.contains("Secret Chat"));
        let decoded: serde_json::Value = decrypt_json(&key, aad, &ct, &nonce).unwrap();
        assert_eq!(decoded["title"], "Secret Chat");

        // Wrong key and wrong AAD must both fail cleanly
        assert!(decrypt_json::<serde_json::Value>(&wrong_key, aad, &ct, &nonce).is_err());
        assert!(decrypt_json::<serde_json::Value>(&key, "other-aad", &ct, &nonce).is_err());
    }

    #[test]
    fn portable_settings_never_contain_api_keys() {
        let mut cfg = AppConfig::default();
        cfg.providers[0].token = "sk-super-secret-token".into();
        let exported = serde_json::to_string(&PortableSettingsSync::from_config(&cfg)).unwrap();
        assert!(!exported.contains("sk-super-secret-token"));
    }

    #[test]
    fn portable_settings_roundtrip_profile_notes_and_failover_order() {
        let salt = B64.encode([9u8; 16]);
        let key = derive_master_key("sync-passphrase-123", &salt).unwrap();
        let mut cfg = AppConfig::default();
        cfg.providers[0].token = "sk-never-export".into();
        cfg.failover_provider_order = vec!["anthropic".into(), "gemini".into()];
        cfg.workspace_context = false;

        let remote_prof = crate::profile::UserProfile {
            schema_version: 1,
            summary: "Focuses on Rust systems work.".into(),
            user_notes: "Prefer concise diffs.".into(),
            updated_at_unix: 2_000,
            ..Default::default()
        };
        let payload = PortableSettingsSync::from_config_and_profile(&cfg, Some(remote_prof.clone()));
        let aad = "user-1:settings:portable_prefs";
        let (ct, nonce) = encrypt_json(&key, aad, &payload).unwrap();
        assert!(!ct.contains("sk-never-export"));
        assert!(!ct.contains("Prefer concise diffs."));

        let decoded: PortableSettingsSync = decrypt_json(&key, aad, &ct, &nonce).unwrap();
        assert_eq!(decoded.failover_provider_order, vec!["anthropic", "gemini"]);
        assert!(!decoded.workspace_context);
        assert_eq!(
            decoded.user_profile.as_ref().unwrap().user_notes,
            "Prefer concise diffs."
        );

        let local_older = crate::profile::UserProfile {
            summary: "Older summary".into(),
            user_notes: "Local note kept".into(),
            updated_at_unix: 1_000,
            ..Default::default()
        };
        let remote_newer_no_notes = crate::profile::UserProfile {
            summary: "Newer summary".into(),
            user_notes: String::new(),
            updated_at_unix: 3_000,
            ..Default::default()
        };
        let merged = merge_synced_profile(Some(local_older), &remote_newer_no_notes);
        assert_eq!(merged.summary, "Newer summary");
        assert_eq!(merged.user_notes, "Local note kept");
    }
}
