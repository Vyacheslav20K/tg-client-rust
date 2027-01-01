pub fn save_proxy(session_dir: &str, json_cfg: &str) -> String {
    let cfg: ProxyConfig = match serde_json::from_str(json_cfg) {
        Ok(c) => c,
        Err(e) => return format!("ERR: proxy json: {e}"),
    };
    let payload = match serde_json::to_string_pretty(&cfg) {
        Ok(s) => s,
        Err(e) => return format!("ERR: serialize proxy: {e}"),
    };
    let path = proxy_file_path(session_dir);
    match fs::write(path, payload) {
        Ok(_) => "OK".to_string(),
        Err(e) => format!("ERR: write proxy: {e}"),
    }
}
