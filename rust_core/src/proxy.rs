use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ProxyConfig {
    pub enabled: bool,
    pub kind: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub secret: String,
}

impl Default for ProxyConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            kind: "socks5".to_string(),
            host: String::new(),
            port: 1080,
            username: String::new(),
            password: String::new(),
            secret: String::new(),
        }
    }
}

pub fn proxy_file_path(session_dir: &str) -> PathBuf {
    PathBuf::from(session_dir).join("proxy.json")
}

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

pub fn load_proxy(session_dir: &str) -> String {
    let path = proxy_file_path(session_dir);
    let cfg = fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<ProxyConfig>(&s).ok())
        .unwrap_or_default();
    serde_json::to_string(&cfg).unwrap_or_else(|_| "{}".to_string())
}

pub async fn test_socks5(cfg: &ProxyConfig) -> Result<(), String> {
    let addr = format!("{}:{}", cfg.host, cfg.port);
    let mut stream = TcpStream::connect(&addr)
        .await
        .map_err(|e| format!("socks5 connect: {e}"))?;

    if cfg.username.is_empty() {
        stream.write_all(&[0x05, 0x01, 0x00]).await.map_err(|e| e.to_string())?;
    } else {
        stream.write_all(&[0x05, 0x01, 0x02]).await.map_err(|e| e.to_string())?;
    }

    let mut resp = [0u8; 2];
    stream.read_exact(&mut resp).await.map_err(|e| e.to_string())?;
    if resp[0] != 0x05 || resp[1] == 0xFF {
        return Err("socks5 auth rejected".to_string());
    }

    if resp[1] == 0x02 {
        let u = cfg.username.as_bytes();
        let p = cfg.password.as_bytes();
        let mut req = Vec::with_capacity(3 + u.len() + p.len());
        req.push(0x01);
        req.push(u.len() as u8);
        req.extend_from_slice(u);
        req.push(p.len() as u8);
        req.extend_from_slice(p);
        stream.write_all(&req).await.map_err(|e| e.to_string())?;

        let mut auth_resp = [0u8; 2];
        stream.read_exact(&mut auth_resp).await.map_err(|e| e.to_string())?;
        if auth_resp[1] != 0x00 {
            return Err("socks5 credentials invalid".to_string());
        }
    }

    Ok(())
}

pub async fn check_proxy_status(session_dir: &str) -> String {
    let cfg: ProxyConfig = fs::read_to_string(proxy_file_path(session_dir))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

    if !cfg.enabled {
        return "PROXY_DISABLED".to_string();
    }
    match cfg.kind.as_str() {
        "socks5" => match test_socks5(&cfg).await {
            Ok(_) => "SOCKS5_OK".to_string(),
            Err(e) => format!("ERR: {e}"),
        },
        "mtproto" => {
            if cfg.host.is_empty() || cfg.secret.is_empty() {
                "ERR: mtproto host/secret required".to_string()
            } else {
                let _ = TcpListener::bind("127.0.0.1:0").await;
                "MTPROTO_SAVED_NEEDS_TUNNEL".to_string()
            }
        }
        _ => "HTTP_SAVED".to_string(),
    }
}

