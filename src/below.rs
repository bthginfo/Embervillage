//! Under the earth: the mine's floor the player is on, drawn (walls, rocks, the ladders), its creatures (they come
//! at the player and bite; the sword answers), and where one can stand. The floor itself comes from
//! [`crate::game::cave::Floor`]; this only shows it and keeps it in step with the game.

use crate::assets::{Anim, Model};
use crate::farmview::FarmMats;
use crate::game::cave::{Floor, Foe, Rock, CELL, SIZE};
use crate::game::items::Item;
use crate::game::{Cmd, Ev, Game};
use crate::models::{spawn_visual, AnimCtl, FigureAssets, Look};
use crate::paint::flora::boulder;
use crate::player::{Mover, Player};
use crate::session::{GameEvent, PlayerCommand};
use crate::states::{sim_running, AppState};
use crate::util::*;
use crate::world::layout::*;
use crate::world::meshgen::*;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use std::sync::RwLock;

/// Where the floor lies in the world (its north-west corner).
pub const ORIGIN: Vec2 = Vec2::new(UNDER_X, 0.0);

/// The open cells of the floor shown now, for [`walkable`] (which has no access to the ECS).
static OPEN: RwLock<Option<(Vec<bool>, Vec<(usize, usize)>)>> = RwLock::new(None);

pub fn cell_center(c: (usize, usize)) -> Vec2 {
    ORIGIN + Vec2::new(c.0 as f32 + 0.5, c.1 as f32 + 0.5) * CELL
}

fn cell_at(p: Vec2) -> Option<(usize, usize)> {
    let l = (p - ORIGIN) / CELL;
    (l.x >= 0.0 && l.y >= 0.0 && l.x < SIZE as f32 && l.y < SIZE as f32).then(|| (l.x as usize, l.y as usize))
}

/// Can one stand here below the earth?
pub fn walkable(p: Vec2) -> bool {
    let Ok(g) = OPEN.read() else { return false };
    let Some((wall, rocks)) = g.as_ref() else { return false };
    let Some(c) = cell_at(p) else { return false };
    if wall[c.1 * SIZE + c.0] {
        return false;
    }
    // (an unbroken rock is in the way, a little smaller than its cell)
    !rocks.iter().any(|r| cell_center(*r).distance(p) < 0.75)
}

pub fn name_at(_p: Vec2) -> &'static str {
    "Die Mine"
}

/// The floor shown now.
#[derive(Resource, Default)]
pub struct Shown {
    pub level: u32,
    pub seed: u64,
    pub floor: Option<Floor>,
    pub rocks: Vec<(u32, Entity)>,
}

#[derive(Component)]
struct CaveThing;

#[derive(Component)]
pub struct FoeBody {
    pub foe: Foe,
    /// its index on the floor (the game keeps its life)
    pub i: u32,
    pub down: bool,
    pub bite: f32,
    pub home: Vec2,
    /// pushed back after a blow
    pub knock: Vec2,
}

fn set_open(floor: Option<&Floor>, broken: &[u32]) {
    if let Ok(mut g) = OPEN.write() {
        *g = floor.map(|f| (f.wall.clone(), f.rocks.iter().enumerate().filter(|(i, _)| !broken.contains(&(*i as u32))).map(|(_, r)| r.0).collect()));
    }
}

