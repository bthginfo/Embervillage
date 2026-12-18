//! Testing the game by playing it: `EMBERVILLAGE_AUTOTEST=<scenario>` starts a new farm from the title, presses the
//! buttons a player would press and writes screenshots (and a short log) to `EMBERVILLAGE_SHOTS`. Desktop only.
//!
//! Scenarios: `farm` (a first day: till, sow, water, the menus, the bin, going to bed, the next morning, dusk and
//! night), `tour` (the island's places, one picture each).
//!
//! `EMBERVILLAGE_TIME_SCALE=0.1` makes the day run ten times as fast.

use crate::game::{Cmd, Game};
use crate::input::{Btn, Controls};
use crate::player::{GameCamera, Player};
use crate::session::PlayerCommand;
use crate::states::{AppState, PlayState};
use crate::ui::OpenPanel;
use crate::world::terrain::{ground_height, Terrain};
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use std::io::Write;

/// How much longer (than normal) a game minute takes: below 1 the day runs faster.
pub fn time_scale() -> f32 {
    static SCALE: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *SCALE.get_or_init(|| std::env::var("EMBERVILLAGE_TIME_SCALE").ok().and_then(|v| v.parse::<f32>().ok()).filter(|v| *v > 0.0).unwrap_or(1.0))
}

#[derive(Resource)]
pub struct AutoTest {
    pub scenario: String,
    pub shots: String,
    /// seconds in the current state
    pub t: f32,
    pub step: usize,
    pub hold: Vec<(Btn, f32)>,
    pub move_axis: Vec2,
    pub log: Vec<String>,
    pub slot: Option<usize>,
    pub last_state: Option<AppState>,
}

fn setup(mut commands: Commands) {
    let Ok(s) = std::env::var("EMBERVILLAGE_AUTOTEST") else { return };
    let shots = std::env::var("EMBERVILLAGE_SHOTS").unwrap_or_else(|_| "/tmp/embervillage-shots".into());
    let _ = std::fs::create_dir_all(&shots);
    info!("AUTOTEST scenario={s} shots={shots}");
    commands.insert_resource(AutoTest { scenario: s, shots, t: 0.0, step: 0, hold: vec![], move_axis: Vec2::ZERO, log: vec![], slot: None, last_state: None });
}

fn inject(mut at: Option<ResMut<AutoTest>>, mut c: ResMut<Controls>, time: Res<Time<Real>>) {
    let Some(at) = at.as_mut() else { return };
    let dt = time.delta_secs();
    if let Some(i) = at.slot.take() {
        c.key_slot = Some(i);
    }
    if at.move_axis != Vec2::ZERO {
        c.move_axis = at.move_axis;
    }
    for (b, t) in at.hold.clone() {
        if t >= 0.1199 {
            c.tap(b);
            use crate::input::Nav;
            let nav = match b {
                Btn::Up => Some(Nav::Up),
                Btn::Down => Some(Nav::Down),
                Btn::Left => Some(Nav::Left),
                Btn::Right => Some(Nav::Right),
                _ => None,
            };
            if nav.is_some() {
                c.nav = nav;
            }
        } else {
            c.force(b);
        }
    }
    at.hold.retain_mut(|(_, t)| {
        *t -= dt;
        *t > 0.0
    });
}

pub fn shot(commands: &mut Commands, at: &mut AutoTest, name: &str) {
    let path = format!("{}/{}.png", at.shots, name);
    at.log.push(format!("shot {name}"));
    commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
}

fn press(at: &mut AutoTest, b: Btn) {
    at.hold.push((b, 0.12));
}

