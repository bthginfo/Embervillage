//! Fishing: with the rod in the hand at the water, X casts. The float lies on the water; after a while it is pulled
//! under ("Jetzt!") and A (or X) must come quickly. In time: a good catch; a little late: the fish may get away;
//! too late or walking off: nothing. What bites is the game's choice ([`crate::game::Cmd::Catch`]).

use crate::assets::Anim;
use crate::game::items::Item;
use crate::game::machines::Water;
use crate::game::skills::Skill;
use crate::game::talents::Talent;
use crate::game::{Cmd, Game};
use crate::input::{Btn, Controls};
use crate::models::AnimCtl;
use crate::player::{Mover, Player};
use crate::session::PlayerCommand;
use crate::states::{sim_running, AppState};
use crate::ui::theme::*;
use crate::util::{flat, Rng};
use crate::world::layout::{FARM_POND, LAKE, WATER_Y};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    /// waiting for a bite: seconds left
    Wait(f32),
    /// it bites: seconds since
    Bite(f32),
}

#[derive(Clone, Copy, Debug)]
struct Cast {
    phase: Phase,
    water: Water,
    at: Vec2,
    from: Vec2,
}

/// The cast in the water, if any.
#[derive(Resource, Default)]
pub struct Fishing {
    cast: Option<Cast>,
    casts: u32,
}

impl Fishing {
    pub fn active(&self) -> bool {
        self.cast.is_some()
    }
}

#[derive(Component)]
struct Float;

#[derive(Component)]
struct FishText;

/// Which water this is.
pub fn water_at(p: Vec2) -> Water {
    if p.distance(FARM_POND.0) < FARM_POND.1 + 10.0 {
        Water::Pond
    } else if p.distance(LAKE.0) < LAKE.1 + 25.0 {
        Water::Lake
    } else {
        Water::Sea
    }
}

/// How long the bite may be answered for a good catch, and at all.
fn windows(game: &Game) -> (f32, f32) {
    let lvl = game.skills.level(Skill::Fishing) as f32;
    (0.55 + lvl * 0.04, 1.4 + lvl * 0.05)
}

/// Start a cast (called by the player's act when X is pressed with the rod at the water).
pub fn cast(fishing: &mut Fishing, game: &Game, from: Vec2, facing: Vec2) {
    fishing.casts += 1;
    let mut r = Rng::new(game.seed ^ (game.now() as u64) << 8 ^ fishing.casts as u64);
    let quick = if game.has_talent(Talent::Angler) { 0.6 } else { 1.0 };
    let at = from + facing.normalize_or(Vec2::Y) * 3.2;
    fishing.cast = Some(Cast { phase: Phase::Wait(r.range(1.8, 6.5) * quick), water: water_at(at), at, from });
}

#[allow(clippy::too_many_arguments)]
fn fish(
    time: Res<Time>,
    mut fishing: ResMut<Fishing>,
    mut controls: ResMut<Controls>,
    game: Res<Game>,
    mut cmds: MessageWriter<PlayerCommand>,
    mut toasts: MessageWriter<crate::ui::Toast>,
    mut player: Query<(&Transform, &Mover, &mut AnimCtl), With<Player>>,
    mut sfx: MessageWriter<crate::audio::Sfx>,
) {
    let Some(mut c) = fishing.cast else { return };
    let dt = time.delta_secs().min(0.05);
    let Ok((tf, mv, mut anim)) = player.single_mut() else { return };
    // (walking off ends it; so does putting the rod away)
    if flat(tf.translation).distance(c.from) > 0.6 || game.in_hand().map(|s| s.item) != Some(Item::FishingRod) || mv.vel.length() > 0.8 {
        fishing.cast = None;
        return;
    }
    let pull = controls.take(Btn::A) | controls.take(Btn::X);
    controls.consume(Btn::Y);
    let (good, late) = windows(&game);
    match c.phase {
        Phase::Wait(t) => {
            if pull {
                toasts.write(crate::ui::Toast::info("Eingeholt. Nichts gebissen."));
                fishing.cast = None;
                return;
            }
            let t = t - dt;
            c.phase = if t <= 0.0 {
                sfx.write(crate::audio::Sfx { id: "slime", volume: 0.9 });
                Phase::Bite(0.0)
            } else {
                Phase::Wait(t)
            };
        }
        Phase::Bite(t) => {
            if pull {
                anim.trigger(Anim::Use);
                cmds.write(PlayerCommand(Cmd::Catch { water: c.water, good: t <= good }));
                fishing.cast = None;
                return;
            }
            let t = t + dt;
            if t > late {
                toasts.write(crate::ui::Toast::info("Zu spät – der Fisch ist weg."));
                fishing.cast = None;
                return;
            }
            c.phase = Phase::Bite(t);
        }
    }
    fishing.cast = Some(c);
}

