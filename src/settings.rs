//! Player-facing options, persisted as JSON next to the save files.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub enum Quality {
    Low,
    #[default]
    Medium,
    High,
}

impl Quality {
    pub fn label(self) -> &'static str {
        match self {
            Quality::Low => "Niedrig",
            Quality::Medium => "Mittel",
            Quality::High => "Hoch",
        }
    }
    pub fn next(self) -> Self {
        match self {
            Quality::Low => Quality::Medium,
            Quality::Medium => Quality::High,
            Quality::High => Quality::Low,
        }
    }
    pub fn prev(self) -> Self {
        match self {
            Quality::Low => Quality::High,
            Quality::Medium => Quality::Low,
            Quality::High => Quality::Medium,
        }
    }
}

#[derive(Resource, Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub camera_sensitivity: f32,
    pub invert_y: bool,
    pub camera_auto_follow: bool,
    pub damage_numbers: bool,
    pub ui_scale: f32,
    pub quality: Quality,
    pub show_fps: bool,
    pub rumble: bool,
    pub screen_shake: f32,
    pub auto_loot: bool,
    /// The hero strikes, shoots or casts a staff's bolt at the foe of the fight between spells (weaker than a spell).
    pub auto_attack: bool,
    /// How the world is handed to the graphics chip (see `renderpath`): 0 compatible (GPU preprocessing without GPU
    /// culling; the default on Android), 1 Bevy's own choice for the device (the default elsewhere), 2 on the CPU.
    /// Takes effect after a restart.
    pub render_path: u8,
    /// How far the game has eased the picture by itself because the device could not keep up (see
    /// `render_scale::ease`): 0 not at all, 1 a little coarser, 2 coarser and without glow.
    pub ease: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            music_volume: 0.55,
            sfx_volume: 0.8,
            camera_sensitivity: 1.0,
            invert_y: false,
            camera_auto_follow: true,
            damage_numbers: true,
            ui_scale: 1.0,
            // (the phone, a Galaxy S24 Ultra class device, has the stronger GPU; the tablet runs Medium)
            // (a projector's or a TV box's chip is the weakest of them)
            quality: if crate::platform::is_tv() {
                Quality::Low
            } else if crate::platform::is_phone() {
                Quality::High
            } else if crate::platform::android_like() {
                Quality::Medium
            } else {
                Quality::High
            },
            show_fps: false,
            rumble: true,
            screen_shake: 1.0,
            auto_loot: true,
            auto_attack: true,
            render_path: if crate::platform::android_like() { 0 } else { 1 },
            ease: 0,
        }
    }
}

fn path() -> std::path::PathBuf {
    crate::platform::data_dir().join("settings.json")
}

impl Settings {
    pub fn load() -> Self {
        let mut s: Settings = std::fs::read_to_string(path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        // (for testing the look of each preset on the desktop)
        match std::env::var("EMBERVILLAGE_QUALITY").unwrap_or_default().as_str() {
            "low" => s.quality = Quality::Low,
            "medium" => s.quality = Quality::Medium,
            "high" => s.quality = Quality::High,
            _ => {}
        }
        s
    }
    pub fn save(&self) {
        let p = path();
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(p, s);
        }
    }
}

/// The height (in UI units) the screen is laid out for: the tablet's 800, and on the phone a little less, so that
/// the same menus come out larger on its small screen.
pub fn ui_canvas_height() -> f32 {
    // (and on the TV, read from across the room, larger again)
    if crate::platform::is_tv() {
        710.0
    } else if crate::platform::is_phone() {
        680.0
    } else {
        800.0
    }
}

fn apply_ui_scale(settings: Res<Settings>, mut ui_scale: ResMut<UiScale>, windows: Query<&Window, With<bevy::window::PrimaryWindow>>, mut last: Local<f32>) {
    let h = windows.single().map(|w| w.height()).unwrap_or(800.0);
    let fit = (h / ui_canvas_height()).clamp(0.4, 1.6);
    let want = settings.ui_scale * fit;
    if settings.is_changed() || (want - *last).abs() > 1e-3 {
        ui_scale.0 = want;
        *last = want;
    }
}

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Settings::load()).add_systems(Update, apply_ui_scale);
    }
}