/// Build the floor when the player goes down (or further down), take it away when they come up.
#[allow(clippy::too_many_arguments)]
fn sync_floor(
    mut commands: Commands,
    game: Res<Game>,
    mut shown: ResMut<Shown>,
    mats: Res<FarmMats>,
    server: Res<AssetServer>,
    fa: Res<FigureAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    old: Query<Entity, With<CaveThing>>,
) {
    if !game.is_changed() {
        return;
    }
    let level = game.mine.floor;
    let seed = game.floor_seed();
    if level == shown.level && (level == 0 || seed == shown.seed) {
        // (only rocks broken since)
        let sh = &mut *shown;
        if let Some(f) = &sh.floor {
            let gone: Vec<(u32, Entity)> = sh.rocks.iter().filter(|(i, _)| game.mine.broken.contains(i)).copied().collect();
            if !gone.is_empty() {
                for (_, e) in &gone {
                    commands.entity(*e).despawn();
                }
                sh.rocks.retain(|(i, _)| !game.mine.broken.contains(i));
                set_open(Some(f), &game.mine.broken);
            }
        }
        return;
    }
    for e in &old {
        commands.entity(e).despawn();
    }
    shown.level = level;
    shown.seed = seed;
    shown.rocks.clear();
    if level == 0 {
        shown.floor = None;
        set_open(None, &[]);
        return;
    }
    // (from the game: it knows what is on the floor, the guardian at the bottom too)
    let Some(f) = game.floor() else { return };
    set_open(Some(&f), &game.mine.broken);
    // the floor and the walls (walls only where they face the open)
    let mut ground = MeshBuf::default();
    let mut walls = MeshBuf::default();
    let mut r = Rng::new(seed ^ 0xCA7E);
    let dirt = if level < 10 { lin(0x5a4636) } else if level < 25 { lin(0x4a4652) } else { lin(0x5a3a30) };
    let side = SIZE as f32 * CELL;
    ground.add_solid(&cuboid(side, 0.2, side), Transform::from_xyz(ORIGIN.x + side * 0.5, -0.1, ORIGIN.y + side * 0.5), dirt);
    for y in 0..SIZE as i32 {
        for x in 0..SIZE as i32 {
            if !f.is_wall(x, y) {
                if r.chance(0.08) {
                    let c = cell_center((x as usize, y as usize));
                    ground.add_solid(&ico(0.12 + r.f() * 0.1, 0), Transform::from_xyz(c.x + r.range(-0.8, 0.8), 0.02, c.y + r.range(-0.8, 0.8)), dirt * 1.3);
                }
                continue;
            }
            let faces = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| !f.is_wall(x + dx, y + dy));
            if !faces {
                continue;
            }
            let c = cell_center((x as usize, y as usize));
            let tint = Vec3::new(0.36, 0.33, 0.31) * (0.85 + r.f() * 0.3);
            boulder(&mut walls, Vec3::new(c.x, 0.1 + r.f() * 0.4, c.y), 1.3 + r.f() * 0.25, tint, &mut r);
        }
    }
    commands.spawn((Mesh3d(meshes.add(ground.build())), MeshMaterial3d(mats.plain.clone()), Transform::IDENTITY, NotShadowCaster, CaveThing, DespawnOnExit(AppState::Playing)));
    commands.spawn((Mesh3d(meshes.add(walls.build())), MeshMaterial3d(mats.rock.clone()), Transform::IDENTITY, NotShadowCaster, CaveThing, DespawnOnExit(AppState::Playing)));
    // the rocks
    for (i, (c, rock)) in f.rocks.iter().enumerate() {
        if game.mine.broken.contains(&(i as u32)) {
            continue;
        }
        let mut mb = MeshBuf::default();
        let mut rr = Rng::new(seed ^ i as u64);
        let p = cell_center(*c);
        boulder(&mut mb, Vec3::new(0.0, 0.1, 0.0), 0.55 + rr.f() * 0.15, Vec3::new(0.42, 0.4, 0.38), &mut rr);
        let fleck = match rock {
            Rock::Stone => None,
            Rock::Copper => Some(lin(0xd2763a)),
            Rock::Iron => Some(lin(0xc8ccd6)),
            Rock::Gold => Some(lin(0xf2c640)),
            Rock::Ember => Some(lin(0xff5a28)),
            Rock::Gem => Some(lin(0xb070f0)),
        };
        if let Some(col) = fleck {
            for k in 0..5 {
                let a = k as f32 * 1.26 + rr.f();
                mb.add_solid(&ico(0.09, 0), Transform::from_xyz(a.cos() * 0.45, 0.3 + rr.f() * 0.25, a.sin() * 0.45), col);
            }
        }
        let e = commands
            .spawn((Mesh3d(meshes.add(mb.build())), MeshMaterial3d(if fleck.is_some() { mats.plain.clone() } else { mats.rock.clone() }), Transform::from_xyz(p.x, 0.0, p.y), NotShadowCaster, CaveThing, DespawnOnExit(AppState::Playing)))
            .id();
        shown.rocks.push((i as u32, e));
    }
    // the ladders: up at the way in, down at the far end
    for (c, down) in [(f.entry, false), (f.ladder, true)] {
        let p = cell_center(c);
        commands.spawn((
            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset("models/town/ladder.gltf"))),
            Transform::from_xyz(p.x, if down { -1.0 } else { 0.0 }, p.y).with_scale(Vec3::splat(if down { 2.4 } else { 3.2 })),
            CaveThing,
            DespawnOnExit(AppState::Playing),
        ));
        // (a hole in the floor under the ladder down, a warm light at the way up)
        if down {
            let mut mb = MeshBuf::default();
            mb.add_solid(&cyl(0.9, 0.05, 12), Transform::from_xyz(0.0, 0.03, 0.0), lin(0x0a0806));
            commands.spawn((Mesh3d(meshes.add(mb.build())), MeshMaterial3d(mats.plain.clone()), Transform::from_xyz(p.x, 0.0, p.y), CaveThing, DespawnOnExit(AppState::Playing)));
        }
        commands.spawn((PointLight { color: Color::srgb(1.0, 0.75, 0.45), intensity: 400_000.0, range: 14.0, ..default() }, Transform::from_xyz(p.x, 2.5, p.y), CaveThing, DespawnOnExit(AppState::Playing)));
    }
    // glowing crystals here and there for light
    for k in 0..6 {
        let c = *r.pick(&f.wall.iter().enumerate().filter(|(_, w)| !**w).map(|(i, _)| (i % SIZE, i / SIZE)).collect::<Vec<_>>());
        let p = cell_center(c);
        let col = [Color::srgb(0.5, 0.7, 1.0), Color::srgb(0.7, 0.5, 1.0), Color::srgb(0.4, 1.0, 0.8)][k % 3];
        commands.spawn((PointLight { color: col, intensity: 160_000.0, range: 10.0, ..default() }, Transform::from_xyz(p.x, 1.2, p.y), CaveThing, DespawnOnExit(AppState::Playing)));
        let mut mb = MeshBuf::default();
        for j in 0..3 {
            let a = j as f32 * 2.1;
            mb.add_solid(&cone(0.12, 0.7, 5), Transform::from_xyz(a.cos() * 0.2, 0.3, a.sin() * 0.2).with_rotation(Quat::from_rotation_z(0.2 * (j as f32 - 1.0))), LinearRgba::from(col) * 1.6);
        }
        commands.spawn((Mesh3d(meshes.add(mb.build())), MeshMaterial3d(mats.plain.clone()), Transform::from_xyz(p.x, 0.0, p.y), CaveThing, DespawnOnExit(AppState::Playing)));
    }
    // the creatures
    for (i, (c, foe)) in f.foes.iter().enumerate() {
        if game.mine.slain.contains(&(i as u32)) {
            continue;
        }
        let p = cell_center(*c);
        let model = match foe {
            Foe::Slug => Model::Slug,
            Foe::Bat => Model::Bat,
            Foe::Beetle => Model::Beetle,
            Foe::Spider => Model::Spider,
            Foe::Skeleton => Model::SkeletonMinion,
            Foe::Guardian => Model::SkeletonWarrior,
        };
        let root = commands
            .spawn((Transform::from_xyz(p.x, 0.0, p.y), Visibility::default(), FoeBody { foe: *foe, i: i as u32, down: false, bite: 0.0, home: p, knock: Vec2::ZERO }, AnimCtl::default(), CaveThing, DespawnOnExit(AppState::Playing)))
            .id();
        let (scale, look) = match foe {
            Foe::Skeleton => (0.9, Look::default()),
            // (the guardian: big, and glowing like the embers it keeps)
            Foe::Guardian => (1.8, Look { tint: Some(Color::srgb(1.0, 0.55, 0.3)), ..default() }),
            _ => (1.0, Look::default()),
        };
        spawn_visual(&mut commands, &server, &fa, root, model, scale, look);
        if *foe == Foe::Guardian {
            commands.spawn((PointLight { color: Color::srgb(1.0, 0.5, 0.2), intensity: 400_000.0, range: 12.0, ..default() }, Transform::from_xyz(0.0, 2.5, 0.0), ChildOf(root)));
        }
    }
    // the old miners' chest, while it is closed
    if let Some(c) = f.cache {
        let p = cell_center(c);
        let face = (cell_center(f.entry) - p).normalize_or_zero();
        commands.spawn((
            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset("models/dungeon/chest_gold.glb"))),
            Transform::from_xyz(p.x, 0.0, p.y).with_rotation(Quat::from_rotation_y(face.x.atan2(face.y))).with_scale(Vec3::splat(1.3)),
            CacheChest,
            CaveThing,
            DespawnOnExit(AppState::Playing),
        ));
        commands.spawn((PointLight { color: Color::srgb(1.0, 0.8, 0.4), intensity: 120_000.0, range: 6.0, ..default() }, Transform::from_xyz(p.x, 1.5, p.y), CacheChest, CaveThing, DespawnOnExit(AppState::Playing)));
    }
    shown.floor = Some(f);
}

