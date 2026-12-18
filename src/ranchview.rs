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

/// A farm house's model and its scale when small.
#[derive(Component)]
struct HouseModel(House, f32);

#[derive(Resource, Default)]
pub struct RanchShown {
    houses: Vec<House>,
    greenhouse: bool,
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
            HouseModel(h, scale),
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
    // the greenhouse: a wooden frame with glass all round and a glass roof, the door in the south
    if game.farm.greenhouse && !shown.greenhouse {
        if let Some(c) = colliders.as_mut() {
            shown.greenhouse = true;
            spawn_greenhouse(&mut commands, &terrain, c, &mut meshes, &mut mats);
        }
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

fn spawn_greenhouse(commands: &mut Commands, terrain: &Terrain, colliders: &mut Colliders, meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>) {
    use crate::world::layout::{GREENHOUSE_HALF as H, GREENHOUSE_POS as C};
    use crate::world::meshgen::*;
    let y = terrain.height(C.x, C.y) - 0.05;
    let wall_h = 2.8;
    let ridge = 4.4;
    let mut frame = MeshBuf::default();
    let mut glass = MeshBuf::default();
    let wood = lin(0xf2ece0);
    let base = lin(0x8a6a4a);
    // a low brick base and posts every ~2 m
    for (a, b) in [(Vec2::new(-H.x, -H.y), Vec2::new(H.x, -H.y)), (Vec2::new(-H.x, H.y), Vec2::new(H.x, H.y)), (Vec2::new(-H.x, -H.y), Vec2::new(-H.x, H.y)), (Vec2::new(H.x, -H.y), Vec2::new(H.x, H.y))] {
        let len = a.distance(b);
        let mid = (a + b) * 0.5;
        let along_x = (a.y - b.y).abs() < 0.01;
        let (sx, sz) = if along_x { (len, 0.3) } else { (0.3, len) };
        let south = along_x && a.y > 0.0;
        if south {
            // (two pieces either side of the door)
            for side in [-1.0f32, 1.0] {
                let w = H.x - 1.1;
                let cx = side * (1.1 + w * 0.5);
                frame.add_solid(&cuboid(w, 0.6, 0.3), Transform::from_xyz(cx, 0.3, mid.y), base);
                glass.add_solid(&cuboid(w, wall_h - 0.6, 0.05), Transform::from_xyz(cx, 0.6 + (wall_h - 0.6) * 0.5, mid.y), LinearRgba::WHITE);
            }
            frame.add_solid(&cuboid(2.4, 0.2, 0.25), Transform::from_xyz(0.0, 2.4, mid.y), wood);
        } else {
            frame.add_solid(&cuboid(sx, 0.6, sz), Transform::from_xyz(mid.x, 0.3, mid.y), base);
            glass.add_solid(&cuboid(if along_x { len } else { 0.05 }, wall_h - 0.6, if along_x { 0.05 } else { len }), Transform::from_xyz(mid.x, 0.6 + (wall_h - 0.6) * 0.5, mid.y), LinearRgba::WHITE);
        }
        let n = (len / 2.0).ceil() as i32;
        for i in 0..=n {
            let p = a + (b - a) * (i as f32 / n as f32);
            if south && p.x.abs() < 1.0 {
                continue;
            }
            frame.add_solid(&cuboid(0.14, wall_h, 0.14), Transform::from_xyz(p.x, wall_h * 0.5, p.y), wood);
            // (and what keeps the player out of the glass)
            if !(south && p.x.abs() < 1.6) {
                colliders.add(C + p, 0.45);
            }
        }
        // the colliders between the posts
        let m = (len / 0.9).ceil() as i32;
        for i in 0..=m {
            let p = a + (b - a) * (i as f32 / m as f32);
            if !(south && p.x.abs() < 1.6) {
                colliders.add(C + p, 0.4);
            }
        }
        frame.add_solid(&cuboid(sx.max(0.14), 0.14, sz.max(0.14)), Transform::from_xyz(mid.x, wall_h, mid.y), wood);
    }
    // the roof: two sloping glass sides and a ridge beam, gables of glass
    let slope = Vec2::new(H.y, ridge - wall_h);
    let ang = slope.y.atan2(slope.x);
    let len = slope.length();
    for side in [-1.0f32, 1.0] {
        let tf = Transform::from_xyz(0.0, wall_h + (ridge - wall_h) * 0.5, side * H.y * 0.5).with_rotation(Quat::from_rotation_x(side * ang));
        glass.add_solid(&cuboid(H.x * 2.0, 0.05, len), tf, LinearRgba::WHITE);
        for i in 0..=((H.x * 2.0 / 2.0).ceil() as i32) {
            let x = -H.x + i as f32 * 2.0 * H.x / (H.x * 2.0 / 2.0).ceil();
            frame.add_solid(&cuboid(0.1, 0.1, len), tf.with_translation(Vec3::new(x, tf.translation.y, tf.translation.z)), wood);
        }
    }
    frame.add_solid(&cuboid(H.x * 2.0 + 0.2, 0.18, 0.18), Transform::from_xyz(0.0, ridge, 0.0), wood);
    commands.spawn((Mesh3d(meshes.add(frame.build())), MeshMaterial3d(mats.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 0.8, ..default() })), Transform::from_xyz(C.x, y, C.y), RanchThing, DespawnOnExit(AppState::Playing)));
    commands.spawn((
        Mesh3d(meshes.add(glass.build())),
        MeshMaterial3d(mats.add(StandardMaterial { base_color: Color::srgba(0.78, 0.92, 0.96, 0.28), alpha_mode: AlphaMode::Blend, perceptual_roughness: 0.15, double_sided: true, cull_mode: None, ..default() })),
        Transform::from_xyz(C.x, y, C.y),
        bevy::light::NotShadowCaster,
        crate::paint::KeepStandard,
        RanchThing,
        DespawnOnExit(AppState::Playing),
    ));
}

