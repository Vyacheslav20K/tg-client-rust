use crate::{APP_STATE, RUNTIME};
use serde::Serialize;

#[derive(Serialize)]
pub struct MessageItem {
    pub id: i32,
    pub outgoing: bool,
    pub text: String,
}

async fn find_chat(
    client: &grammers_client::Client,
    chat_id: i64,
) -> Option<grammers_client::types::Chat> {
    let mut dialogs = client.iter_dialogs();
    while let Ok(Some(dialog)) = dialogs.next().await {
        if dialog.chat().id() == chat_id {
            return Some(dialog.chat().clone());
        }
    }
    None
}

pub fn get_messages(chat_id: i64, limit: usize) -> String {
    let client = {
        let guard = APP_STATE.lock().unwrap();
        let Some(state) = guard.as_ref() else {
            return "[]".to_string();
        };
        state.client.clone()
    };

    RUNTIME.block_on(async {
        let Some(chat) = find_chat(&client, chat_id).await else {
            return "[]".to_string();
        };

        let mut messages = client.iter_messages(&chat);
        let mut out = Vec::new();

        while let Ok(Some(msg)) = messages.next().await {
            let text = msg.text().to_string();
            if !text.is_empty() {
                out.push(MessageItem {
                    id: msg.id(),
                    outgoing: msg.outgoing(),
                    text,
                });
            }
            if out.len() >= limit {
                break;
            }
        }

        out.reverse();
        serde_json::to_string(&out).unwrap_or_else(|_| "[]".to_string())
    })
}

pub fn send_message(chat_id: i64, text: &str) -> String {
    let client = {
        let guard = APP_STATE.lock().unwrap();
        let Some(state) = guard.as_ref() else {
            return "ERR: not connected".to_string();
        };
        state.client.clone()
    };

    RUNTIME.block_on(async {
        let Some(chat) = find_chat(&client, chat_id).await else {
            return "ERR: chat not found".to_string();
        };

        match client.send_message(&chat, text).await {
            Ok(_) => "OK".to_string(),
            Err(e) => format!("ERR: send_message: {e}"),
        }
    })
}
