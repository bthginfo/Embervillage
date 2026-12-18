//! Sounds: short effects for what happens (a hoe in the soil, a coin, a level), gentle music by place and time of
//! day, and the sound of the land around (birds by day, crickets at night).

use crate::game::items::Item;
use crate::game::Ev;
use crate::session::GameEvent;
use crate::settings::Settings;
use crate::states::AppState;
use crate::world::layout::ZoneId;
use crate::world::CurrentZone;
use bevy::audio::{AudioSink, AudioSinkPlayback, PlaybackMode, Volume};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::window::AppLifecycle;

#[derive(Message, Clone, Copy)]
pub struct Sfx {
    pub id: &'static str,
    pub volume: f32,
}

impl Sfx {
    pub fn ui(id: &'static str) -> Self {
        Self { id, volume: 1.0 }
    }
}

#[derive(Resource, Default)]
pub struct SoundBank {
    sfx: HashMap<&'static str, Handle<AudioSource>>,
}

const SFX_IDS: &[&str] = &[
    "ui_move", "ui_confirm", "ui_back", "ui_open", "ui_close", "ui_error", "ui_tab", "quest_accept", "quest_progress", "quest_complete", "level_up", "loot_coin", "loot_item",
    "discover", "swing_1", "swing_2", "hit_1", "hit_2", "hit_metal", "step_1", "step_2", "step_3", "gather", "chest_open", "buy", "sell", "potion", "heal", "hearth", "slime",
];
const MUSIC_IDS: &[&str] = &["title", "meadow", "town", "sky", "tide", "frost", "crystal", "finale"];
const AMBIENT_IDS: &[&str] = &["amb_meadow", "amb_forest", "amb_town", "amb_frost", "amb_tide", "amb_crypt"];

fn load_sounds(mut bank: ResMut<SoundBank>, server: Res<AssetServer>) {
    for id in SFX_IDS {
        bank.sfx.insert(id, server.load(format!("audio/sfx/{id}.ogg")));
    }
}

fn play_sfx(mut commands: Commands, mut msgs: MessageReader<Sfx>, bank: Res<SoundBank>, settings: Res<Settings>, time: Res<Time<Real>>, mut recent: Local<HashMap<&'static str, f32>>) {
    let now = time.elapsed_secs();
    for (n, m) in msgs.read().enumerate() {
        if n > 6 {
            break;
        }
        let Some(h) = bank.sfx.get(m.id) else { continue };
        if recent.get(m.id).is_some_and(|t| now - t < 0.05) {
            continue;
        }
        let vol = settings.sfx_volume * m.volume;
        if vol < 0.01 {
            continue;
        }
        recent.insert(m.id, now);
        let speed = if m.id.starts_with("step") || m.id.starts_with("hit") || m.id.starts_with("swing") { 0.92 + ((now * 997.0) % 0.16) } else { 1.0 };
        commands.spawn((AudioPlayer::new(h.clone()), PlaybackSettings { mode: PlaybackMode::Despawn, volume: Volume::Linear(vol), speed, ..default() }));
    }
}

