mod auth;
mod calls;
mod dialogs;
mod messages;
mod mod_features;
mod profile;
mod proxy;

use auth::PendingAuth;
use grammers_client::Client;
use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jint, jlong, jstring};
use jni::JNIEnv;
use once_cell::sync::Lazy;
use std::path::PathBuf;
use std::sync::Mutex;
use tokio::runtime::Runtime;

pub struct AppState {
    pub client: Client,
    pub session_path: PathBuf,
    pub pending: Option<PendingAuth>,
}

pub static RUNTIME: Lazy<Runtime> =
    Lazy::new(|| Runtime::new().expect("Failed to create Tokio runtime"));

pub static APP_STATE: Lazy<Mutex<Option<AppState>>> = Lazy::new(|| Mutex::new(None));

pub fn session_file_path(session_dir: &str) -> PathBuf {
    PathBuf::from(session_dir).join("tg_session.session")
}

fn jstr(env: &mut JNIEnv, s: JString) -> String {
    env.get_string(&s).map(|v| v.into()).unwrap_or_default()
}

fn to_jstr(env: &mut JNIEnv, s: String) -> jstring {
    env.new_string(s)
        .expect("Failed to allocate Java string")
        .into_raw()
}

#[no_mangle]
pub extern "system" fn Java_com_example_tgrust_MainActivity_coreStatus(
    mut env: JNIEnv, _class: JClass, session_dir: JString,
) -> jstring {
    let dir = jstr(&mut env, session_dir);
    let exists = session_file_path(&dir).exists();
    to_jstr(&mut env, format!("tg_core v0.5 | session={exists}"))
}

#[no_mangle]
pub extern "system" fn Java_com_example_tgrust_MainActivity_sendCode(
    mut env: JNIEnv, _class: JClass, session_dir: JString, api_id: jint, api_hash: JString, phone: JString,
) -> jstring {
    let dir = jstr(&mut env, session_dir);
    let hash = jstr(&mut env, api_hash);
    let ph = jstr(&mut env, phone);
    to_jstr(&mut env, auth::send_code(&dir, api_id, &hash, &ph))
}

#[no_mangle]
pub extern "system" fn Java_com_example_tgrust_MainActivity_signInCode(
    mut env: JNIEnv, _class: JClass, code: JString,
) -> jstring {
    let c = jstr(&mut env, code);
    to_jstr(&mut env, auth::sign_in_code(&c))
}

#[no_mangle]
pub extern "system" fn Java_com_example_tgrust_MainActivity_signInPassword(
    mut env: JNIEnv, _class: JClass, password: JString,
) -> jstring {
    let pw = jstr(&mut env, password);
    to_jstr(&mut env, auth::sign_in_password(&pw))
}

#[no_mangle]
pub extern "system" fn Java_com_example_tgrust_MainActivity_getDialogsJson(
    mut env: JNIEnv, _class: JClass, limit: jint,
) -> jstring {
    to_jstr(&mut env, dialogs::get_dialogs(limit.max(1) as usize))
}

#[no_mangle]
pub extern "system" fn Java_com_example_tgrust_MainActivity_getMessagesJson(
    mut env: JNIEnv, _class: JClass, chat_id: jlong, limit: jint,
) -> jstring {
    to_jstr(&mut env, messages::get_messages(chat_id, limit.max(1) as usize))
}

#[no_mangle]
pub extern "system" fn Java_com_example_tgrust_MainActivity_sendMessage(
    mut env: JNIEnv, _class: JClass, chat_id: jlong, text: JString,
) -> jstring {
    let t = jstr(&mut env, text);
    to_jstr(&mut env, messages::send_message(chat_id, &t))
}

#[no_mangle]
pub extern "system" fn Java_com_example_tgrust_MainActivity_saveProxyJson(
    mut env: JNIEnv, _class: JClass, session_dir: JString, json_cfg: JString,
) -> jstring {
    let dir = jstr(&mut env, session_dir);
    let cfg = jstr(&mut env, json_cfg);
    to_jstr(&mut env, proxy::save_proxy(&dir, &cfg))
}

#[no_mangle]
pub extern "system" fn Java_com_example_tgrust_MainActivity_loadProxyJson(
    mut env: JNIEnv, _class: JClass, session_dir: JString,
) -> jstring {
    let dir = jstr(&mut env, session_dir);
    to_jstr(&mut env, proxy::load_proxy(&dir))
}

#[no_mangle]
pub extern "system" fn Java_com_example_tgrust_MainActivity_checkProxy(
    mut env: JNIEnv, _class: JClass, session_dir: JString,
) -> jstring {
    let dir = jstr(&mut env, session_dir);
    let res = RUNTIME.block_on(proxy::check_proxy_status(&dir));
    to_jstr(&mut env, res)
}

