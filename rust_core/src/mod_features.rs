use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ModSettings {
    pub ghost_mode: bool,
    pub hide_read_receipts: bool,
    pub hide_typing: bool,
    pub hide_online: bool,
    pub anti_recall: bool,
    pub keep_edit_history: bool,
    pub streamer_mode: bool,
    pub hide_phone_in_ui: bool,
    pub hide_all_chats_folder: bool,
    pub keyword_filters: Vec<String>,
}

impl Default for ModSettings {
    fn default() -> Self {
        Self {
            ghost_mode: false,
            hide_read_receipts: true,
            hide_typing: true,
            hide_online: true,
            anti_recall: true,
            keep_edit_history: true,
            streamer_mode: false,
            hide_phone_in_ui: true,
            hide_all_chats_folder: false,
            keyword_filters: Vec::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct JournalEntry {
    pub chat_id: i64,
    pub message_id: i32,
    pub event: String,
    pub text: String,
    pub timestamp_unix: i64,
}

fn settings_path(session_dir: &str) -> PathBuf {
    PathBuf::from(session_dir).join("mod_settings.json")
}

fn journal_path(session_dir: &str) -> PathBuf {
    PathBuf::from(session_dir).join("message_journal.json")
}

pub fn load_mod_settings(session_dir: &str) -> String {
    let path = settings_path(session_dir);
    let cfg = fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<ModSettings>(&s).ok())
        .unwrap_or_default();
    serde_json::to_string(&cfg).unwrap_or_else(|_| "{}".to_string())
}

pub fn save_mod_settings(session_dir: &str, json_cfg: &str) -> String {
    let cfg: ModSettings = match serde_json::from_str(json_cfg) {
        Ok(c) => c,
        Err(e) => return format!("ERR: mod json: {e}"),
    };
    let payload = match serde_json::to_string_pretty(&cfg) {
        Ok(s) => s,
        Err(e) => return format!("ERR: serialize mod: {e}"),
    };
    let path = settings_path(session_dir);
    match fs::write(path, payload) {
        Ok(_) => "OK".to_string(),
        Err(e) => format!("ERR: write mod settings: {e}"),
    }
}

pub fn record_journal_event(
    session_dir: &str,
    chat_id: i64,
    message_id: i32,
    event: &str,
    text: &str,
    timestamp_unix: i64,
) -> String {
    let path = journal_path(session_dir);
    let mut entries: Vec<JournalEntry> = fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<JournalEntry>>(&s).ok())
        .unwrap_or_default();

    entries.push(JournalEntry {
        chat_id,
        message_id,
        event: event.to_string(),
        text: text.to_string(),
        timestamp_unix,
    });

    if entries.len() > 2000 {
        let drop_count = entries.len() - 2000;
        entries.drain(0..drop_count);
    }

    let payload = match serde_json::to_string(&entries) {
        Ok(s) => s,
        Err(e) => return format!("ERR: serialize journal: {e}"),
    };

    match fs::write(path, payload) {
        Ok(_) => "OK".to_string(),
        Err(e) => format!("ERR: write journal: {e}"),
    }
}

pub fn get_journal_json(session_dir: &str, limit: usize) -> String {
    let path = journal_path(session_dir);
    let mut entries: Vec<JournalEntry> = fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<JournalEntry>>(&s).ok())
        .unwrap_or_default();

    entries.reverse();
    entries.truncate(limit.max(1));
    serde_json::to_string(&entries).unwrap_or_else(|_| "[]".to_string())
}