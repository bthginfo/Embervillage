//! A record of the last crash. If the game panics, what went wrong and where is written to `crash.txt` beside the
//! saves (and to the system log); the next time the game starts, the title screen shows it, so that it can be
//! read off a tablet without any tools.

use std::sync::atomic::{AtomicBool, Ordering};

fn path() -> std::path::PathBuf {
    crate::platform::data_dir().join("crash.txt")
}

/// Install the panic hook (the default hook still runs after it).
pub fn install() {
    read_prev_run();
    static ONCE: AtomicBool = AtomicBool::new(false);
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        // (every panic of its own place, also those Bevy catches and runs on after (a failing system is then skipped,
        // frame after frame, and only its consequences show): on the screen at once, with where it happened)
        {
            let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
                s.to_string()
            } else if let Some(s) = info.payload().downcast_ref::<String>() {
                s.clone()
            } else {
                "(unbekannt)".to_string()
            };
            let at = info.location().map(|l| format!("{}:{}", l.file().rsplit_once("/src/").map(|(a, b)| format!("{}/{b}", a.rsplit('/').next().unwrap_or(a))).unwrap_or_else(|| l.file().to_string()), l.line())).unwrap_or_default();
            let short: String = msg.replace('\n', " ").chars().take(200).collect();
            push_live(format!("Absturz in {at}: {short}"));
        }
        // (only the first panic is kept for the next start: the ones it sets off in other threads say less)
        if !ONCE.swap(true, Ordering::SeqCst) {
            let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
                s.to_string()
            } else if let Some(s) = info.payload().downcast_ref::<String>() {
                s.clone()
            } else {
                "(unbekannt)".to_string()
            };
            let at = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
            let thread = std::thread::current().name().unwrap_or("?").to_string();
            let text = format!("v{} · {} · Thread {}\n{}", env!("CARGO_PKG_VERSION"), at, thread, msg);
            bevy::log::error!("CRASH: {}", text);
            let _ = std::fs::create_dir_all(crate::platform::data_dir());
            let _ = std::fs::write(path(), &text);
        }
        prev(info);
    }));
}

/// What a failing system or command is answered with: written to the log and shown on the screen at once (the game
/// runs on without it). A system that panics is caught by Bevy and handed here too, so that a part of the renderer
/// that fails on a device, frame after frame, is named rather than only its consequences seen.
pub fn report_error(error: bevy::ecs::error::BevyError, ctx: bevy::ecs::error::ErrorContext) {
    let text = format!("{} `{}`: {}", ctx.kind(), ctx.name(), error);
    bevy::log::warn!("Encountered an error in {}", text);
    // (a panic is told by the panic hook already, with where it happened: here only that the system was skipped;
    // the error's own backtrace is left out)
    let what = error.to_string();
    let what = what.split("\n").next().unwrap_or("").trim().to_string();
    let name = ctx.name().to_string();
    let name = if name.starts_with('<') { String::new() } else { format!(" `{name}`") };
    let short: String = format!("{}{}: {}", ctx.kind(), name, what).chars().take(200).collect();
    push_live(format!("Übersprungen: {short}"));
}

/// Write a problem to the crash record (the first few only), and keep it for the screen.
pub fn record(text: &str) {
    use std::sync::atomic::AtomicU32;
    static COUNT: AtomicU32 = AtomicU32::new(0);
    if COUNT.fetch_add(1, Ordering::SeqCst) >= 3 {
        return;
    }
    let text = format!("v{} · {}", env!("CARGO_PKG_VERSION"), text);
    bevy::log::error!("PROBLEM: {}", text);
    // (on the screen at once, and kept for the next start)
    push_live(text);
}

/// A problem met while the game runs on (shown once as a message).
pub static NOTICE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// The render path seems not to work on this device (set from the log, or from a rendering error).
pub static PATH_TROUBLE: AtomicBool = AtomicBool::new(false);

