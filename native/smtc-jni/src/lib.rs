#![allow(non_snake_case)]

use jni::objects::JClass;
use jni::sys::{jint, jstring};
use jni::JNIEnv;

#[cfg(target_os = "windows")]
mod windows_smtc {
    use std::sync::OnceLock;
    use windows::{
        Foundation::TimeSpan,
        Media::Control::GlobalSystemMediaTransportControlsSessionManager,
    };

    static MANAGER: OnceLock<GlobalSystemMediaTransportControlsSessionManager> = OnceLock::new();

    fn manager() -> Option<&'static GlobalSystemMediaTransportControlsSessionManager> {
        if let Some(manager) = MANAGER.get() {
            return Some(manager);
        }

        let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
            .ok()?
            .get()
            .ok()?;

        Some(MANAGER.get_or_init(|| manager))
    }

    pub fn source_app_id() -> String {
        manager()
            .and_then(|manager| manager.GetCurrentSession().ok())
            .and_then(|session| session.SourceAppUserModelId().ok())
            .map(|value| value.to_string())
            .unwrap_or_default()
    }

    pub fn playback_status() -> i32 {
        manager()
            .and_then(|manager| manager.GetCurrentSession().ok())
            .and_then(|session| session.GetPlaybackInfo().ok())
            .and_then(|info| info.PlaybackStatus().ok())
            .map(|status| status.0)
            .unwrap_or_default()
    }

    pub fn song_info() -> String {
        let Some(session) = manager().and_then(|manager| manager.GetCurrentSession().ok()) else {
            return String::new();
        };
        let Ok(properties) = session.TryGetMediaPropertiesAsync().and_then(|operation| operation.get()) else {
            return String::new();
        };

        let title = properties.Title().map(|value| value.to_string()).unwrap_or_default();
        let artist = properties.Artist().map(|value| value.to_string()).unwrap_or_default();

        if title.is_empty() || artist.is_empty() {
            return String::new();
        }

        // The delimiter is reserved here; Kotlin receives title and artist separately.
        format!("{title}\u{1f}{artist}")
    }

    #[allow(dead_code)]
    fn _time_span_to_ms(value: TimeSpan) -> i64 {
        value.Duration / 10_000
    }
}

#[cfg(not(target_os = "windows"))]
mod windows_smtc {
    pub fn source_app_id() -> String { String::new() }
    pub fn playback_status() -> i32 { 0 }
    pub fn song_info() -> String { String::new() }
}

fn java_string(env: &mut JNIEnv, value: String) -> jstring {
    env.new_string(value).map(|value| value.into_raw()).unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_eu_tricht_gamesense_events_MystifySmtcBridge_getSmtcInfo(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    java_string(&mut env, windows_smtc::song_info())
}

#[no_mangle]
pub extern "system" fn Java_eu_tricht_gamesense_events_MystifySmtcBridge_getPlaybackStatus(
    _env: JNIEnv,
    _class: JClass,
) -> jint {
    windows_smtc::playback_status()
}

#[no_mangle]
pub extern "system" fn Java_eu_tricht_gamesense_events_MystifySmtcBridge_getSourceAppId(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    java_string(&mut env, windows_smtc::source_app_id())
}
