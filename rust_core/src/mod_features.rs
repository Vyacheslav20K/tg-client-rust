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
        .and_then(|s| serde_json::from_str(&s).ok())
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