#[no_mangle]
pub extern "system" fn Java_com_example_tgrust_MainActivity_getProfileJson(
    mut env: JNIEnv, _class: JClass,
) -> jstring {
    to_jstr(&mut env, profile::get_profile_json())
}

#[no_mangle]
pub extern "system" fn Java_com_example_tgrust_MainActivity_updateProfile(
    mut env: JNIEnv, _class: JClass, first_name: JString, last_name: JString, about: JString,
) -> jstring {
    let f = jstr(&mut env, first_name);
    let l = jstr(&mut env, last_name);
    let a = jstr(&mut env, about);
    to_jstr(&mut env, profile::update_profile(&f, &l, &a))
}

#[no_mangle]
pub extern "system" fn Java_com_example_tgrust_MainActivity_updateUsername(
    mut env: JNIEnv, _class: JClass, username: JString,
) -> jstring {
    let u = jstr(&mut env, username);
    to_jstr(&mut env, profile::update_username(&u))
}

#[no_mangle]
pub extern "system" fn Java_com_example_tgrust_MainActivity_getGiftsJson(
    mut env: JNIEnv, _class: JClass,
) -> jstring {
    to_jstr(&mut env, profile::get_gifts_json())
}

#[no_mangle]
pub extern "system" fn Java_com_example_tgrust_MainActivity_loadModSettingsJson(
    mut env: JNIEnv, _class: JClass, session_dir: JString,
) -> jstring {
    let dir = jstr(&mut env, session_dir);
    to_jstr(&mut env, mod_features::load_mod_settings(&dir))
}

#[no_mangle]
pub extern "system" fn Java_com_example_tgrust_MainActivity_saveModSettingsJson(
    mut env: JNIEnv, _class: JClass, session_dir: JString, json_cfg: JString,
) -> jstring {
    let dir = jstr(&mut env, session_dir);
    let cfg = jstr(&mut env, json_cfg);
    to_jstr(&mut env, mod_features::save_mod_settings(&dir, &cfg))
}

#[no_mangle]
pub extern "system" fn Java_com_example_tgrust_MainActivity_recordJournalEvent(
    mut env: JNIEnv,
    _class: JClass,
    session_dir: JString,
    chat_id: jlong,
    message_id: jint,
    event: JString,
    text: JString,
    timestamp_unix: jlong,
) -> jstring {
    let dir = jstr(&mut env, session_dir);
    let ev = jstr(&mut env, event);
    let txt = jstr(&mut env, text);
    to_jstr(
        &mut env,
        mod_features::record_journal_event(&dir, chat_id, message_id, &ev, &txt, timestamp_unix),
    )
}

#[no_mangle]
pub extern "system" fn Java_com_example_tgrust_MainActivity_getJournalJson(
    mut env: JNIEnv, _class: JClass, session_dir: JString, limit: jint,
) -> jstring {
    let dir = jstr(&mut env, session_dir);
    to_jstr(&mut env, mod_features::get_journal_json(&dir, limit.max(1) as usize))
}

#[no_mangle]
pub extern "system" fn Java_com_example_tgrust_MainActivity_getCallStateJson(
    mut env: JNIEnv, _class: JClass,
) -> jstring {
    to_jstr(&mut env, calls::get_call_state_json())
}

#[no_mangle]
pub extern "system" fn Java_com_example_tgrust_MainActivity_requestCallJson(
    mut env: JNIEnv, _class: JClass, peer_id: jlong, video: jboolean,
) -> jstring {
    to_jstr(&mut env, calls::request_call(peer_id, video != 0))
}

#[no_mangle]
pub extern "system" fn Java_com_example_tgrust_MainActivity_acceptCallJson(
    mut env: JNIEnv, _class: JClass, call_id: jlong, access_hash: jlong,
) -> jstring {
    to_jstr(&mut env, calls::accept_call(call_id, access_hash))
}

#[no_mangle]
pub extern "system" fn Java_com_example_tgrust_MainActivity_discardCallJson(
    mut env: JNIEnv, _class: JClass, reason: JString,
) -> jstring {
    let r = jstr(&mut env, reason);
    to_jstr(&mut env, calls::discard_call(&r))
}

#[no_mangle]
pub extern "system" fn Java_com_example_tgrust_MainActivity_setCallAudioFlagsJson(
    mut env: JNIEnv, _class: JClass, muted: jboolean, speaker: jboolean,
) -> jstring {
    to_jstr(&mut env, calls::set_call_audio_flags(muted != 0, speaker != 0))
}
