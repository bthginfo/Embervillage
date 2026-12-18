//! The animals on the farm, seen: the hen house and the barn once built, the animals wandering near their house by
//! day (inside at night, in the rain and in winter), a little sign above those that have something to give, and the
//! feeder before each house where hay goes in.

use crate::assets::Model;
use crate::game::animals::{House, Kind};
use crate::game::Game;
use crate::models::{spawn_visual, AnimCtl, FigureAssets, Look};
use crate::player::Player;
use crate::states::{sim_running, AppState};
use crate::util::{flat, Rng};
use crate::world::layout::{BARN_HALF, BARN_POS, COOP_HALF, COOP_POS};
use crate::world::props::Colliders;
use crate::world::terrain::{ground_height, Terrain};
use bevy::prelude::*;

pub fn house_pos(h: House) -> Vec2 {
    match h {
        House::Coop => COOP_POS,
        House::Barn => BARN_POS,
    }
}

fn house_half(h: House) -> f32 {
    match h {
        House::Coop => COOP_HALF,
        House::Barn => BARN_HALF,
    }
}

/// The door of a house (its south side, toward the farm).
pub fn door_of(h: House) -> Vec2 {
    house_pos(h) + Vec2::new(0.0, house_half(h) + 0.6)
}

/// The feeder beside a house's door.
pub fn feeder_of(h: House) -> Vec2 {
    house_pos(h) + Vec2::new(house_half(h) + 1.2, house_half(h) - 0.6)
}

#[derive(Component)]
pub struct AnimalBody {
    pub id: u32,
    home: House,
    target: Vec2,
    wait: f32,
    grown: bool,
}

#[derive(Component)]
struct GoodMark(u32);

#[derive(Component)]
struct RanchThing;

#[derive(Resource, Default)]
pub struct RanchShown {
    houses: Vec<House>,
    /// the animals shown: id, entity, whether grown
    animals: Vec<(u32, Entity, bool)>,
    /// where each animal is now (for reaching it)
    pub pos: Vec<(u32, Vec2, bool)>,
}

fn model_of(k: Kind) -> Model {
    match k {
        Kind::Hen => Model::Chicken,
        Kind::Cow => Model::Cow,
        Kind::Sheep => Model::Sheep,
    }
}