/// What happened, heard.
fn event_sounds(mut events: MessageReader<GameEvent>, mut sfx: MessageWriter<Sfx>) {
    for GameEvent(e) in events.read() {
        let s = match e {
            Ev::Swing(Item::Scythe | Item::Sword) => Sfx { id: "swing_2", volume: 0.7 },
            Ev::Swing(Item::WateringCan) => Sfx { id: "slime", volume: 0.45 },
            Ev::Swing(_) => Sfx { id: "swing_1", volume: 0.6 },
            Ev::Hit { broken: true, .. } => Sfx { id: "hit_2", volume: 0.8 },
            Ev::Hit { .. } => Sfx { id: "hit_metal", volume: 0.6 },
            Ev::Tilled(_) => Sfx { id: "hit_1", volume: 0.45 },
            Ev::Planted(..) | Ev::Placed(..) => Sfx { id: "gather", volume: 0.6 },
            Ev::Harvested(..) => Sfx { id: "loot_item", volume: 0.8 },
            Ev::Got(_) => Sfx { id: "gather", volume: 0.5 },
            Ev::Shipped(_) => Sfx { id: "sell", volume: 0.7 },
            Ev::Money(m) if *m > 0 => Sfx { id: "loot_coin", volume: 0.8 },
            Ev::LevelUp(..) => Sfx { id: "level_up", volume: 0.9 },
            Ev::Ate(..) => Sfx { id: "potion", volume: 0.7 },
            Ev::Refilled => Sfx { id: "slime", volume: 0.6 },
            Ev::Slept => Sfx { id: "hearth", volume: 0.7 },
            Ev::WildHit { broken: true, .. } => Sfx { id: "hit_2", volume: 0.8 },
            Ev::WildHit { .. } => Sfx { id: "hit_1", volume: 0.6 },
            Ev::GuideDone(_) => Sfx { id: "quest_progress", volume: 0.9 },
            Ev::BeaconLit => Sfx { id: "resurrect", volume: 1.0 },
            Ev::Chapter(_) => Sfx { id: "quest_complete", volume: 1.0 },
            Ev::QuestReady(..) => Sfx { id: "quest_progress", volume: 0.9 },
            Ev::QuestDone(..) => Sfx { id: "quest_complete", volume: 0.9 },
            Ev::Met(_) => Sfx { id: "discover", volume: 0.7 },
            Ev::Gifted(..) => Sfx { id: "chest_open", volume: 0.6 },
            Ev::Bought(_) => Sfx { id: "buy", volume: 0.7 },
            Ev::Sold(..) => Sfx { id: "sell", volume: 0.7 },
            Ev::Crafted(_) => Sfx { id: "quest_accept", volume: 0.7 },
            Ev::Built(_) | Ev::Upgraded(..) => Sfx { id: "quest_complete", volume: 0.9 },
            Ev::NewAnimal(_) | Ev::Born(_) => Sfx { id: "discover", volume: 0.8 },
            Ev::Petted(_) => Sfx { id: "gather", volume: 0.5 },
            Ev::RockHit { broken: true, .. } => Sfx { id: "hit_2", volume: 0.8 },
            Ev::RockHit { .. } => Sfx { id: "hit_1", volume: 0.6 },
            Ev::Hurt(_) => Sfx { id: "hit_metal", volume: 0.6 },
            Ev::Floor(_) => Sfx { id: "chest_open", volume: 0.5 },
            Ev::Caught(_) => Sfx { id: "loot_item", volume: 0.9 },
            Ev::Loaded(..) => Sfx { id: "gather", volume: 0.6 },
            Ev::Inside(_) => Sfx { id: "chest_open", volume: 0.4 },
            Ev::Furnished(..) => Sfx { id: "gather", volume: 0.6 },
            Ev::HomeUpgraded(_) | Ev::Decorated | Ev::GreenhouseBuilt | Ev::Enlarged(_) => Sfx { id: "quest_complete", volume: 0.9 },
            _ => continue,
        };
        sfx.write(s);
    }
}

#[derive(Component)]
struct MusicTrack {
    fade: f32,
    target: f32,
    ambient: bool,
}

#[derive(Resource, Default)]
pub struct MusicState {
    current: Option<&'static str>,
    ambient: Option<&'static str>,
}

/// Music and the land's sound are read when they are first played (not all at the start: they are the largest
/// files, and only two play at a time), and given back when their track ends.
fn start_track(commands: &mut Commands, server: &AssetServer, id: &'static str, ambient: bool) {
    debug_assert!(if ambient { AMBIENT_IDS.contains(&id) } else { MUSIC_IDS.contains(&id) }, "no such track: {id}");
    let h: Handle<AudioSource> = server.load(format!("audio/{}/{id}.ogg", if ambient { "ambient" } else { "music" }));
    commands.spawn((AudioPlayer::new(h), PlaybackSettings { mode: PlaybackMode::Loop, volume: Volume::Linear(0.0), ..default() }, MusicTrack { fade: 0.0, target: 1.0, ambient }));
}

