//! What makes a deed feel good: little pieces flying where the tool lands (earth, water, leaves, sparks), and
//! words rising beside the player for what was won ("+3 Rübe", "+120 T", a new level).
//! Only for the eye: nothing here changes the game.

use crate::assets::GameAssets;
use crate::game::farm::world_of;
use crate::game::Ev;
use crate::player::Player;
use crate::session::{GameEvent, SessionSet};
use crate::states::AppState;
use crate::ui::icons::{Icons, Sign};
use crate::ui::theme::{text, FontKind};
use crate::world::terrain::Terrain;
use bevy::prelude::*;

/// A little piece in the air.
#[derive(Component)]
struct Bit {
    vel: Vec3,
    life: f32,
    all: f32,
    size: f32,
    /// falls (earth, drops) or floats up (sparks)
    weight: f32,
}

/// Words rising over a place in the world.
#[derive(Component)]
struct Rise {
    at: Vec3,
    age: f32,
    /// waits this long before it shows (several at once come one after the other)
    wait: f32,
}

#[derive(Resource)]
struct FeelAssets {
    cube: Handle<Mesh>,
    ball: Handle<Mesh>,
    earth: Handle<StandardMaterial>,
    water: Handle<StandardMaterial>,
    leaf: Handle<StandardMaterial>,
    spark: Handle<StandardMaterial>,
    stone: Handle<StandardMaterial>,
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let mut m = |c: Color, glow: bool| mats.add(StandardMaterial { base_color: c, perceptual_roughness: 1.0, unlit: glow, ..default() });
    commands.insert_resource(FeelAssets {
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        ball: meshes.add(Sphere::new(0.5).mesh().ico(1).unwrap()),
        earth: m(Color::srgb(0.42, 0.28, 0.16), false),
        water: m(Color::srgb(0.55, 0.78, 1.0), true),
        leaf: m(Color::srgb(0.45, 0.72, 0.25), false),
        spark: m(Color::srgb(1.0, 0.86, 0.4), true),
        stone: m(Color::srgb(0.6, 0.6, 0.62), false),
    });
}

#[derive(Clone, Copy)]
enum Kind {
    Earth,
    Water,
    Leaf,
    Spark,
    Stone,
}

/// A handful of pieces thrown up at a place (the scatter comes from a counter, not from the game's dice).
fn burst(commands: &mut Commands, fa: &FeelAssets, at: Vec3, kind: Kind, n: u32, seed: &mut u32) {
    let (mesh, mat, size, up, out, weight, life) = match kind {
        Kind::Earth => (&fa.cube, &fa.earth, 0.11, 3.2, 1.6, 9.0, 0.55),
        Kind::Stone => (&fa.cube, &fa.stone, 0.1, 3.4, 2.0, 9.0, 0.55),
        Kind::Water => (&fa.ball, &fa.water, 0.08, 1.6, 1.3, 7.0, 0.5),
        Kind::Leaf => (&fa.cube, &fa.leaf, 0.1, 2.8, 1.4, 5.0, 0.7),
        Kind::Spark => (&fa.ball, &fa.spark, 0.09, 1.5, 0.9, -1.2, 0.9),
    };
    for _ in 0..n {
        let mut r = || {
            *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (*seed >> 8) as f32 / (1u32 << 24) as f32
        };
        let a = r() * std::f32::consts::TAU;
        let o = out * (0.4 + 0.6 * r());
        let vel = Vec3::new(a.cos() * o, up * (0.6 + 0.4 * r()), a.sin() * o);
        let s = size * (0.7 + 0.6 * r());
        let l = life * (0.8 + 0.4 * r());
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_translation(at + Vec3::new(a.cos() * 0.15, 0.1, a.sin() * 0.15)).with_scale(Vec3::splat(s)).with_rotation(Quat::from_rotation_y(a)),
            bevy::light::NotShadowCaster,
            Bit { vel, life: l, all: l, size: s, weight },
            DespawnOnExit(AppState::Playing),
        ));
    }
}

fn fly(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Transform, &mut Bit)>) {
    let dt = time.delta_secs();
    for (e, mut t, mut b) in &mut q {
        b.life -= dt;
        if b.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        b.vel.y -= b.weight * dt;
        t.translation += b.vel * dt;
        t.rotate_y(6.0 * dt);
        t.scale = Vec3::splat(b.size * (b.life / b.all).min(1.0).powf(0.6));
    }
}

