use crate::{session_file_path, AppState, APP_STATE, RUNTIME};
use grammers_client::types::{LoginToken, PasswordToken};
use grammers_client::{Client, Config, InitParams, SignInError};
use grammers_session::Session;

pub struct PendingAuth {
    pub login_token: Option<LoginToken>,
    pub password_token: Option<PasswordToken>,
}

pub fn send_code(session_dir: &str, api_id: i32, api_hash: &str, phone: &str) -> String {
    let path = session_file_path(session_dir);

    RUNTIME.block_on(async {
        let session = match Session::load_file_or_create(&path) {
            Ok(s) => s,
            Err(e) => return format!("ERR: session load: {e}"),
        };

        let client = match Client::connect(Config {
            session,
            api_id,
            api_hash: api_hash.to_string(),
            params: InitParams::default(),
        })
        .await
        {
            Ok(c) => c,
            Err(e) => return format!("ERR: connect: {e}"),
        };

        if let Ok(true) = client.is_authorized().await {
            let _ = client.session().save_to_file(&path);
            let mut guard = APP_STATE.lock().unwrap();
            *guard = Some(AppState {
                client,
                session_path: path,
                pending: None,
            });
            return "ALREADY_AUTHORIZED".to_string();
        }

        match client.request_login_code(phone).await {
            Ok(token) => {
                let mut guard = APP_STATE.lock().unwrap();
                *guard = Some(AppState {
                    client,
                    session_path: path,
                    pending: Some(PendingAuth {
                        login_token: Some(token),
                        password_token: None,
                    }),
                });
                "CODE_SENT".to_string()
            }
            Err(e) => format!("ERR: request_login_code: {e}"),
        }
    })
}

pub fn sign_in_code(code: &str) -> String {
    let (client, session_path, token) = {
        let mut guard = APP_STATE.lock().unwrap();
        let Some(state) = guard.as_mut() else {
            return "ERR: no active client".to_string();
        };
        let Some(pending) = state.pending.as_mut() else {
            return "ERR: no pending auth".to_string();
        };
        let Some(token) = pending.login_token.take() else {
            return "ERR: missing login token".to_string();
        };
        (state.client.clone(), state.session_path.clone(), token)
    };

    RUNTIME.block_on(async {
        match client.sign_in(&token, code).await {
            Ok(_) => {
                if let Err(e) = client.session().save_to_file(&session_path) {
                    return format!("ERR: save session: {e}");
                }
                let mut guard = APP_STATE.lock().unwrap();
                if let Some(state) = guard.as_mut() {
                    state.pending = None;
                }
                "OK".to_string()
            }
            Err(SignInError::PasswordRequired(pw_token)) => {
                let mut guard = APP_STATE.lock().unwrap();
                if let Some(state) = guard.as_mut() {
                    state.pending = Some(PendingAuth {
                        login_token: None,
                        password_token: Some(pw_token),
                    });
                }
                "NEED_2FA".to_string()
            }
            Err(e) => format!("ERR: sign_in: {e}"),
        }
    })
}

pub fn sign_in_password(password: &str) -> String {
    let (client, session_path, pw_token) = {
        let mut guard = APP_STATE.lock().unwrap();
        let Some(state) = guard.as_mut() else {
            return "ERR: no active client".to_string();
        };
        let Some(pending) = state.pending.as_mut() else {
            return "ERR: no pending 2FA".to_string();
        };
        let Some(pw_token) = pending.password_token.take() else {
            return "ERR: missing password token".to_string();
        };
        (state.client.clone(), state.session_path.clone(), pw_token)
    };

    RUNTIME.block_on(async {
        match client.check_password(pw_token, password).await {
            Ok(_) => {
                if let Err(e) = client.session().save_to_file(&session_path) {
                    return format!("ERR: save session: {e}");
                }
                let mut guard = APP_STATE.lock().unwrap();
                if let Some(state) = guard.as_mut() {
                    state.pending = None;
                }
                "OK".to_string()
            }
            Err(e) => format!("ERR: 2fa: {e}"),
        }
    })
}