/// A step of a scenario while playing: at this many seconds after the last step, do this.
enum Do {
    Shot(&'static str),
    Press(Btn),
    Slot(usize),
    Walk(Vec2, f32),
    Cmd(Cmd),
    Panel(OpenPanel, PlayState),
    Clock(u32),
    Teleport(Vec2, f32),
    Log,
    Quit,
}

fn plan(name: &str) -> Vec<(f32, Do)> {
    use Do::*;
    match name {
        "tour" => {
            let mut v = vec![(2.0, Shot("t00_farm"))];
            let places: [(&str, Vec2, f32); 12] = [
                ("t01_house", Vec2::new(-214.0, 72.0), 3.1),
                ("t02_fields", Vec2::new(-240.0, 100.0), 0.6),
                ("t03_village", Vec2::new(40.0, 70.0), 3.1),
                ("t04_square", Vec2::new(30.0, 25.0), 0.8),
                ("t05_windmill", Vec2::new(150.0, 150.0), 3.1),
                ("t06_lake", Vec2::new(300.0, -150.0), 0.0),
                ("t07_forest", Vec2::new(-420.0, -100.0), 1.2),
                ("t08_mountain", Vec2::new(60.0, -330.0), 0.0),
                ("t09_coast", Vec2::new(-60.0, 760.0), 3.1),
                ("t10_blossom", Vec2::new(420.0, 380.0), 2.0),
                ("t11_frost", Vec2::new(-150.0, -700.0), 0.0),
                ("t12_moor", Vec2::new(-650.0, 300.0), 1.0),
            ];
            for (n, p, yaw) in places {
                v.push((1.0, Teleport(p, yaw)));
                v.push((3.5, Shot(n)));
            }
            v.push((1.0, Quit));
            v
        }
        _ => vec![
            (2.5, Shot("03_morning")),
            (0.5, Slot(0)),
            (0.5, Press(Btn::X)),
            (1.0, Slot(5)),
            (0.5, Press(Btn::X)),
            (1.0, Slot(1)),
            (0.5, Press(Btn::X)),
            (1.0, Shot("04_planted")),
            (0.5, Log),
            (0.5, Press(Btn::Start)),
            (1.0, Shot("05_backpack")),
            (0.5, Press(Btn::RB)),
            (1.0, Shot("06_skills")),
            (0.5, Press(Btn::B)),
            (0.5, Cmd(crate::game::Cmd::Pick(crate::game::items::Item::Blackberry, 6))),
            (0.3, Panel(OpenPanel::Bin, PlayState::Shop)),
            (1.0, Shot("07_bin")),
            (0.3, Press(Btn::Down)),
            (0.3, Press(Btn::A)),
            (1.0, Shot("07b_bin_after")),
            (0.5, Press(Btn::B)),
            (0.5, Slot(2)),
            (0.3, Walk(Vec2::new(0.0, 1.0), 1.6)),
            (2.0, Shot("08_walk")),
            (0.5, Press(Btn::X)),
            (0.8, Press(Btn::X)),
            (1.0, Shot("09_chop")),
            (0.5, Clock(19 * 60)),
            (2.0, Shot("10_dusk")),
            (0.5, Clock(22 * 60 + 30)),
            (2.0, Shot("11_night")),
            (0.5, Panel(OpenPanel::Sleep, PlayState::Confirm)),
            (1.0, Shot("12_sleep")),
            (0.3, Press(Btn::A)),
            (1.5, Shot("13_report")),
            (3.0, Shot("14_day2")),
            (0.5, Log),
            (0.5, Quit),
        ],
    }
}

#[allow(clippy::too_many_arguments)]
fn drive(
    mut commands: Commands,
    at: Option<ResMut<AutoTest>>,
    time: Res<Time<Real>>,
    state: Res<State<AppState>>,
    mut game: Option<ResMut<Game>>,
    mut cmds: MessageWriter<PlayerCommand>,
    mut open: ResMut<OpenPanel>,
    mut next_play: ResMut<NextState<PlayState>>,
    mut exit: MessageWriter<AppExit>,
    mut player: Query<&mut Transform, (With<Player>, Without<GameCamera>)>,
    mut cam: Query<&mut GameCamera>,
    terrain: Option<Res<Terrain>>,
) {
    let Some(mut at) = at else { return };
    let s = *state.get();
    if at.last_state != Some(s) {
        at.last_state = Some(s);
        at.t = 0.0;
        at.step = 0;
        at.log.push(format!("state {s:?}"));
    }
    at.t += time.delta_secs();
    match s {
        AppState::Title => {
            if at.step == 0 && at.t > 2.0 {
                shot(&mut commands, &mut at, "01_title");
                at.step = 1;
            } else if at.step == 1 && at.t > 3.0 {
                press(&mut at, Btn::A);
                at.step = 2;
            }
        }
        AppState::CharCreate => {
            if at.step == 0 && at.t > 1.5 {
                shot(&mut commands, &mut at, "02_create");
                at.step = 1;
            } else if at.step == 1 && at.t > 2.5 {
                press(&mut at, Btn::A);
                at.step = 2;
            }
        }
        AppState::Playing => {
            let p = plan(&at.scenario);
            let Some((wait, what)) = p.get(at.step) else { return };
            if at.t < *wait {
                return;
            }
            at.t = 0.0;
            at.step += 1;
            match what {
                Do::Shot(n) => shot(&mut commands, &mut at, n),
                Do::Press(b) => press(&mut at, *b),
                Do::Slot(i) => at.slot = Some(*i),
                Do::Walk(dir, secs) => {
                    at.move_axis = *dir;
                    let s = *secs;
                    at.hold.push((Btn::L3, s));
                }
                Do::Cmd(cmd) => {
                    cmds.write(PlayerCommand(*cmd));
                }
                Do::Panel(panel, play) => {
                    *open = *panel;
                    next_play.set(*play);
                }
                Do::Clock(m) => {
                    if let Some(g) = game.as_mut() {
                        g.clock = *m;
                    }
                }
                Do::Teleport(pos, yaw) => {
                    if let (Ok(mut tf), Some(t)) = (player.single_mut(), terrain.as_ref()) {
                        tf.translation = Vec3::new(pos.x, ground_height(t, pos.x, pos.y), pos.y);
                    }
                    if let Ok(mut cm) = cam.single_mut() {
                        cm.yaw = *yaw;
                        cm.dist = 18.0;
                        cm.pitch = 0.55;
                    }
                }
                Do::Log => {
                    if let Some(g) = game.as_ref() {
                        let crops: Vec<String> = g.farm.soil.iter().filter_map(|(t, s)| s.crop.map(|c| format!("{t:?}:{:?} age {} watered {}", c.id, c.age, s.watered))).collect();
                        let line = format!("day {} clock {} money {} energy {:.0} hand {:?} crops {:?} bin {:?}", g.day, g.clock_text(), g.money, g.energy, g.in_hand().map(|s| s.item), crops, g.bin);
                        info!("AUTOTEST {line}");
                        at.log.push(line);
                    }
                }
                Do::Quit => {
                    let path = format!("{}/log.txt", at.shots);
                    if let Ok(mut f) = std::fs::File::create(path) {
                        for l in &at.log {
                            let _ = writeln!(f, "{l}");
                        }
                    }
                    exit.write(AppExit::Success);
                }
            }
        }
        _ => {}
    }
    // (walking stops when its time is up)
    if !at.hold.iter().any(|(b, _)| *b == Btn::L3) {
        at.move_axis = Vec2::ZERO;
    }
}

pub struct DevPlugin;

impl Plugin for DevPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup).add_systems(PreUpdate, inject.after(crate::input::gather_input).after(crate::touch::touch_input)).add_systems(Update, drive);
    }
}
