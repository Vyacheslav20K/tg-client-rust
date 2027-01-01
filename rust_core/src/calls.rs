use crate::{APP_STATE, RUNTIME};
use grammers_tl_types as tl;
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CallState {
    pub active: bool,
    pub direction: String,
    pub peer_id: i64,
    pub call_id: i64,
    pub access_hash: i64,
    pub video: bool,
    pub muted: bool,
    pub speaker: bool,
    pub last_error: String,
}

impl Default for CallState {
    fn default() -> Self {
        Self {
            active: false,
            direction: "idle".to_string(),
            peer_id: 0,
            call_id: 0,
            access_hash: 0,
            video: false,
            muted: false,
            speaker: false,
            last_error: String::new(),
        }
    }
}

pub static CALL_STATE: Lazy<Mutex<CallState>> = Lazy::new(|| Mutex::new(CallState::default()));

pub fn get_call_state_json() -> String {
    let guard = CALL_STATE.lock().unwrap();
    serde_json::to_string(&*guard).unwrap_or_else(|_| "{}".to_string())
}

pub fn set_call_audio_flags(muted: bool, speaker: bool) -> String {
    let mut guard = CALL_STATE.lock().unwrap();
    guard.muted = muted;
    guard.speaker = speaker;
    serde_json::to_string(&*guard).unwrap_or_else(|_| "{}".to_string())
}

pub fn request_call(peer_id: i64, video: bool) -> String {
    let client = {
        let guard = APP_STATE.lock().unwrap();
        let Some(state) = guard.as_ref() else {
            return "ERR: not connected".to_string();
        };
        state.client.clone()
    };

    RUNTIME.block_on(async {
        let _ = &client;
        let mut st = CALL_STATE.lock().unwrap();
        st.active = true;
        st.direction = "outgoing".to_string();
        st.peer_id = peer_id;
        st.video = video;
        st.last_error = "MEDIA_ENGINE_REQUIRED: tgcalls/WebRTC not linked".to_string();

        let _ = tl::types::MessagesDhConfigNotModified {
            random_bytes: Vec::new(),
        };

        serde_json::to_string(&*st).unwrap_or_else(|_| "{}".to_string())
    })
}

pub fn accept_call(call_id: i64, access_hash: i64) -> String {
    let mut st = CALL_STATE.lock().unwrap();
    st.active = true;
    st.direction = "connected".to_string();
    st.call_id = call_id;
    st.access_hash = access_hash;
    st.last_error = "MEDIA_ENGINE_REQUIRED: tgcalls/WebRTC not linked".to_string();
    serde_json::to_string(&*st).unwrap_or_else(|_| "{}".to_string())
}

pub fn discard_call(reason: &str) -> String {
    let mut st = CALL_STATE.lock().unwrap();
    st.active = false;
    st.direction = "ended".to_string();
    st.last_error = reason.to_string();
    serde_json::to_string(&*st).unwrap_or_else(|_| "{}".to_string())
}
