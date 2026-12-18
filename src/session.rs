//! The running game: the [`Game`] state as a resource, the player's commands applied to it (and what happened sent
//! on as [`GameEvent`]s, or why not shown), the clock, the night, and saving each morning.

use crate::game::{tuning, Cmd, Ev, Game};
use crate::states::{in_world, AppState, PlayState};
use crate::ui::Toast;
use bevy::prelude::*;

/// Something the player does (from the buttons, a menu, the test bot).
#[derive(Message, Clone, Copy, Debug)]
pub struct PlayerCommand(pub Cmd);

/// Something that happened in the game.
#[derive(Message, Clone, Debug)]
pub struct GameEvent(pub Ev);

#[derive(Resource)]
pub struct Session {
    pub slot: usize,
    /// real seconds toward the next ten minutes
    pub acc: f32,
}

impl Default for Session {
    fn default() -> Self {
        Session { slot: 0, acc: 0.0 }
    }
}

/// The night between two days: how far the screen has gone dark, and the report.
#[derive(Resource, Default)]
pub struct Night {
    pub t: f32,
    pub fainted: bool,
    pub sale: u64,
    pub level_ups: Vec<String>,
}

fn apply_commands(
    mut game: ResMut<Game>,
    mut cmds: MessageReader<PlayerCommand>,
    mut evs: MessageWriter<GameEvent>,
    mut toasts: MessageWriter<Toast>,
    mut next: ResMut<NextState<PlayState>>,
    mut night: ResMut<Night>,
) {
    for PlayerCommand(c) in cmds.read() {
        match game.apply(*c) {
            Ok(list) => {
                for e in list {
                    match &e {
                        Ev::Slept | Ev::Fainted => {
                            *night = Night { t: 0.0, fainted: matches!(e, Ev::Fainted), sale: game.last_sale, level_ups: std::mem::take(&mut night.level_ups) };
                            next.set(PlayState::Night);
                        }
                        Ev::LevelUp(s, l) => {
                            night.level_ups.push(format!("{} – Stufe {}", s.name(), l));
                            toasts.write(Toast::banner(&format!("{} Stufe {}!", s.name(), l), "Du bist besser geworden."));
                        }
                        Ev::Note(s) => {
                            toasts.write(Toast::info(s));
                        }
                        Ev::Dropped(st) => {
                            toasts.write(Toast::error(&format!("Kein Platz für {}× {}", st.count, st.item.name())));
                        }
                        _ => {}
                    }
                    evs.write(GameEvent(e));
                }
            }
            Err(no) => {
                toasts.write(Toast::error(&no.0));
            }
        }
    }
}

fn tick_clock(time: Res<Time>, mut s: ResMut<Session>, mut cmds: MessageWriter<PlayerCommand>) {
    s.acc += time.delta_secs();
    let step = tuning::REAL_SECONDS_PER_10_MIN * crate::devtools::time_scale();
    if s.acc >= step {
        s.acc -= step;
        cmds.write(PlayerCommand(Cmd::Tick(10)));
    }
}

fn sync_daylight(game: Res<Game>, s: Res<Session>, mut dl: ResMut<crate::paint::DayLight>, play: Option<Res<State<PlayState>>>) {
    let frac = if play.is_some_and(|p| *p.get() == PlayState::World) { s.acc / tuning::REAL_SECONDS_PER_10_MIN * 10.0 / 60.0 } else { 0.0 };
    let h = game.hour() + frac;
    if (dl.hour - h).abs() > 1e-3 {
        dl.hour = h;
    }
}

/// Save now (in the morning, and when leaving to the title).
pub fn save_now(game: &Game, s: &Session, toasts: &mut MessageWriter<Toast>) {
    match crate::save::save(s.slot, game) {
        Ok(()) => {}
        Err(e) => {
            toasts.write(Toast::error(&format!("Speichern fehlgeschlagen: {e}")));
        }
    }
}

pub struct SessionPlugin;

impl Plugin for SessionPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<PlayerCommand>()
            .add_message::<GameEvent>()
            .init_resource::<Session>()
            .init_resource::<Night>()
            .add_systems(Update, (tick_clock.run_if(in_world), apply_commands, sync_daylight).chain().run_if(in_state(AppState::Playing)).after(crate::player::PlayerSet));
    }
}