/// If the render path does not work here, the next one is chosen for the next start (once per run), and the player
/// is told to start the game again. Nothing about the look changes: every path draws the same picture.
pub fn path_fallback(mut settings: bevy::prelude::ResMut<crate::settings::Settings>, mut done: bevy::prelude::Local<bool>) {
    if *done || !PATH_TROUBLE.load(Ordering::SeqCst) {
        return;
    }
    *done = true;
    // (compatible -> Bevy's own choice -> CPU -> compatible)
    let next = match settings.render_path {
        0 => 1,
        1 => 2,
        _ => 0,
    };
    settings.render_path = next;
    settings.save();
    let name = ["Kompatibel", "Automatisch", "CPU"][next as usize];
    push_live(format!("→ Grafikweg für dieses Gerät auf „{name}“ umgestellt (die Grafik bleibt gleich). Bitte die App ganz schließen und neu öffnen."));
}

/// What the graphics card cannot do no longer ends the game: it is written down (to be shown and sent), and the
/// game runs on without the one thing that failed. Only a lost device (the driver gave up) still ends it.
pub fn render_error_handler() -> bevy::render::error_handler::RenderErrorHandler {
    use bevy::render::error_handler::{ErrorType, RenderErrorHandler, RenderErrorPolicy};
    RenderErrorHandler(|err, main_world, _| {
        let short: String = err.description.chars().take(300).collect();
        record(&format!("Grafikfehler ({:?}): {}", err.ty, short));
        PATH_TROUBLE.store(true, Ordering::SeqCst);
        if err.ty == ErrorType::DeviceLost {
            main_world.write_message(bevy::app::AppExit::error());
            RenderErrorPolicy::StopRendering
        } else {
            RenderErrorPolicy::Ignore
        }
    })
}

/// The last crash, if there was one since it was last shown. A start that ended without any message in its first
/// minute (the system closed the game: too little memory, or a crash below Rust) is told of too, from the record
/// of how far that start had got.
pub fn last() -> Option<String> {
    static LAST: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    LAST.get_or_init(|| {
        let crash = std::fs::read_to_string(path()).ok();
        let _ = std::fs::rename(path(), crate::platform::data_dir().join("crash_last.txt"));
        let hang = std::fs::read_to_string(hang_path()).ok();
        let _ = std::fs::remove_file(hang_path());
        let text = match (crash, PREV_RUN.get().cloned().flatten()) {
            (Some(c), _) => c,
            (None, Some((phase, secs))) if phase != "background" && phase != "closed" => format!(
                "Das Spiel endete beim letzten Mal nach {}:{:02} min im Zustand „{phase}“ ohne Fehlermeldung – es wurde vom System beendet (Hänger, zu wenig Speicher oder Grafiktreiber).{}",
                (secs / 60.0) as u32,
                (secs % 60.0) as u32,
                hang.map(|h| format!(" {h}")).unwrap_or_default()
            ),
            _ => return None,
        };
        Some(text.chars().take(400).collect())
    })
    .clone()
}

// ---------------------------------------------------------------- how far a start got

/// How far the last start got (its phase and seconds), read once when the game starts.
static PREV_RUN: std::sync::OnceLock<Option<(String, f32)>> = std::sync::OnceLock::new();

fn run_path() -> std::path::PathBuf {
    crate::platform::data_dir().join("run.txt")
}

/// Read what the last start left behind (before this one overwrites it).
pub fn read_prev_run() {
    PREV_RUN.get_or_init(|| {
        let s = std::fs::read_to_string(run_path()).ok()?;
        let (phase, secs) = s.trim().split_once('|')?;
        Some((phase.to_string(), secs.parse().ok()?))
    });
}

fn write_run(phase: &str, secs: f32) {
    let _ = std::fs::create_dir_all(crate::platform::data_dir());
    let _ = std::fs::write(run_path(), format!("{phase}|{secs:.1}"));
}