#[allow(clippy::too_many_arguments)]
fn sync_ranch(
    mut commands: Commands,
    game: Res<Game>,
    mut shown: ResMut<RanchShown>,
    terrain: Res<Terrain>,
    server: Res<AssetServer>,
    fa: Res<FigureAssets>,
    colliders: Option<ResMut<Colliders>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    if !game.is_changed() {
        return;
    }
    let mut colliders = colliders;
    for h in [House::Coop, House::Barn] {
        if !game.ranch.has(h) || shown.houses.contains(&h) {
            continue;
        }
        // (colliders come with the world; wait for them)
        let Some(c) = colliders.as_mut() else { continue };
        shown.houses.push(h);
        let p = house_pos(h);
        let y = terrain.height(p.x, p.y);
        let (path, scale) = match h {
            House::Coop => ("models/farm/coop.glb", 1.7),
            House::Barn => ("models/town/building_barracks_red.gltf", 5.6),
        };
        commands.spawn((
            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
            Transform::from_xyz(p.x, y - 0.05, p.y).with_scale(Vec3::splat(scale)),
            RanchThing,
            DespawnOnExit(AppState::Playing),
        ));
        let r = house_half(h) * 0.9;
        for (dx, dz) in [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)] {
            c.add(p + Vec2::new(dx * r, dz * r), r * 0.75);
        }
        // the feeder: a wooden trough
        let f = feeder_of(h);
        let fy = terrain.height(f.x, f.y);
        commands.spawn((
            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset("models/town/crate_long_A.gltf"))),
            Transform::from_xyz(f.x, fy, f.y).with_scale(Vec3::splat(2.6)),
            RanchThing,
            DespawnOnExit(AppState::Playing),
        ));
    }
    // the animals
    let want: Vec<(u32, bool)> = game.ranch.animals.iter().map(|a| (a.id, a.grown(game.day))).collect();
    let mut keep = Vec::new();
    for (id, e, grown) in std::mem::take(&mut shown.animals) {
        if want.contains(&(id, grown)) {
            keep.push((id, e, grown));
        } else {
            commands.entity(e).despawn();
        }
    }
    shown.animals = keep;
    let mark_mesh = meshes.add(Sphere::new(0.16).mesh().ico(2).unwrap());
    for a in &game.ranch.animals {
        let grown = a.grown(game.day);
        if shown.animals.iter().any(|(id, _, _)| *id == a.id) {
            continue;
        }
        let h = a.kind.def().house;
        let mut r = Rng::new(a.id as u64 * 7919 + game.day as u64);
        let p = door_of(h) + Vec2::new(r.range(-3.0, 3.0), r.range(0.5, 4.0));
        let y = ground_height(&terrain, p.x, p.y);
        let root = commands
            .spawn((
                Transform::from_xyz(p.x, y, p.y),
                Visibility::default(),
                AnimalBody { id: a.id, home: h, target: p, wait: r.range(0.5, 3.0), grown },
                AnimCtl::default(),
                RanchThing,
                DespawnOnExit(AppState::Playing),
            ))
            .id();
        spawn_visual(&mut commands, &server, &fa, root, model_of(a.kind), if grown { 1.0 } else { 0.55 }, Look::default());
        let col = match a.kind {
            Kind::Hen => Color::srgb(0.98, 0.93, 0.82),
            Kind::Cow => Color::srgb(0.92, 0.95, 1.0),
            Kind::Sheep => Color::srgb(1.0, 0.97, 0.9),
        };
        let top = match a.kind {
            Kind::Hen => 0.9,
            Kind::Cow => 2.0,
            Kind::Sheep => 1.4,
        };
        let mark = commands
            .spawn((
                Mesh3d(mark_mesh.clone()),
                MeshMaterial3d(mats.add(StandardMaterial { base_color: col, emissive: LinearRgba::rgb(0.5, 0.45, 0.3), unlit: true, ..default() })),
                Transform::from_xyz(0.0, top * if grown { 1.0 } else { 0.6 }, 0.0),
                Visibility::Hidden,
                GoodMark(a.id),
            ))
            .id();
        commands.entity(root).add_child(mark);
        shown.animals.push((a.id, root, grown));
    }
}

/// Outside? By day, in fair weather, not in winter.
fn outside(game: &Game) -> bool {
    let h = game.hour();
    (6.5..19.5).contains(&h) && !game.weather.wets() && !matches!(game.season(), crate::game::crops::Season::Winter)
}

