use crate::{APP_STATE, RUNTIME};
use serde::Serialize;

#[derive(Serialize)]
pub struct DialogItem {
    pub id: i64,
    pub name: String,
    pub last_message: String,
}

pub fn get_dialogs(limit: usize) -> String {
    let client = {
        let guard = APP_STATE.lock().unwrap();
        let Some(state) = guard.as_ref() else {
            return "[]".to_string();
        };
        state.client.clone()
    };

    RUNTIME.block_on(async {
        let mut dialogs = client.iter_dialogs();
        let mut out = Vec::new();

        while let Ok(Some(dialog)) = dialogs.next().await {
            let chat = dialog.chat();
            let last_msg = dialog
                .last_message
                .as_ref()
                .map(|m| m.text().to_string())
                .unwrap_or_default();

            out.push(DialogItem {
                id: chat.id(),
                name: chat.name().to_string(),
                last_message: last_msg,
            });

            if out.len() >= limit {
                break;
            }
        }

        serde_json::to_string(&out).unwrap_or_else(|_| "[]".to_string())
    })
}