/// Keep the record of this start: the phase it is in, and how long it has been running (every two seconds in the
/// first minute). Sent to the background, it is marked so (being closed there by the system is no crash).
pub fn track_run(
    time: bevy::prelude::Res<bevy::prelude::Time<bevy::prelude::Real>>,
    state: Option<bevy::prelude::Res<bevy::prelude::State<crate::states::AppState>>>,
    play: Option<bevy::prelude::Res<bevy::prelude::State<crate::states::PlayState>>>,
    mut life: bevy::prelude::MessageReader<bevy::window::AppLifecycle>,
    mut exit: bevy::prelude::MessageReader<bevy::app::AppExit>,
    mut last: bevy::prelude::Local<(f32, String)>,
    mut away: bevy::prelude::Local<bool>,
) {
    use bevy::window::AppLifecycle;
    let secs = time.elapsed_secs();
    for l in life.read() {
        match l {
            AppLifecycle::WillSuspend | AppLifecycle::Suspended => *away = true,
            AppLifecycle::WillResume | AppLifecycle::Running => *away = false,
            _ => {}
        }
    }
    let app = state.map(|s| *s.get());
    let mut phase = if *away {
        "background".to_string()
    } else {
        match (app, play.map(|p| *p.get())) {
            (Some(crate::states::AppState::Playing), Some(p)) => format!("{p:?}"),
            (Some(a), _) => format!("{a:?}"),
            _ => "Start".into(),
        }
    };
    if exit.read().next().is_some() {
        phase = "closed".into();
    }
    // (the watchdog sees the frames go by, and what state they are in)
    HEARTBEAT.store((secs * 1000.0) as u64 + 1, Ordering::SeqCst);
    if let Ok(mut p) = PHASE.lock() {
        if *p != phase {
            *p = phase.clone();
        }
    }
    if phase != last.1 || secs - last.0 >= 2.0 {
        write_run(&phase, secs);
        *last = (secs, phase);
    }
}

/// Show a problem met while running as a message, once.
pub fn notice_toast(mut toasts: bevy::prelude::MessageWriter<crate::ui::Toast>) {
    let Ok(mut n) = NOTICE.lock() else { return };
    if let Some(t) = n.take() {
        toasts.write(crate::ui::Toast::error(&t.chars().take(160).collect::<String>()));
    }
}

// ---------------------------------------------------------------- what goes wrong while it runs, on the screen

/// Errors met while running (from the log: Bevy, wgpu, the shader compiler), newest last, a few at most.
pub static LIVE: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

pub(crate) fn push_live(text: String) {
    let Ok(mut l) = LIVE.lock() else { return };
    let key: String = text.chars().take(70).collect();
    if l.iter().any(|x| x.starts_with(&key)) || l.len() >= 16 {
        return;
    }
    l.push(text.clone());
    drop(l);
    // (kept for the next start too)
    let _ = std::fs::create_dir_all(crate::platform::data_dir());
    let p = path();
    let old = std::fs::read_to_string(&p).unwrap_or_default();
    if old.len() < 4000 {
        let _ = std::fs::write(&p, if old.is_empty() { text } else { format!("{old}\n{text}") });
    }
}

struct MsgVisitor(String);

impl bevy::log::tracing::field::Visit for MsgVisitor {
    fn record_debug(&mut self, field: &bevy::log::tracing::field::Field, value: &dyn std::fmt::Debug) {
        if field.name() == "message" {
            self.0 = format!("{value:?}");
        }
    }
    fn record_str(&mut self, field: &bevy::log::tracing::field::Field, value: &str) {
        if field.name() == "message" {
            self.0 = value.to_string();
        }
    }
}

/// Catches every error in the log (and the warnings of the renderer), to be shown.
struct Catcher;