/// The chest at the bottom of the mine.
#[derive(Component)]
struct CacheChest;

/// Put the player where the floor's way in is (or at the mine's door when they came up).
fn move_player_with_floor(mut events: MessageReader<GameEvent>, shown: Res<Shown>, game: Res<Game>, door: Option<Res<MineDoor>>, terrain: Res<crate::world::terrain::Terrain>, mut q: Query<(&mut Transform, &mut Mover), With<Player>>) {
    let mut knocked = false;
    let mut floor = None;
    for GameEvent(e) in events.read() {
        match e {
            Ev::Floor(f) => floor = Some(*f),
            Ev::KnockedOut => knocked = true,
            _ => {}
        }
    }
    let Some(f) = floor else { return };
    let Ok((mut tf, mut mv)) = q.single_mut() else { return };
    let (p, face) = if knocked {
        (WAKE_POS, Vec2::Y)
    } else if f == 0 {
        let d = door.map(|d| d.0).unwrap_or(WAKE_POS);
        (d + Vec2::new(0.0, 2.5), Vec2::Y)
    } else {
        // (the floor is made from the game state of this frame: work it out here, the same way)
        let Some(fl) = game.floor() else { return };
        let _ = &shown;
        (cell_center(fl.entry) + Vec2::new(0.0, 0.0), (cell_center(fl.ladder) - cell_center(fl.entry)).normalize_or(Vec2::Y))
    };
    let h = crate::world::terrain::ground_height(&terrain, p.x, p.y);
    tf.translation = Vec3::new(p.x, h, p.y);
    mv.facing = face;
    mv.vel = Vec2::ZERO;
}

