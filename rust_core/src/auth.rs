use crate::{APP_STATE, AppState, RUNTIME};
use grammers_client::types::{LoginToken, PasswordToken};
use grammers_client::{Client, Config, SignInError};
use grammers_session::Session;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;
use tokio::time::timeout;

pub struct PendingAuth {
    pub phone: String,
    pub api_id: i32,
    pub api_hash: String,
    pub login_token: Option<LoginToken>,
    pub password_token: Option<PasswordToken>,
}

static PENDING_LOGIN: Mutex<Option<PendingLogin>> = Mutex::new(None);

struct PendingLogin {
    api_id: i32,
    api_hash: String,
    phone: String,
    token: LoginToken,
}

fn resolve_session_path(session_dir_or_file: &str) -> PathBuf {
    let trimmed = session_dir_or_file.trim();
    let path = PathBuf::from(trimmed);
    if path.extension().is_some() {
        path
    } else {
        path.join("tg_session.session")
    }
}

async fn connect_client(
    session_dir_or_file: &str,
    api_id: i32,
    api_hash: &str,
) -> Result<(Client, PathBuf), String> {
    let session_path = resolve_session_path(session_dir_or_file);
    if let Some(parent) = session_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("ERR: session dir: {e}"))?;
        }
    }

    let session = Session::load_file_or_create(&session_path)
        .map_err(|e| format!("ERR: session load: {e}"))?;

    let config = Config {
        session,
        api_id,
        api_hash: api_hash.trim().to_string(),
        params: Default::default(),
    };

    let client = timeout(Duration::from_secs(20), Client::connect(config))
        .await
        .map_err(|_| "ERR: connect timeout".to_string())?
        .map_err(|e| format!("ERR: connect: {e}"))?;

    Ok((client, session_path))
}

fn store_app_state(client: Client, session_path: PathBuf) {
    let mut guard = APP_STATE.lock().unwrap();
    if let Some(state) = guard.as_mut() {
        state.client = client;
        state.session_path = session_path;
    } else {
        *guard = Some(AppState {
            client,
            session_path,
            pending: None,
        });
    }
}

pub fn init_client(session_dir: &str, api_id: i32, api_hash: &str) -> String {
    let api_hash = api_hash.trim();
    if api_id <= 0 || api_hash.is_empty() {
        return "ERR: invalid api_id or api_hash".to_string();
    }

    let res = RUNTIME.block_on(connect_client(session_dir, api_id, api_hash));
    match res {
        Ok((client, session_path)) => {
            let signed_in = RUNTIME.block_on(async {
                timeout(Duration::from_secs(10), client.is_authorized())
                    .await
                    .unwrap_or(Ok(false))
                    .unwrap_or(false)
            });

            store_app_state(client, session_path);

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
    let api_hash = api_hash.trim().to_string();
    let phone = phone.trim().to_string();

    if api_id <= 0 || api_hash.is_empty() || phone.is_empty() {
        return "ERR: api_id, api_hash and phone required".to_string();
    }

    let res = RUNTIME.block_on(async {
        let (client, session_path) = connect_client(session_dir, api_id, &api_hash).await?;
        let token = timeout(
            Duration::from_secs(20),
            client.request_login_code(&phone),
        )
        .await
        .map_err(|_| "ERR: request_code timeout".to_string())?
        .map_err(|e| format!("ERR: request_code: {e}"))?;

        store_app_state(client, session_path);

        let mut pending = PENDING_LOGIN.lock().unwrap();
        *pending = Some(PendingLogin {
            api_id,
            api_hash,
            phone,
            token,
        });

        Ok::<String, String>("CODE_SENT".to_string())
    });

    res.unwrap_or_else(|e| e)
}

pub fn sign_in_code(code: &str) -> String {
    let code = code.trim().to_string();
    if code.is_empty() {
        return "ERR: code is empty".to_string();
    }

    let pending_login = {
        let mut guard = PENDING_LOGIN.lock().unwrap();
        guard.take()
    };

    let Some(PendingLogin {
        api_id,
        api_hash,
        phone,
        token,
    }) = pending_login
    else {
        return "ERR: no pending login token, request code again".to_string();
    };

    let (session_path, client_opt) = {
        let guard = APP_STATE.lock().unwrap();
        match guard.as_ref() {
            Some(s) => (s.session_path.clone(), Some(s.client.clone())),
            None => (resolve_session_path("tg_session.session"), None),
        }
    };

    let res = RUNTIME.block_on(async {
        let mut current_path = session_path.clone();
        let mut client = match client_opt {
            Some(c) => c,
            None => {
                let (c, p) = connect_client(
                    current_path.to_string_lossy().as_ref(),
                    api_id,
                    &api_hash,
                )
                .await?;
                current_path = p;
                c
            }
        };

        let attempt = timeout(Duration::from_secs(20), client.sign_in(&token, &code)).await;

        let sign_res = match attempt {
            Ok(r) => r,
            Err(_) => {
                let (c, p) = connect_client(
                    current_path.to_string_lossy().as_ref(),
                    api_id,
                    &api_hash,
                )
                .await?;
                current_path = p;
                client = c;
                timeout(Duration::from_secs(20), client.sign_in(&token, &code))
                    .await
                    .map_err(|_| "ERR: sign_in timeout".to_string())?
            }
        };

        match sign_res {
            Ok(_user) => {
                save_session_best_effort(&client, &current_path);
                store_app_state(client, current_path);
                Ok("SIGNED_IN".to_string())
            }
            Err(SignInError::PasswordRequired(password_token)) => {
                {
                    let mut guard = APP_STATE.lock().unwrap();
                    if let Some(state) = guard.as_mut() {
                        state.pending = Some(PendingAuth {
                            phone,
                            api_id,
                            api_hash,
                            login_token: None,
                            password_token: Some(password_token),
                        });
                    }
                }
                store_app_state(client, current_path);
                Ok("2FA_REQUIRED".to_string())
            }
            Err(other) => {
                let msg = format!("ERR: sign_in: {other}");
                if msg.contains("103") || msg.to_lowercase().contains("abort") {
                    if let Ok((fresh, p)) = connect_client(
                        current_path.to_string_lossy().as_ref(),
                        api_id,
                        &api_hash,
                    )
                    .await
                    {
                        store_app_state(fresh, p);
                    }
                    let _ = phone;
                }
                Err(msg)
            }
        }
    });

    res.unwrap_or_else(|e| e)
}

fn save_session_best_effort(client: &Client, session_path: &Path) {
    let _ = client.session().save_to_file(session_path);
}

pub fn sign_in_password(password: &str) -> String {
    let password = password.trim();
    if password.is_empty() {
        return "ERR: password is empty".to_string();
    }

    let (client, session_path, password_token) = {
        let mut guard = APP_STATE.lock().unwrap();
        let Some(state) = guard.as_mut() else {
            return "ERR: not connected".to_string();
        };
        let token = state.pending.as_mut().and_then(|p| p.password_token.take());
        (state.client.clone(), state.session_path.clone(), token)
    };

    let Some(token) = password_token else {
        return "ERR: no 2FA password token".to_string();
    };

    let res = RUNTIME.block_on(async {
        timeout(Duration::from_secs(20), client.check_password(token, password))
            .await
            .map_err(|_| "ERR: 2fa timeout".to_string())?
            .map_err(|e| format!("ERR: 2fa: {e}"))?;

        save_session_best_effort(&client, &session_path);
        store_app_state(client, session_path);
        Ok::<String, String>("SIGNED_IN".to_string())
    });

    res.unwrap_or_else(|e| e)
}