/// What to write for a thing that happened (None: nothing rises for it).
fn words(e: &Ev) -> Option<(String, Color, Option<Sign>, Option<crate::game::items::Item>, f32)> {
    let gold = Color::srgb(1.0, 0.86, 0.42);
    match e {
        Ev::Got(st) => Some((format!("+{} {}", st.count, st.item.name()), Color::srgb(1.0, 0.98, 0.9), None, Some(st.item), 19.0)),
        Ev::Money(m) if *m > 0 => Some((format!("+{}", crate::ui::money(*m as u64)), gold, Some(Sign::Coin), None, 21.0)),
        Ev::Money(m) if *m < 0 => Some((format!("−{}", crate::ui::money((-*m) as u64)), Color::srgb(1.0, 0.62, 0.55), Some(Sign::Coin), None, 19.0)),
        Ev::LevelUp(s, l) => Some((format!("{} Stufe {}!", s.name(), l), gold, Some(Sign::Star), None, 26.0)),
        Ev::Ate(_, n) if *n > 0 => Some((format!("+{n} Energie"), Color::srgb(1.0, 0.92, 0.5), Some(Sign::Bolt), None, 19.0)),
        Ev::Petted(_) => Some(("Das mag es!".into(), Color::srgb(1.0, 0.75, 0.8), None, None, 18.0)),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
fn react(
    mut commands: Commands,
    mut evs: MessageReader<GameEvent>,
    fa: Res<FeelAssets>,
    ga: Res<GameAssets>,
    (mut icons, mut images): (ResMut<Icons>, ResMut<Assets<Image>>),
    terrain: Res<Terrain>,
    player: Query<&Transform, With<Player>>,
    rising: Query<(), With<Rise>>,
    mut seed: Local<u32>,
) {
    let Ok(pt) = player.single() else { return };
    let p = pt.translation;
    let ground = |t| {
        let w = world_of(t);
        Vec3::new(w.x, terrain.height(w.x, w.y), w.y)
    };
    let ahead = p + pt.forward() * 0.9;
    // (never a pile of them: what is still in the air counts)
    let mut row = rising.iter().count();
    for GameEvent(e) in evs.read() {
        match e {
            Ev::Tilled(t) => burst(&mut commands, &fa, ground(*t), Kind::Earth, 9, &mut seed),
            Ev::Watered(t) => burst(&mut commands, &fa, ground(*t) + Vec3::Y * 0.25, Kind::Water, 10, &mut seed),
            Ev::Planted(t, _) => burst(&mut commands, &fa, ground(*t), Kind::Earth, 4, &mut seed),
            Ev::Harvested(t, _) => {
                burst(&mut commands, &fa, ground(*t) + Vec3::Y * 0.3, Kind::Leaf, 8, &mut seed);
                burst(&mut commands, &fa, ground(*t) + Vec3::Y * 0.5, Kind::Spark, 4, &mut seed);
            }
            Ev::Hit { tile, broken } => burst(&mut commands, &fa, ground(*tile) + Vec3::Y * 0.4, Kind::Stone, if *broken { 12 } else { 5 }, &mut seed),
            Ev::WildHit { broken, .. } | Ev::RockHit { broken, .. } => burst(&mut commands, &fa, ahead + Vec3::Y * 0.5, Kind::Stone, if *broken { 12 } else { 5 }, &mut seed),
            Ev::FoeHit(_) | Ev::FoeDown(_) => burst(&mut commands, &fa, ahead + Vec3::Y * 0.7, Kind::Spark, 7, &mut seed),
            Ev::LevelUp(..) | Ev::GuideDone(_) | Ev::QuestDone(..) | Ev::Crafted(_) | Ev::Upgraded(..) => {
                burst(&mut commands, &fa, p + Vec3::Y * 0.9, Kind::Spark, 22, &mut seed);
            }
            Ev::Petted(_) | Ev::Gifted(..) => burst(&mut commands, &fa, ahead + Vec3::Y * 1.0, Kind::Spark, 6, &mut seed),
            _ => {}
        }
        let Some((s, col, sign, item, size)) = words(e) else { continue };
        if row >= 6 {
            continue;
        }
        commands
            .spawn((
                Node { position_type: PositionType::Absolute, left: px(-400), top: px(-400), flex_direction: FlexDirection::Row, column_gap: px(5), align_items: AlignItems::Center, padding: UiRect::axes(px(9), px(3)), border_radius: BorderRadius::all(px(12)), ..default() },
                BackgroundColor(Color::srgba(0.16, 0.1, 0.06, 0.62)),
                GlobalZIndex(4),
                Visibility::Hidden,
                Rise { at: p + Vec3::Y * 2.1, age: 0.0, wait: row as f32 * 0.22 },
                Pickable::IGNORE,
                DespawnOnExit(AppState::Playing),
            ))
            .with_children(|c| {
                let img = match (sign, item) {
                    (Some(sg), _) => Some(icons.sign(&mut images, sg)),
                    (_, Some(it)) => Some(icons.get(&mut images, it)),
                    _ => None,
                };
                if let Some(img) = img {
                    c.spawn((ImageNode::new(img), Node { width: px(size + 5.0), height: px(size + 5.0), ..default() }));
                }
                c.spawn(text(&ga, s, FontKind::Bold, size, col));
            });
        row += 1;
    }
}

const RISE_SECS: f32 = 1.5;

#[allow(clippy::type_complexity)]
fn rise(
    mut commands: Commands,
    time: Res<Time<Real>>,
    (ui_scale, window): (Res<UiScale>, Query<&Window, With<bevy::window::PrimaryWindow>>),
    cam: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut q: Query<(Entity, &mut Rise, &mut Node, &mut Visibility, &mut BackgroundColor, &ComputedNode, &Children)>,
    mut texts: Query<&mut TextColor>,
    mut imgs: Query<&mut ImageNode>,
) {
    let Some((cam, ct)) = cam.iter().find(|(c, _)| c.is_active) else { return };
    // (from the camera's picture to UI units: the picture may be drawn smaller, and the UI is scaled)
    let Ok(win) = window.single() else { return };
    let view = cam.logical_viewport_size().unwrap_or(win.size()).max(Vec2::ONE);
    let to_ui = win.size() / view / ui_scale.0.max(0.01);
    for (e, mut r, mut node, mut vis, mut bg, cn, kids) in &mut q {
        if r.wait > 0.0 {
            r.wait -= time.delta_secs();
            continue;
        }
        r.age += time.delta_secs();
        if r.age >= RISE_SECS {
            commands.entity(e).despawn();
            continue;
        }
        let k = r.age / RISE_SECS;
        let Ok(sp) = cam.world_to_viewport(ct, r.at + Vec3::Y * (0.9 * (1.0 - (1.0 - k).powi(2)))) else {
            *vis = Visibility::Hidden;
            continue;
        };
        let sp = sp * to_ui;
        let half = cn.size() * cn.inverse_scale_factor() * 0.5;
        node.left = px(sp.x - half.x);
        node.top = px(sp.y - half.y);
        *vis = Visibility::Inherited;
        let a = ((1.0 - k) * 3.0).min(1.0) * (k * 10.0).min(1.0);
        bg.0.set_alpha(0.62 * a);
        for c in kids.iter() {
            if let Ok(mut t) = texts.get_mut(c) {
                t.0.set_alpha(a);
            }
            if let Ok(mut i) = imgs.get_mut(c) {
                i.color.set_alpha(a);
            }
        }
    }
}

pub struct FeelPlugin;

impl Plugin for FeelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup).add_systems(Update, (react.after(SessionSet), fly, rise).run_if(in_state(AppState::Playing)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::items::{Item, Stack};

    #[test]
    fn what_was_won_is_named() {
        let (s, ..) = words(&Ev::Got(Stack::new(Item::Wood, 3))).unwrap();
        assert_eq!(s, format!("+3 {}", Item::Wood.name()));
        assert!(words(&Ev::Money(120)).unwrap().0.starts_with('+'));
        assert!(words(&Ev::Money(-50)).unwrap().0.starts_with('−'));
        assert!(words(&Ev::Money(0)).is_none());
        assert!(words(&Ev::Slept).is_none());
    }
}