impl<S: bevy::log::tracing::Subscriber> bevy::log::tracing_subscriber::Layer<S> for Catcher {
    fn on_event(&self, event: &bevy::log::tracing::Event<'_>, _ctx: bevy::log::tracing_subscriber::layer::Context<'_, S>) {
        use bevy::log::tracing::Level;
        let md = event.metadata();
        let target = md.target();
        let render = ["bevy_render", "bevy_pbr", "bevy_core_pipeline", "wgpu", "naga", "bevy_ecs", "bevy_asset"].iter().any(|t| target.starts_with(t));
        if !(*md.level() == Level::ERROR || (*md.level() == Level::WARN && render)) {
            return;
        }
        let mut v = MsgVisitor(String::new());
        event.record(&mut v);
        let m = v.0;
        if m.starts_with("CRASH:") || m.starts_with("PROBLEM:") || m.contains("software rendering") || m.contains("DebandDither") || m.contains("Gilrs") || target.contains("alsa") || target.contains("cpal") {
            return;
        }
        let short: String = m.replace('\n', " ").chars().take(260).collect();
        // (a sign that the way the world is handed to the graphics chip does not work on this device)
        if ["batch sets", "preprocess", "indirect"].iter().any(|k| m.contains(k)) {
            PATH_TROUBLE.store(true, Ordering::SeqCst);
        }
        push_live(format!("{}: {}", target.split("::").next().unwrap_or(target), short));
    }
}

/// The log layer that catches the errors (for `LogPlugin::custom_layer`).
pub fn layer(_app: &mut bevy::prelude::App) -> Option<bevy::log::BoxedLayer> {
    Some(Box::new(Catcher))
}

#[derive(bevy::prelude::Component)]
pub struct LiveBox;

/// The errors met so far, in a small red box at the top of the screen (every state), as they come.
pub fn show_live(mut commands: bevy::prelude::Commands, boxes: bevy::prelude::Query<bevy::prelude::Entity, bevy::prelude::With<LiveBox>>, mut shown: bevy::prelude::Local<usize>, ga: Option<bevy::prelude::Res<crate::assets::GameAssets>>) {
    use bevy::prelude::*;
    let Some(ga) = ga else { return };
    let lines = LIVE.lock().map(|l| l.clone()).unwrap_or_default();
    if lines.len() == *shown {
        return;
    }
    *shown = lines.len();
    for b in &boxes {
        commands.entity(b).despawn();
    }
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, top: px(6), left: percent(18), width: percent(64), padding: UiRect::axes(px(10), px(6)), flex_direction: FlexDirection::Column, border_radius: BorderRadius::all(px(8)), ..default() },
            BackgroundColor(Color::srgba(0.3, 0.02, 0.02, 0.88)),
            GlobalZIndex(500),
            LiveBox,
        ))
        .with_children(|b| {
            b.spawn(crate::ui::theme::text(&ga, "Fehler erkannt – bitte ein Foto davon schicken:", crate::ui::theme::FontKind::Bold, 13.0, Color::srgb(1.0, 0.85, 0.5)));
            for l in &lines {
                b.spawn(crate::ui::theme::text(&ga, l.clone(), crate::ui::theme::FontKind::Ui, 11.5, Color::srgb(1.0, 0.95, 0.9)));
            }
        });
}

// ---------------------------------------------------------------- a watchdog for hangs

fn hang_path() -> std::path::PathBuf {
    crate::platform::data_dir().join("hang.txt")
}

static HEARTBEAT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static PHASE: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// A thread that notices when the game stops drawing for more than three seconds while it is in front (a hang),
/// and writes down in which state: shown on the next start if the system then closes the game.
pub fn start_watchdog() {
    let _ = std::thread::Builder::new().name("watchdog".into()).spawn(|| {
        let mut last = 0u64;
        let mut still = 0u32;
        let mut told = false;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(500));
            let beat = HEARTBEAT.load(Ordering::SeqCst);
            let phase = PHASE.lock().map(|p| p.clone()).unwrap_or_default();
            if beat == 0 || beat != last || phase == "background" {
                // (it goes on: what looked like a hang was only a long frame, such as building the world)
                if told {
                    let _ = std::fs::remove_file(hang_path());
                }
                last = beat;
                still = 0;
                told = false;
                continue;
            }
            still += 1;
            if still >= 6 && !told {
                told = true;
                let text = format!("v{} · Hänger: das Spiel stand {} s still (Zustand „{phase}“, nach {}:{:02} min)", env!("CARGO_PKG_VERSION"), still / 2, beat / 60000, (beat / 1000) % 60);
                let _ = std::fs::create_dir_all(crate::platform::data_dir());
                let _ = std::fs::write(hang_path(), text);
            }
        }
    });
}
