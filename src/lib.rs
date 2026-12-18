//! Embervillage – a cosy farming and life game on an island, for Android tablets and phones (controller or touch)
//! and the desktop.

// (Bevy systems take many parameters and queries with long types: that is the way of the engine)
#![allow(clippy::type_complexity, clippy::too_many_arguments)]

pub mod assets;
pub mod audio;
pub mod beaconview;
pub mod below;
pub mod crashlog;
pub mod devtools;
pub mod farmview;
pub mod feel;
pub mod game;
pub mod input;
pub mod models;
pub mod festview;
pub mod npcview;
pub mod pacing;
pub mod paint;
pub mod platform;
pub mod player;
pub mod render_scale;
pub mod renderpath;
pub mod save;
pub mod session;
pub mod settings;
pub mod states;
pub mod touch;
pub mod ui;
pub mod util;
pub mod fishing;
pub mod houseview;
pub mod ranchview;
pub mod wildview;
pub mod world;

use bevy::asset::AssetMetaCheck;
use bevy::camera::Hdr;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::log::LogPlugin;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::view::Msaa;
use bevy::window::{PresentMode, WindowMode};
use settings::{Quality, Settings};

/// The 3D camera's look by the quality setting (bloom, HDR, MSAA).
fn apply_camera_quality(mut commands: Commands, settings: Res<Settings>, cams: Query<(Entity, Has<Bloom>), With<Camera3d>>, added: Query<Entity, Added<Camera3d>>) {
    if !settings.is_changed() && added.is_empty() {
        return;
    }
    let android = crate::platform::android_like();
    for (e, has_bloom) in &cams {
        // (no glow where the game had to ease its picture twice: see `render_scale::ease`)
        let want_bloom = settings.quality == Quality::High && settings.ease < 2;
        let mut ec = commands.entity(e);
        if want_bloom && !has_bloom {
            ec.insert((Hdr, Bloom { intensity: 0.12, ..Bloom::NATURAL }, Tonemapping::None));
        } else if !want_bloom && has_bloom {
            ec.remove::<(Bloom, Hdr)>();
        }
        if android {
            ec.insert(Msaa::Off);
        } else {
            ec.insert(if settings.quality == Quality::Low { Msaa::Off } else { Msaa::Sample4 });
        }
    }
}

#[bevy_main]
pub fn main() {
    crashlog::install();
    crashlog::start_watchdog();
    let android = cfg!(target_os = "android");
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Embervillage".into(),
                    // (EMBERVILLAGE_WINDOW=1300x600 tries out a phone's shape on the desktop)
                    resolution: std::env::var("EMBERVILLAGE_WINDOW")
                        .ok()
                        .and_then(|v| v.split_once('x').and_then(|(w, h)| Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?))))
                        .unwrap_or((1280, 800))
                        .into(),
                    mode: if android { WindowMode::BorderlessFullscreen(MonitorSelection::Primary) } else { WindowMode::Windowed },
                    present_mode: PresentMode::AutoVsync,
                    resizable: !android,
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin { meta_check: AssetMetaCheck::Never, ..default() })
            .set(bevy::render::RenderPlugin {
                render_creation: bevy::render::settings::RenderCreation::Automatic(Box::new(bevy::render::settings::WgpuSettings {
                    constrained_limits: renderpath::test_limits(),
                    disabled_features: renderpath::disabled_features(),
                    ..default()
                })),
                ..default()
            })
            .set(LogPlugin {
                filter: "wgpu=error,naga=warn,bevy_render=info,bevy_gltf=warn,embervillage=info".into(),
                // (errors are also caught to be shown on the screen, for a device without a console)
                custom_layer: crashlog::layer,
                ..default()
            }),
    );
    renderpath::apply(&mut app, settings::Settings::load().render_path);
    renderpath::load_camera_fix();
    renderpath::add_diagnosis(&mut app);
    app.insert_resource(ClearColor(Color::srgb(0.72, 0.86, 1.0)))
        .insert_resource(GlobalAmbientLight { color: Color::srgb(0.86, 0.88, 1.0), brightness: 560.0, ..default() })
        .insert_resource(util::Rng::default())
        .add_plugins((
            platform::PlatformPlugin,
            pacing::PacingPlugin,
            settings::SettingsPlugin,
            input::InputPlugin,
            touch::TouchPlugin,
            states::StatesPlugin,
            assets::AssetsPlugin,
            world::WorldPlugin,
            paint::PaintPlugin,
            render_scale::RenderScalePlugin,
            models::ModelsPlugin,
        ))
        .add_plugins((session::SessionPlugin, player::PlayerPlugin, farmview::FarmViewPlugin, npcview::NpcViewPlugin, festview::FestViewPlugin, beaconview::BeaconViewPlugin, wildview::WildViewPlugin, below::BelowPlugin, ranchview::RanchViewPlugin, houseview::HouseViewPlugin, fishing::FishingPlugin, audio::AudioPlugin, feel::FeelPlugin, ui::UiPlugin, devtools::DevPlugin))
        .add_systems(Update, (apply_camera_quality, crashlog::notice_toast.run_if(in_state(states::AppState::Playing))));
    app.add_systems(Last, crashlog::track_run);
    app.add_systems(Update, (crashlog::show_live, crashlog::path_fallback));
    // (a failing system or command, or something the graphics card cannot do, is written down and the game runs on)
    app.set_error_handler(crashlog::report_error);
    app.insert_resource(crashlog::render_error_handler());
    app.run();
}
