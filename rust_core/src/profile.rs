use crate::{APP_STATE, RUNTIME};
use grammers_tl_types as tl;
use serde::Serialize;

#[derive(Serialize)]
pub struct ProfileInfo {
    pub id: i64,
    pub first_name: String,
    pub last_name: String,
    pub username: String,
    pub phone: String,
    pub about: String,
}

#[derive(Serialize)]
pub struct GiftItem {
    pub id: String,
    pub title: String,
    pub stars: i64,
}

pub fn get_profile_json() -> String {
    let client = {
        let guard = APP_STATE.lock().unwrap();
        let Some(state) = guard.as_ref() else {
            return "{}".to_string();
        };
        state.client.clone()
    };

    RUNTIME.block_on(async {
        let me = match client.get_me().await {
            Ok(u) => u,
            Err(_) => return "{}".to_string(),
        };

        let mut about = String::new();
        if let Ok(tl::enums::users::UserFull::Full(full)) = client
            .invoke(&tl::functions::users::GetFullUser {
                id: tl::enums::InputUser::UserSelf,
            })
            .await
        {
            about = match full.full_user {
                tl::enums::UserFull::UserFull(u) => u.about.unwrap_or_default(),
            };
        }

        let info = ProfileInfo {
            id: me.id(),
            first_name: me.first_name().to_string(),
            last_name: me.last_name().unwrap_or_default().to_string(),
            username: me.username().unwrap_or_default().to_string(),
            phone: me.phone().unwrap_or_default().to_string(),
            about,
        };

        serde_json::to_string(&info).unwrap_or_else(|_| "{}".to_string())
    })
}

pub fn update_profile(first_name: &str, last_name: &str, about: &str) -> String {
    let client = {
        let guard = APP_STATE.lock().unwrap();
        let Some(state) = guard.as_ref() else {
            return "ERR: not connected".to_string();
        };
        state.client.clone()
    };

    RUNTIME.block_on(async {
        let req = tl::functions::account::UpdateProfile {
            first_name: Some(first_name.to_string()),
            last_name: Some(last_name.to_string()),
            about: Some(about.to_string()),
        };

        match client.invoke(&req).await {
            Ok(_) => "OK".to_string(),
            Err(e) => format!("ERR: update_profile: {e}"),
        }
    })
}

pub fn update_username(username: &str) -> String {
    let client = {
        let guard = APP_STATE.lock().unwrap();
        let Some(state) = guard.as_ref() else {
            return "ERR: not connected".to_string();
        };
        state.client.clone()
    };

    RUNTIME.block_on(async {
        let req = tl::functions::account::UpdateUsername {
            username: username.trim_start_matches('@').to_string(),
        };

        match client.invoke(&req).await {
            Ok(_) => "OK".to_string(),
            Err(e) => format!("ERR: update_username: {e}"),
        }
    })
}

pub fn get_gifts_json() -> String {
    let client = {
        let guard = APP_STATE.lock().unwrap();
        let Some(state) = guard.as_ref() else {
            return "[]".to_string();
        };
        state.client.clone()
    };

    RUNTIME.block_on(async {
        let Ok(_me) = client.get_me().await else {
            return "[]".to_string();
        };
        let gifts: Vec<GiftItem> = Vec::new();
        serde_json::to_string(&gifts).unwrap_or_else(|_| "[]".to_string())
    })
}