/// The creatures: they wait, notice the player, come and bite.
#[allow(clippy::too_many_arguments)]
fn foes_act(time: Res<Time>, mut cmds: MessageWriter<PlayerCommand>, player: Query<&Transform, (With<Player>, Without<FoeBody>)>, mut q: Query<(&mut Transform, &mut FoeBody, &mut AnimCtl)>, mut grace: Local<f32>) {
    let dt = time.delta_secs().min(0.05);
    // (after a bite the player has a moment's grace: no two bites at once)
    *grace = (*grace - dt).max(0.0);
    let Ok(ptf) = player.single() else { return };
    let pp = flat(ptf.translation);
    for (mut tf, mut fb, mut anim) in &mut q {
        if fb.down {
            continue;
        }
        let d = fb.foe.def();
        let p = flat(tf.translation);
        fb.bite = (fb.bite - dt).max(0.0);
        let to = pp - p;
        let l = to.length();
        let mut np = p;
        // (the guardian keeps to its chest: it comes only for who comes close)
        let (aggro, stop) = if fb.foe == Foe::Guardian { (7.0, 1.8) } else { (10.0, 1.0) };
        if fb.knock.length() > 0.05 {
            np += fb.knock * dt * 8.0;
            fb.knock *= (1.0 - dt * 8.0).max(0.0);
        } else if l < aggro && l > stop {
            np += to / l * d.speed * dt;
        } else if l >= aggro && p.distance(fb.home) > 1.0 {
            np += (fb.home - p).normalize() * d.speed * 0.5 * dt;
        }
        if walkable(np) {
            tf.translation = Vec3::new(np.x, 0.0, np.y);
        }
        let moving = np.distance(p) > 1e-3;
        anim.speed = if moving { d.speed } else { 0.0 };
        if l > 1e-3 && l < aggro {
            tf.rotation = Quat::from_rotation_y(to.x.atan2(to.y));
        }
        let reach = if fb.foe == Foe::Guardian { 2.2 } else { 1.3 };
        if l < reach && fb.bite <= 0.0 && *grace <= 0.0 {
            fb.bite = 1.3;
            *grace = 0.9;
            anim.trigger(Anim::Stab);
            cmds.write(PlayerCommand(Cmd::Bite(fb.i)));
        }
    }
}