/// The houses made bigger stand bigger.
fn scale_houses(game: Res<Game>, mut q: Query<(&HouseModel, &mut Transform)>) {
    if !game.is_changed() {
        return;
    }
    for (h, mut tf) in &mut q {
        let s = h.1 * if game.ranch.big.contains(&h.0) { 1.22 } else { 1.0 };
        tf.scale = Vec3::splat(s);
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

/// The lost-and-found box by the door, there while something waits in it.
#[derive(Component)]
struct FoundBox;

fn found_box(mut commands: Commands, game: Res<Game>, terrain: Res<Terrain>, server: Res<AssetServer>, q: Query<Entity, With<FoundBox>>) {
    if !game.is_changed() {
        return;
    }
    let want = game.found_waiting();
    match (want, q.iter().next()) {
        (true, None) => {
            let p = crate::world::layout::FOUND_BOX;
            commands.spawn((
                WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset("models/town/crate_A_big.gltf"))),
                Transform::from_xyz(p.x, terrain.height(p.x, p.y), p.y).with_scale(Vec3::splat(1.1)),
                FoundBox,
                RanchThing,
                DespawnOnExit(AppState::Playing),
            ));
        }
        (false, Some(e)) => commands.entity(e).despawn(),
        _ => {}
    }
}

/// A sign above a machine whose work is done.
#[derive(Component)]
struct ReadyMark(crate::game::farm::Tile);

fn machine_marks(mut commands: Commands, game: Res<Game>, time: Res<Time>, terrain: Res<Terrain>, mut q: Query<(Entity, &ReadyMark, &mut Transform)>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>, mut handles: Local<Option<(Handle<Mesh>, Handle<StandardMaterial>)>>) {
    let ready: Vec<crate::game::farm::Tile> = game.farm.work.keys().copied().filter(|t| game.machine_ready(*t)).collect();
    let t = time.elapsed_secs();
    for (e, m, mut tf) in &mut q {
        if !ready.contains(&m.0) {
            commands.entity(e).despawn();
        } else {
            tf.translation.y = tf.translation.y.floor() + 0.6 + (t * 3.0).sin() * 0.08;
        }
    }
    let shown: Vec<crate::game::farm::Tile> = q.iter().map(|(_, m, _)| m.0).collect();
    let (mesh, mat) = handles.get_or_insert_with(|| (meshes.add(Sphere::new(0.18).mesh().ico(2).expect("sphere")), mats.add(StandardMaterial { base_color: Color::srgb(1.0, 0.85, 0.3), unlit: true, ..default() }))).clone();
    for tile in ready.into_iter().filter(|t| !shown.contains(t)) {
        let p = crate::game::farm::world_of(tile);
        let y = terrain.height(p.x, p.y) + 2.0;
        commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), Transform::from_xyz(p.x, y.floor() + 0.6, p.y), ReadyMark(tile), crate::paint::KeepStandard, RanchThing, DespawnOnExit(AppState::Playing)));
    }
}

fn reset(mut shown: ResMut<RanchShown>) {
    *shown = RanchShown::default();
}

pub struct RanchViewPlugin;

impl Plugin for RanchViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RanchShown>()
            .add_systems(OnEnter(AppState::Playing), reset)
            .add_systems(Update, (sync_ranch, marks, scale_houses, machine_marks, found_box).run_if(in_state(AppState::Playing)).after(crate::session::SessionSet))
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
