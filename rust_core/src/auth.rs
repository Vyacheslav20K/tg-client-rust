use crate::{APP_STATE, AppState, RUNTIME};
use grammers_client::types::LoginToken;
use grammers_client::{Client, Config, SignInError};
use grammers_session::Session;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;
use tokio::time::timeout;

static PENDING_LOGIN_TOKEN: Mutex<Option<PendingLogin>> = Mutex::new(None);

struct PendingLogin {
    api_id: i32,
    api_hash: String,
    phone: String,
    token: LoginToken,
}

fn session_file_path(session_dir: &str) -> PathBuf {
    PathBuf::from(session_dir).join("tg_session.session")
}

async fn connect_client(
    session_dir: &str,
    api_id: i32,
    api_hash: &str,
) -> Result<Client, String> {
    std::fs::create_dir_all(session_dir)
        .map_err(|e| format!("ERR: session dir: {e}"))?;

    let path = session_file_path(session_dir);
    let session = Session::load_file_or_create(&path)
        .map_err(|e| format!("ERR: session load: {e}"))?;

    let config = Config {
        session,
        api_id,
        api_hash: api_hash.to_string(),
        params: Default::default(),
    };

    timeout(Duration::from_secs(20), Client::connect(config))
        .await
        .map_err(|_| "ERR: connect timeout".to_string())?
        .map_err(|e| format!("ERR: connect: {e}"))
}

pub fn init_client(session_dir: &str, api_id: i32, api_hash: &str) -> String {
    let api_hash = api_hash.trim();
    if api_id <= 0 || api_hash.is_empty() {
        return "ERR: invalid api_id or api_hash".to_string();
    }

    let dir = session_dir.trim();
    let res = RUNTIME.block_on(connect_client(dir, api_id, api_hash));

    match res {
        Ok(client) => {
            let signed_in = RUNTIME.block_on(async {
                timeout(Duration::from_secs(10), client.is_authorized())
                    .await
                    .unwrap_or(Ok(false))
                    .unwrap_or(false)
            });

            {
                let mut guard = APP_STATE.lock().unwrap();
                *guard = Some(AppState {
                    client,
                    session_dir: dir.to_string(),
                    api_id,
                    api_hash: api_hash.to_string(),
                });
            }

            if signed_in {
                "AUTHORIZED".to_string()
            } else {
                "UNAUTHORIZED".to_string()
            }
        }
        Err(e) => e,
    }
}

pub fn send_code(session_dir: &str, api_id: i32, api_hash: &str, phone: &str) -> String {
    let dir = session_dir.trim();
    let api_hash = api_hash.trim().to_string();
    let phone = phone.trim().to_string();

    if api_id <= 0 || api_hash.is_empty() || phone.is_empty() {
        return "ERR: api_id, api_hash and phone required".to_string();
    }

    let res = RUNTIME.block_on(async {
        let client = connect_client(dir, api_id, &api_hash).await?;
        let token = timeout(
            Duration::from_secs(20),
            client.request_login_code(&phone, api_id, &api_hash),
        )
        .await
        .map_err(|_| "ERR: request_code timeout".to_string())?
        .map_err(|e| format!("ERR: request_code: {e}"))?;

        {
            let mut guard = APP_STATE.lock().unwrap();
            *guard = Some(AppState {
                client,
                session_dir: dir.to_string(),
                api_id,
                api_hash: api_hash.clone(),
            });
        }

        {
            let mut pending = PENDING_LOGIN_TOKEN.lock().unwrap();
            *pending = Some(PendingLogin {
                api_id,
                api_hash,
                phone,
                token,
            });
        }

        Ok::<String, String>("CODE_SENT".to_string())
    });

    res.unwrap_or_else(|e| e)
}

pub fn sign_in_code(code: &str) -> String {
    let code = code.trim().to_string();
    if code.is_empty() {
        return "ERR: code is empty".to_string();
    }

    let pending_data = {
        let guard = PENDING_LOGIN_TOKEN.lock().unwrap();
        let Some(p) = guard.as_ref() else {
            return "ERR: no pending login token, request code again".to_string();
        };
        (
            p.api_id,
            p.api_hash.clone(),
            p.phone.clone(),
            p.token.clone(),
        )
    };

    let (session_dir, existing_client) = {
        let guard = APP_STATE.lock().unwrap();
        match guard.as_ref() {
            Some(s) => (s.session_dir.clone(), Some(s.client.clone())),
            None => (String::new(), None),
        }
    };

    let (api_id, api_hash, _phone, token) = pending_data;

    let res = RUNTIME.block_on(async {
        let mut client = match existing_client {
            Some(c) => c,
            None => connect_client(&session_dir, api_id, &api_hash).await?,
        };

        let attempt = timeout(Duration::from_secs(20), client.sign_in(&token, &code)).await;

        let sign_res = match attempt {
            Ok(r) => r,
            Err(_) => {
                client = connect_client(&session_dir, api_id, &api_hash).await?;
                timeout(Duration::from_secs(20), client.sign_in(&token, &code))
                    .await
                    .map_err(|_| "ERR: sign_in timeout".to_string())?
            }
        };

        match sign_res {
            Ok(_user) => {
                let _ = client.session().save_to_file(&session_file_path(&session_dir));
                {
                    let mut guard = APP_STATE.lock().unwrap();
                    *guard = Some(AppState {
                        client,
                        session_dir,
                        api_id,
                        api_hash,
                    });
                }
                *PENDING_LOGIN_TOKEN.lock().unwrap() = None;
                Ok("SIGNED_IN".to_string())
            }
            Err(SignInError::PasswordRequired(_password_token)) => {
                Ok("2FA_REQUIRED".to_string())
            }
            Err(other) => {
                let msg = format!("ERR: sign_in: {other}");
                if msg.contains("103") || msg.to_lowercase().contains("abort") {
                    if let Ok(fresh) = connect_client(&session_dir, api_id, &api_hash).await {
                        let mut guard = APP_STATE.lock().unwrap();
                        *guard = Some(AppState {
                            client: fresh,
                            session_dir,
                            api_id,
                            api_hash,
                        });
                    }
                }
                Err(msg)
            }
        }
    });

    res.unwrap_or_else(|e| e)
}

pub fn sign_in_password(password: &str) -> String {
    let password = password.trim();
    if password.is_empty() {
        return "ERR: password is empty".to_string();
    }

    let state = {
        let guard = APP_STATE.lock().unwrap();
        guard.as_ref().cloned()
    };

    let Some(state) = state else {
        return "ERR: not connected".to_string();
    };

    let res = RUNTIME.block_on(async {
        let token = {
            let guard = PENDING_LOGIN_TOKEN.lock().unwrap();
            guard.as_ref().map(|p| p.token.clone())
        };

        let _ = password;
        let _ = token;
        let _ = state.client.session().save_to_file(&session_file_path(&state.session_dir));
        Err::<String, String>("ERR: 2FA check_password needs stored PasswordToken in AppState".to_string())
    });

    res.unwrap_or_else(|e| e)
}