/// The sword: X in the mine swings it; what is in front takes the blow.
#[allow(clippy::too_many_arguments)]
fn sword(
    mut controls: ResMut<crate::input::Controls>,
    game: Res<Game>,
    mut cmds: MessageWriter<PlayerCommand>,
    mut player: Query<(&Transform, &mut Mover, &mut AnimCtl), (With<Player>, Without<FoeBody>)>,
    mut q: Query<(&Transform, &mut FoeBody), Without<Player>>,
) {
    if game.mine.floor == 0 || game.in_hand().map(|s| s.item) != Some(Item::Sword) {
        return;
    }
    let Ok((ptf, mut mv, mut anim)) = player.single_mut() else { return };
    if mv.busy > 0.0 || !controls.just_pressed(crate::input::Btn::X) {
        return;
    }
    controls.consume(crate::input::Btn::X);
    anim.trigger(Anim::Slice);
    anim.rate = 1.5;
    mv.busy = 0.35;
    // (what is in front takes the blow: the game counts it, the world only pushes back)
    let pp = flat(ptf.translation);
    let f = mv.facing.normalize_or_zero();
    let mut hit = 0u64;
    for (tf, mut fb) in &mut q {
        if fb.down {
            continue;
        }
        let d = flat(tf.translation) - pp;
        let reach = if fb.foe == Foe::Guardian { 3.0 } else { 2.2 };
        if d.length() < reach && (d.length() < 0.7 || d.normalize().dot(f) > 0.25) && fb.i < 64 {
            hit |= 1 << fb.i;
            fb.knock = d.normalize_or_zero() * if fb.foe == Foe::Guardian { 0.3 } else { 1.2 };
        }
    }
    cmds.write(PlayerCommand(Cmd::Swing(hit)));
}

/// The game says who took a blow and who is down: they flinch or fall.
fn foes_hit(mut commands: Commands, mut events: MessageReader<GameEvent>, mut q: Query<(Entity, &mut FoeBody, &mut AnimCtl)>, chest: Query<Entity, With<CacheChest>>) {
    for GameEvent(e) in events.read() {
        let (i, down) = match e {
            Ev::CacheOpened => {
                for c in &chest {
                    commands.entity(c).despawn();
                }
                continue;
            }
            Ev::FoeHit(i) => (*i, false),
            Ev::FoeDown(i) => (*i, true),
            _ => continue,
        };
        for (ent, mut fb, mut fa) in &mut q {
            if fb.i != i || fb.down {
                continue;
            }
            if down {
                fb.down = true;
                fa.trigger(Anim::Death);
                commands.entity(ent).insert(Dying(0.9));
            } else {
                fa.trigger(Anim::Hit);
            }
        }
    }
}

