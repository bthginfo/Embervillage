//! App flow: Boot → Title → (CharCreate) → Loading → Playing.

use bevy::prelude::*;

#[derive(States, Default, Clone, Copy, Eq, PartialEq, Hash, Debug)]
pub enum AppState {
    #[default]
    Boot,
    Title,
    CharCreate,
    Loading,
    Playing,
}

/// What has input focus while playing. The world (and the clock) only runs in `World`.
#[derive(SubStates, Default, Clone, Copy, Eq, PartialEq, Hash, Debug)]
#[source(AppState = AppState::Playing)]
pub enum PlayState {
    #[default]
    World,
    /// the backpack, crafting, skills, the map
    Menu,
    /// talking to someone
    Dialogue,
    /// at a shop's counter or the shipping bin
    Shop,
    /// a question to answer (sleep now?)
    Confirm,
    /// the night: the screen goes dark, the day's report
    Night,
    /// a page of the tale is being read
    Story,
}

/// Run condition: world simulation is active.
pub fn sim_running(state: Option<Res<State<PlayState>>>) -> bool {
    matches!(state.map(|s| *s.get()), Some(PlayState::World))
}

pub fn in_world(state: Option<Res<State<PlayState>>>) -> bool {
    matches!(state.map(|s| *s.get()), Some(PlayState::World))
}

/// Pause virtual time whenever a full-screen panel is open (single-player courtesy).
fn pause_time(state: Res<State<PlayState>>, mut time: ResMut<Time<Virtual>>) {
    let run = matches!(state.get(), PlayState::World | PlayState::Night);
    if run && time.is_paused() {
        time.unpause();
    } else if !run && !time.is_paused() {
        time.pause();
    }
}

fn unpause_on_exit(mut time: ResMut<Time<Virtual>>) {
    time.unpause();
}

pub struct StatesPlugin;

impl Plugin for StatesPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>()
            .add_sub_state::<PlayState>()
            .add_systems(Update, pause_time.run_if(in_state(AppState::Playing)))
            .add_systems(OnExit(AppState::Playing), unpause_on_exit);
    }
}
