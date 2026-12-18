//! Platform abstraction (desktop vs. Android).

#[cfg(target_os = "android")]
pub mod android;

use bevy::prelude::*;
use std::path::PathBuf;

/// Is this the phone build (touch controls, phone layout)? The phone APK is its own app
/// (`com.embervillage.game.phone`); on the desktop `EMBERVILLAGE_PHONE=1` tries it out.
/// Does the game take the paths it takes on Android (its default quality and render path, no MSAA, the 3D view drawn
/// at a fraction of the resolution into an image)? On Android, and on the desktop with `EMBERVILLAGE_ANDROID=1`, to see
/// there what a tablet or phone does (with `EMBERVILLAGE_PHONE=1` the phone's).
pub fn android_like() -> bool {
    cfg!(target_os = "android") || std::env::var("EMBERVILLAGE_ANDROID").is_ok_and(|v| v != "0")
}

pub fn is_phone() -> bool {
    static PHONE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *PHONE.get_or_init(|| {
        if std::env::var("EMBERVILLAGE_PHONE").is_ok_and(|v| v != "0") {
            return true;
        }
        // (on Android a process's command line is its package name)
        std::fs::read("/proc/self/cmdline")
            .map(|b| String::from_utf8_lossy(&b).trim_end_matches('\0').ends_with(".phone"))
            .unwrap_or(false)
    })
}

/// Is this the TV build (Google TV / Android TV: a projector or a television, played from the sofa with a
/// controller)? Its own app (`com.embervillage.game.tv`); on the desktop `EMBERVILLAGE_TV=1` tries it out.
pub fn is_tv() -> bool {
    static TV: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *TV.get_or_init(|| {
        if std::env::var("EMBERVILLAGE_TV").is_ok_and(|v| v != "0") {
            return true;
        }
        std::fs::read("/proc/self/cmdline")
            .map(|b| String::from_utf8_lossy(&b).trim_end_matches('\0').ends_with(".tv"))
            .unwrap_or(false)
    })
}

/// Directory where saves and settings live.
pub fn data_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        if let Some(p) = android::data_dir() {
            return p;
        }
        return PathBuf::from("/data/local/tmp/embervillage");
    }
    #[cfg(not(target_os = "android"))]
    {
        if let Ok(dir) = std::env::var("EMBERVILLAGE_DATA") {
            return PathBuf::from(dir);
        }
        let base = std::env::var("HOME").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("."));
        base.join(".local/share/embervillage")
    }
}

/// Fire-and-forget controller vibration.
pub fn rumble(duration_ms: u32, strength: f32) {
    #[cfg(target_os = "android")]
    android::request_rumble(duration_ms, strength);
    #[cfg(not(target_os = "android"))]
    {
        let _ = (duration_ms, strength);
    }
}

/// True once if the OS "back" gesture/button was used (Android).
pub fn take_system_back() -> bool {
    #[cfg(target_os = "android")]
    {
        return android::take_system_back();
    }
    #[cfg(not(target_os = "android"))]
    false
}

pub struct PlatformPlugin;

impl Plugin for PlatformPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(target_os = "android")]
        app.add_plugins(android::AndroidPlatformPlugin);
        let _ = app;
    }
}