#[derive(Component)]
struct Dying(f32);

fn dying(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Dying, &mut Transform)>) {
    for (e, mut d, mut tf) in &mut q {
        d.0 -= time.delta_secs();
        if d.0 < 0.3 {
            tf.scale = Vec3::splat((d.0 / 0.3).max(0.01));
        }
        if d.0 <= 0.0 {
            commands.entity(e).despawn();
        }
    }
}

/// A struck rock shakes.
fn shake_rocks(mut commands: Commands, mut events: MessageReader<GameEvent>, shown: Res<Shown>, q: Query<&Transform>) {
    for GameEvent(e) in events.read() {
        if let Ev::RockHit { i, broken: false } = e {
            if let Some((_, ent)) = shown.rocks.iter().find(|(k, _)| k == i) {
                if let Ok(tf) = q.get(*ent) {
                    commands.entity(*ent).insert(crate::farmview::Wobble { t: 0.0, base: tf.rotation });
                }
            }
        }
    }
}

/// What in the mine is within reach of the player: a rock in front, the ladder down, the way up.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CaveNear {
    Rock(u32),
    Down,
    Up,
}

pub fn cave_near(shown: &Shown, game: &Game, pos: Vec2, facing: Vec2) -> Option<CaveNear> {
    let f = shown.floor.as_ref()?;
    if game.mine.floor == 0 {
        return None;
    }
    if pos.distance(cell_center(f.ladder)) < 1.8 {
        return Some(CaveNear::Down);
    }
    if pos.distance(cell_center(f.entry)) < 1.6 {
        return Some(CaveNear::Up);
    }
    let fw = facing.normalize_or_zero();
    f.rocks
        .iter()
        .enumerate()
        .filter(|(i, _)| !game.mine.broken.contains(&(*i as u32)))
        .map(|(i, (c, _))| (i, cell_center(*c)))
        .filter(|(_, p)| {
            let d = *p - pos;
            d.length() < 1.9 && (d.length() < 0.6 || d.normalize().dot(fw) > 0.3)
        })
        .min_by(|a, b| a.1.distance(pos).total_cmp(&b.1.distance(pos)))
        .map(|(i, _)| CaveNear::Rock(i as u32))
}

/// The mine's door on the island, at the foot of the Kupferberge.
#[derive(Resource, Clone, Copy)]
pub struct MineDoor(pub Vec2);

fn place_mine_door(mut commands: Commands, terrain: Res<crate::world::terrain::Terrain>, server: Res<AssetServer>) {
    // (walk from the square toward the mountains until the land is mountain and one can stand)
    let to = Vec2::new(60.0, -560.0);
    let mut door = SQUARE + (to - SQUARE) * 0.5;
    for i in 1..300 {
        let p = SQUARE + (to - SQUARE) * (i as f32 / 300.0);
        if terrain.walkable(p.x, p.y) && terrain.zone(p.x, p.y) == ZoneId::Mountain {
            door = p;
            break;
        }
    }
    let h = terrain.height(door.x, door.y);
    commands.spawn((
        WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset("models/town/building_mine_yellow.gltf"))),
        Transform::from_xyz(door.x, h - 0.2, door.y - 4.0).with_scale(Vec3::splat(5.0)),
        DespawnOnExit(AppState::Playing),
    ));
    commands.insert_resource(MineDoor(door));
}

fn reset(mut shown: ResMut<Shown>) {
    *shown = Shown::default();
    set_open(None, &[]);
}

pub struct BelowPlugin;

impl Plugin for BelowPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Shown>()
            .add_systems(OnEnter(AppState::Playing), (reset, place_mine_door))
            .add_systems(Update, (sync_floor, move_player_with_floor, shake_rocks, foes_hit, dying).run_if(in_state(AppState::Playing)).after(crate::session::SessionSet))
            .add_systems(Update, (foes_act, sword).run_if(sim_running).run_if(in_state(AppState::Playing)).before(crate::player::PlayerSet));
    }
}