/// The music of the place (and quiet at night), and the land's own sound.
fn music_director(mut commands: Commands, server: Res<AssetServer>, mut state: ResMut<MusicState>, app: Res<State<AppState>>, zone: Option<Res<CurrentZone>>, day: Res<crate::paint::DayLight>, mut tracks: Query<&mut MusicTrack>) {
    let (want, amb): (Option<&'static str>, Option<&'static str>) = match app.get() {
        AppState::Boot => return,
        AppState::Title | AppState::CharCreate | AppState::Loading => (Some("title"), None),
        AppState::Playing => {
            let z = zone.map(|z| z.0).unwrap_or(ZoneId::Farm);
            let night = !(6.0..20.0).contains(&day.hour);
            let music = match z {
                ZoneId::Farm | ZoneId::Meadow | ZoneId::Blossom => {
                    if night {
                        "sky"
                    } else {
                        "meadow"
                    }
                }
                ZoneId::Village => "town",
                ZoneId::Forest | ZoneId::Autumn | ZoneId::Moor => "sky",
                ZoneId::Coast | ZoneId::Lake => "tide",
                ZoneId::Mountain | ZoneId::Frost => "frost",
                ZoneId::Under => "crystal",
                ZoneId::Indoor => "town",
            };
            let amb = match z {
                ZoneId::Village => "amb_town",
                ZoneId::Forest | ZoneId::Autumn | ZoneId::Moor => "amb_forest",
                ZoneId::Coast | ZoneId::Lake => "amb_tide",
                ZoneId::Mountain | ZoneId::Frost => "amb_frost",
                ZoneId::Under => "amb_crypt",
                _ if night => "amb_forest",
                _ => "amb_meadow",
            };
            (Some(music), (z != ZoneId::Indoor).then_some(amb))
        }
    };
    if want != state.current {
        for mut t in &mut tracks {
            if !t.ambient {
                t.target = 0.0;
            }
        }
        if let Some(w) = want {
            start_track(&mut commands, &server, w, false);
        }
        state.current = want;
    }
    if amb != state.ambient {
        for mut t in &mut tracks {
            if t.ambient {
                t.target = 0.0;
            }
        }
        if let Some(a) = amb {
            start_track(&mut commands, &server, a, true);
        }
        state.ambient = amb;
    }
}

fn fade_tracks(mut commands: Commands, time: Res<Time<Real>>, settings: Res<Settings>, mut q: Query<(Entity, &mut MusicTrack, Option<&mut AudioSink>)>) {
    let dt = time.delta_secs();
    for (e, mut t, sink) in &mut q {
        let speed = if t.target > t.fade { 0.4 } else { 0.7 };
        if t.fade < t.target {
            t.fade = (t.fade + dt * speed).min(t.target);
        } else {
            t.fade = (t.fade - dt * speed).max(t.target);
        }
        let base = if t.ambient { settings.sfx_volume * 0.5 } else { settings.music_volume * 0.7 };
        if let Some(mut s) = sink {
            s.set_volume(Volume::Linear(t.fade * base));
        }
        if t.target <= 0.0 && t.fade <= 0.0 {
            commands.entity(e).despawn();
        }
    }
}

/// Footsteps while walking.
fn footsteps(time: Res<Time>, player: Query<&crate::player::Mover, With<crate::player::Player>>, mut acc: Local<f32>, mut idx: Local<usize>, mut sfx: MessageWriter<Sfx>) {
    let Ok(mv) = player.single() else { return };
    let v = mv.vel.length();
    if v < 0.8 {
        *acc = 0.0;
        return;
    }
    *acc += time.delta_secs() * v * 0.55;
    if *acc >= 1.0 {
        *acc = 0.0;
        *idx = (*idx + 1) % 3;
        sfx.write(Sfx { id: ["step_1", "step_2", "step_3"][*idx], volume: 0.45 });
    }
}

/// Everything is quiet while Android has the app in the background.
fn lifecycle(mut ev: MessageReader<AppLifecycle>, mut sinks: Query<&mut AudioSink>) {
    for e in ev.read() {
        match e {
            AppLifecycle::Suspended | AppLifecycle::WillSuspend => {
                for s in &mut sinks {
                    s.pause();
                }
            }
            AppLifecycle::Running | AppLifecycle::WillResume => {
                for s in &mut sinks {
                    s.play();
                }
            }
            _ => {}
        }
    }
}

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Sfx>()
            .init_resource::<SoundBank>()
            .init_resource::<MusicState>()
            .add_systems(Startup, load_sounds)
            .add_systems(Update, (event_sounds, play_sfx, music_director, fade_tracks, lifecycle).chain())
            .add_systems(Update, footsteps.run_if(in_state(AppState::Playing).and_then(crate::states::sim_running)));
    }
}

#[cfg(test)]
mod file_tests {
    use super::*;

    /// Sounds are read by name when they are first played: every name must have its file.
    #[test]
    fn every_sound_has_its_file() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/audio");
        for (dir, ids) in [("sfx", SFX_IDS), ("music", MUSIC_IDS), ("ambient", AMBIENT_IDS)] {
            for id in ids {
                assert!(root.join(dir).join(format!("{id}.ogg")).is_file(), "missing: audio/{dir}/{id}.ogg");
            }
        }
    }
}