fn wander(time: Res<Time>, game: Res<Game>, terrain: Res<Terrain>, mut shown: ResMut<RanchShown>, mut q: Query<(&mut Transform, &mut Visibility, &mut AnimalBody, &mut AnimCtl)>, player: Query<&Transform, (With<Player>, Without<AnimalBody>)>) {
    let dt = time.delta_secs().min(0.05);
    let out = outside(&game);
    let pp = player.single().map(|t| flat(t.translation)).unwrap_or(Vec2::splat(1e6));
    shown.pos.clear();
    for (mut tf, mut vis, mut a, mut anim) in &mut q {
        let p = flat(tf.translation);
        let door = door_of(a.home);
        let mut r = Rng::new((a.id as u64) << 20 ^ (time.elapsed_secs() * 10.0) as u64);
        if !out {
            // (home they go, and in)
            a.target = door;
            if p.distance(door) < 0.8 {
                *vis = Visibility::Hidden;
                anim.speed = 0.0;
                continue;
            }
        } else if *vis == Visibility::Hidden {
            *vis = Visibility::Inherited;
        }
        let near_player = p.distance(pp) < 1.6;
        let speed = match game.ranch.animals.iter().find(|x| x.id == a.id).map(|x| x.kind) {
            Some(Kind::Hen) => 1.1,
            Some(Kind::Sheep) => 0.9,
            _ => 0.8,
        } * if a.grown { 1.0 } else { 0.8 };
        let to = a.target - p;
        if to.length() < 0.3 || near_player {
            anim.speed = 0.0;
            a.wait -= dt;
            if a.wait <= 0.0 && out {
                a.wait = r.range(2.0, 7.0);
                let pasture = door + Vec2::new(0.0, 4.0);
                let reach = if a.home == House::Barn { 7.0 } else { 4.5 };
                a.target = pasture + Vec2::new(r.range(-reach, reach), r.range(-reach * 0.4, reach * 0.7));
            }
            if near_player {
                let f = pp - p;
                let want = Quat::from_rotation_y(f.x.atan2(f.y));
                tf.rotation = tf.rotation.slerp(want, (dt * 4.0).min(1.0));
            }
        } else {
            let step = to.normalize() * speed * dt;
            let np = p + step;
            if terrain.walkable(np.x, np.y) {
                tf.translation = Vec3::new(np.x, ground_height(&terrain, np.x, np.y), np.y);
            } else {
                a.target = p;
            }
            anim.speed = speed;
            let want = Quat::from_rotation_y(to.x.atan2(to.y));
            tf.rotation = tf.rotation.slerp(want, (dt * 5.0).min(1.0));
        }
        shown.pos.push((a.id, flat(tf.translation), *vis != Visibility::Hidden));
    }
}

fn marks(game: Res<Game>, mut q: Query<(&GoodMark, &mut Visibility, &mut Transform)>, time: Res<Time>) {
    let t = time.elapsed_secs();
    for (m, mut vis, mut tf) in &mut q {
        let ready = game.ranch.animals.iter().any(|a| a.id == m.0 && a.ready.is_some());
        *vis = if ready { Visibility::Inherited } else { Visibility::Hidden };
        tf.translation.y += (t * 3.0 + m.0 as f32).sin() * 0.002;
    }
}

/// What on the ranch is within reach: an animal in front, or a feeder.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum RanchNear {
    Animal(u32),
    Feeder,
}

pub fn ranch_near(shown: &RanchShown, game: &Game, pos: Vec2, facing: Vec2) -> Option<RanchNear> {
    let fw = facing.normalize_or_zero();
    let a = shown
        .pos
        .iter()
        .filter(|(_, p, seen)| *seen && {
            let d = *p - pos;
            d.length() < 1.9 && (d.length() < 0.7 || d.normalize_or_zero().dot(fw) > 0.2)
        })
        .min_by(|a, b| a.1.distance(pos).total_cmp(&b.1.distance(pos)));
    if let Some((id, _, _)) = a {
        return Some(RanchNear::Animal(*id));
    }
    for h in [House::Coop, House::Barn] {
        if game.ranch.has(h) && pos.distance(feeder_of(h)) < 2.0 {
            return Some(RanchNear::Feeder);
        }
    }
    None
}

fn reset(mut shown: ResMut<RanchShown>) {
    *shown = RanchShown::default();
}

pub struct RanchViewPlugin;

impl Plugin for RanchViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RanchShown>()
            .add_systems(OnEnter(AppState::Playing), reset)
            .add_systems(Update, (sync_ranch, marks).run_if(in_state(AppState::Playing)).after(crate::session::SessionSet))
            .add_systems(Update, wander.run_if(sim_running).run_if(in_state(AppState::Playing)).before(crate::player::PlayerSet));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::farm::reserved;
    use crate::world::layout::tile_at;

    fn tile_of(p: Vec2) -> Option<(i32, i32)> {
        tile_at(p).map(|t| (t.x, t.y))
    }

    #[test]
    fn the_plots_are_kept_clear_and_on_the_farm() {
        for h in [House::Coop, House::Barn] {
            let t = tile_of(house_pos(h)).expect("on the farm");
            assert!(reserved(t), "{h:?} plot not reserved");
            assert!(tile_of(feeder_of(h)).is_some());
            assert!(tile_of(door_of(h) + Vec2::new(0.0, 4.0)).is_some());
        }
    }
}
