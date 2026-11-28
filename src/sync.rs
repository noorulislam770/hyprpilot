use serde::{Deserialize, Serialize};
use std::io::{BufWriter, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::thread;
use tokio::sync::mpsc;

use crate::storage::config::{socket_path, tui_socket_path};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncSource {
    Gui,
    Tui,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveStreamInfo {
    pub conversation_id: i64,
    pub title: String,
    pub model: String,
    pub accumulated_text: String,
    pub user_prompt: String,
    pub source: SyncSource,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "sync", rename_all = "snake_case")]
pub enum SyncEvent {
    StreamStarted {
        source: SyncSource,
        conversation_id: i64,
        title: String,
        provider_id: String,
        model: String,
        user_prompt: String,
        #[serde(default)]
        regenerate: bool,
    },
    StreamDelta {
        source: SyncSource,
        conversation_id: i64,
        chunk: String,
    },
    StreamFinished {
        source: SyncSource,
        conversation_id: i64,
        model: String,
        final_text: String,
        #[serde(default)]
        error: Option<String>,
    },
    HistoryChanged {
        source: SyncSource,
        #[serde(default)]
        deleted_conversation_id: Option<i64>,
    },
    RequestActiveStreams {
        source: SyncSource,
    },
    ActiveStreamsSnapshot {
        source: SyncSource,
        streams: Vec<ActiveStreamInfo>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncTarget {
    Gui,
    Tui,
}

#[derive(Clone)]
pub struct SyncBus {
    tx: Option<mpsc::UnboundedSender<SyncEvent>>,
}

impl SyncBus {
    pub fn disabled() -> Self {
        Self { tx: None }
    }

    pub fn spawn(target: SyncTarget) -> Self {
        let (tx, mut rx) = mpsc::unbounded_channel::<SyncEvent>();
        thread::spawn(move || {
            let mut writer: Option<BufWriter<UnixStream>> = None;
            while let Some(ev) = rx.blocking_recv() {
                let Some(line) = encode_for_target(target, &ev) else {
                    continue;
                };
                if !try_write_line(&mut writer, target, &line) {
                    writer = None;
                    let _ = try_write_line(&mut writer, target, &line);
                }
            }
        });
        Self { tx: Some(tx) }
    }

    pub fn send(&self, ev: SyncEvent) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(ev);
        }
    }
}

fn target_socket(target: SyncTarget) -> PathBuf {
    match target {
        SyncTarget::Gui => socket_path(),
        SyncTarget::Tui => tui_socket_path(),
    }
}

fn encode_for_target(target: SyncTarget, ev: &SyncEvent) -> Option<String> {
    let mut line = match target {
        SyncTarget::Gui => serde_json::to_string(ev).ok()?,
        SyncTarget::Tui => serde_json::json!({
            "cmd": "external_sync",
            "event": ev,
        })
        .to_string(),
    };
    line.push('\n');
    Some(line)
}

fn try_write_line(
    writer: &mut Option<BufWriter<UnixStream>>,
    target: SyncTarget,
    line: &str,
) -> bool {
    if writer.is_none() {
        let sock = target_socket(target);
        if !sock.exists() {
            return true;
        }
        let Ok(stream) = UnixStream::connect(&sock) else {
            return true;
        };
        *writer = Some(BufWriter::new(stream));
    }
    if let Some(w) = writer.as_mut() {
        if w.write_all(line.as_bytes()).is_ok() && w.flush().is_ok() {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sync_event_roundtrip_serialization() {
        let ev = SyncEvent::StreamStarted {
            source: SyncSource::Tui,
            conversation_id: 42,
            title: "Hello".into(),
            provider_id: "openai".into(),
            model: "gpt-4o-mini".into(),
            user_prompt: "hi".into(),
            regenerate: false,
        };
        let gui_line = encode_for_target(SyncTarget::Gui, &ev).unwrap();
        let parsed: SyncEvent = serde_json::from_str(gui_line.trim()).unwrap();
        match parsed {
            SyncEvent::StreamStarted {
                source,
                conversation_id,
                ..
            } => {
                assert_eq!(source, SyncSource::Tui);
                assert_eq!(conversation_id, 42);
            }
            _ => panic!("unexpected variant"),
        }

        let tui_line = encode_for_target(SyncTarget::Tui, &ev).unwrap();
        let val: serde_json::Value = serde_json::from_str(tui_line.trim()).unwrap();
        assert_eq!(val["cmd"], "external_sync");
        assert_eq!(val["event"]["conversation_id"], 42);
    }
}