/// The float on the water and the word above the screen.
#[allow(clippy::too_many_arguments)]
fn show(
    mut commands: Commands,
    fishing: Res<Fishing>,
    time: Res<Time>,
    ga: Res<crate::assets::GameAssets>,
    mut floats: Query<(Entity, &mut Transform), With<Float>>,
    texts: Query<(Entity, &Children), With<FishText>>,
    mut words: Query<&mut Text>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let Some(c) = fishing.cast else {
        for (e, _) in &floats {
            commands.entity(e).despawn();
        }
        for (e, _) in &texts {
            commands.entity(e).despawn();
        }
        return;
    };
    let t = time.elapsed_secs();
    let (y, word) = match c.phase {
        Phase::Wait(_) => (WATER_Y + 0.05 + (t * 2.0).sin() * 0.03, "…"),
        Phase::Bite(_) => (WATER_Y - 0.15 + (t * 30.0).sin() * 0.05, "Jetzt! A"),
    };
    if floats.is_empty() {
        let mesh = meshes.add(Sphere::new(0.14).mesh().ico(2).expect("sphere"));
        let red = mats.add(StandardMaterial { base_color: Color::srgb(0.9, 0.2, 0.15), unlit: true, ..default() });
        let white = mats.add(StandardMaterial { base_color: Color::WHITE, unlit: true, ..default() });
        commands
            .spawn((Transform::from_xyz(c.at.x, y, c.at.y), Visibility::default(), Float, crate::paint::KeepStandard, DespawnOnExit(AppState::Playing)))
            .with_children(|f| {
                f.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(red), Transform::from_xyz(0.0, 0.06, 0.0), crate::paint::KeepStandard));
                f.spawn((Mesh3d(mesh), MeshMaterial3d(white), Transform::from_xyz(0.0, -0.06, 0.0).with_scale(Vec3::splat(0.95)), crate::paint::KeepStandard));
            });
    } else {
        for (_, mut tf) in &mut floats {
            tf.translation = Vec3::new(c.at.x, y, c.at.y);
        }
    }
    if texts.is_empty() {
        commands
            .spawn((
                Node { position_type: PositionType::Absolute, top: percent(30), width: percent(100), justify_content: JustifyContent::Center, ..default() },
                FishText,
                Pickable::IGNORE,
                GlobalZIndex(30),
                DespawnOnExit(AppState::Playing),
            ))
            .with_children(|p| {
                p.spawn(text(&ga, word, FontKind::Title, 40.0, HONEY_HI));
            });
    } else {
        for (_, kids) in &texts {
            for k in kids.iter() {
                if let Ok(mut w) = words.get_mut(k) {
                    if w.0 != word {
                        w.0 = word.to_string();
                    }
                }
            }
        }
    }
}

fn reset(mut f: ResMut<Fishing>) {
    f.cast = None;
}

pub struct FishingPlugin;

impl Plugin for FishingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Fishing>()
            .add_systems(OnEnter(AppState::Playing), reset)
            .add_systems(Update, fish.run_if(sim_running).run_if(in_state(AppState::Playing)).before(crate::player::PlayerSet))
            .add_systems(Update, show.run_if(in_state(AppState::Playing)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waters_are_told_apart() {
        assert_eq!(water_at(FARM_POND.0), Water::Pond);
        assert_eq!(water_at(LAKE.0), Water::Lake);
        assert_eq!(water_at(crate::world::layout::PIER + Vec2::new(0.0, 30.0)), Water::Sea);
    }
}
