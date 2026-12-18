//! The player's house from inside: the room (as big as the house's stage), floor and walls in the chosen style, the
//! furniture where the player set it, the kitchen corner, warm lights, and where one can stand. The wall between
//! the camera and the player is left out, so that one looks into the room. The house itself is
//! [`crate::game::home::Home`]; this only shows it.

use crate::farmview::FarmMats;
use crate::game::home::{Cell, Home};
use crate::game::items::Item;
use crate::game::{Ev, Game};
use crate::player::{GameCamera, Mover, Player};
use crate::session::GameEvent;
use crate::states::AppState;
use crate::util::flat;
use crate::world::layout::{HOUSE_DOOR, UNDER_X};
use crate::world::meshgen::*;
use crate::world::terrain::{ground_height, Terrain};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use std::sync::RwLock;

/// Where the room lies in the world (its north-west corner): far east, in the empty part of the map like the mine.
pub const ORIGIN: Vec2 = Vec2::new(UNDER_X - 300.0, -300.0);
pub const CELL: f32 = 2.0;
const WALL_H: f32 = 3.4;

/// The room as shown: its size and the cells that are blocked (for [`walkable`]).
static ROOM: RwLock<Option<((i32, i32), Vec<Cell>)>> = RwLock::new(None);

pub fn cell_center(c: Cell) -> Vec2 {
    ORIGIN + Vec2::new(c.0 as f32 + 0.5, c.1 as f32 + 0.5) * CELL
}

pub fn cell_at(p: Vec2) -> Cell {
    let l = (p - ORIGIN) / CELL;
    (l.x.floor() as i32, l.y.floor() as i32)
}

/// Is this point in the room (with a margin to the walls)?
pub fn in_room(p: Vec2) -> bool {
    p.x > ORIGIN.x - 6.0 && p.y > ORIGIN.y - 6.0 && p.x < ORIGIN.x + 40.0 && p.y < ORIGIN.y + 40.0
}

pub fn walkable(p: Vec2) -> bool {
    let Ok(g) = ROOM.read() else { return false };
    let Some(((w, h), blocked)) = g.as_ref() else { return false };
    let l = (p - ORIGIN) / CELL;
    let m = 0.3 / CELL;
    if l.x < m || l.y < m || l.x > *w as f32 - m || l.y > *h as f32 - m {
        return false;
    }
    !blocked.iter().any(|c| (cell_center(*c) - p).abs().max_element() < CELL * 0.42)
}

/// The model of a piece of furniture, its scale and how high it stands.
fn model_of(it: Item) -> Option<(&'static str, f32, f32)> {
    Some(match it {
        Item::Bed => ("models/dungeon/bed_decorated.glb", 0.8, 0.0),
        Item::BigBed => ("models/dungeon/bed_decorated.glb", 0.95, 0.0),
        Item::Table => ("models/dungeon/table_medium_tablecloth_decorated_B.glb", 0.75, 0.0),
        Item::LongTable => ("models/dungeon/table_long_decorated_A.glb", 0.7, 0.0),
        Item::Chair => ("models/dungeon/chair.glb", 0.95, 0.0),
        Item::Stool => ("models/dungeon/stool.glb", 1.0, 0.0),
        Item::Shelf => ("models/dungeon/shelves.glb", 0.8, -0.6),
        Item::BigShelf => ("models/dungeon/shelf_large.glb", 0.9, 0.3),
        Item::Barrel => ("models/dungeon/barrel_large.glb", 0.6, 0.0),
        Item::Keg => ("models/dungeon/keg_decorated.glb", 0.5, 0.0),
        Item::Crate => ("models/dungeon/box_large.glb", 0.75, 0.0),
        Item::Trunk => ("models/dungeon/trunk_large_A.glb", 0.9, 0.0),
        Item::Candles => ("models/dungeon/candle_triple.glb", 1.3, 0.0),
        Item::Banner => ("models/dungeon/banner_patternA_red.glb", 0.8, -0.4),
        Item::BannerBlue => ("models/dungeon/banner_patternB_blue.glb", 0.8, -0.4),
        Item::FoodPlate => ("models/dungeon/plate_food_A.glb", 0.9, 0.0),
        Item::Bottles => ("models/dungeon/bottle_A_labeled_green.glb", 1.4, 0.0),
        Item::Coins => ("models/dungeon/coin_stack_large.glb", 0.7, 0.0),
        Item::Pumpkinlamp => ("models/dungeon/candle_lit.glb", 1.4, 0.0),
        _ => return None,
    })
}

fn gives_light(it: Item) -> bool {
    matches!(it, Item::Candles | Item::Pumpkinlamp)
}

const WALLS: [u32; 4] = [0xe8dcc4, 0xe8b8b0, 0x9ab88a, 0x9a6a42];
const FLOORS: [u32; 4] = [0x8a5a34, 0xc49a68, 0x8a8a88, 0xa83a36];

#[derive(Component)]
struct HouseThing;

/// A wall of the room, and which way it looks into the room.
#[derive(Component)]
struct Wall(Vec2);

#[derive(Resource, Default)]
pub struct HouseShown {
    home: Option<Home>,
}

#[allow(clippy::too_many_arguments)]
fn sync_house(mut commands: Commands, game: Res<Game>, mut shown: ResMut<HouseShown>, server: Res<AssetServer>, mats: Res<FarmMats>, mut meshes: ResMut<Assets<Mesh>>, old: Query<Entity, With<HouseThing>>) {
    if !game.is_changed() || shown.home.as_ref() == Some(&game.home) {
        return;
    }
    shown.home = Some(game.home.clone());
    for e in &old {
        commands.entity(e).despawn();
    }
    let home = &game.home;
    let (w, h) = home.size();
    let mut blocked: Vec<Cell> = home.furniture.iter().filter(|(_, (it, _))| !matches!(it, Item::Banner | Item::BannerBlue)).map(|(c, _)| *c).collect();
    if let Some(k) = home.kitchen() {
        blocked.push(k);
    }
    if let Ok(mut g) = ROOM.write() {
        *g = Some(((w, h), blocked));
    }
    let size = Vec2::new(w as f32, h as f32) * CELL;
    let mid = ORIGIN + size * 0.5;
    // the floor: boards (or tiles) in two tones
    let mut floor = MeshBuf::default();
    let fc = lin(FLOORS[home.floor.min(3) as usize]);
    floor.add_solid(&cuboid(size.x + 0.8, 0.3, size.y + 0.8), Transform::from_xyz(mid.x, -0.15, mid.y), fc * 0.7);
    // (all round the room only darkness: four wide dark strips hide the open land out here)
    let dark = lin(0x16110d);
    let (fw, fh) = (size.x + 0.8, size.y + 0.8);
    let far = 80.0;
    for (c, s) in [
        (Vec2::new(mid.x, mid.y - fh * 0.5 - far * 0.5), Vec2::new(fw + far * 2.0, far)),
        (Vec2::new(mid.x, mid.y + fh * 0.5 + far * 0.5), Vec2::new(fw + far * 2.0, far)),
        (Vec2::new(mid.x - fw * 0.5 - far * 0.5, mid.y), Vec2::new(far, fh)),
        (Vec2::new(mid.x + fw * 0.5 + far * 0.5, mid.y), Vec2::new(far, fh)),
    ] {
        floor.add_solid(&cuboid(s.x, 0.2, s.y), Transform::from_xyz(c.x, 0.0, c.y), dark);
    }
    let boards = home.floor != 3;
    if boards {
        let n = (size.x / 0.5) as i32;
        for i in 0..n {
            let x = ORIGIN.x + (i as f32 + 0.5) * 0.5;
            let tone = if i % 2 == 0 { 1.0 } else { 0.88 } * if home.floor == 2 { 1.0 } else { 1.05 };
            floor.add_solid(&cuboid(0.47, 0.04, size.y), Transform::from_xyz(x, 0.02, mid.y), fc * tone);
        }
    } else {
        // (a rug with a border)
        floor.add_solid(&cuboid(size.x, 0.04, size.y), Transform::from_xyz(mid.x, 0.02, mid.y), lin(0xd8b060));
        floor.add_solid(&cuboid(size.x - 0.6, 0.05, size.y - 0.6), Transform::from_xyz(mid.x, 0.03, mid.y), fc);
    }
    commands.spawn((Mesh3d(meshes.add(floor.build())), MeshMaterial3d(mats.plain.clone()), NotShadowCaster, HouseThing, DespawnOnExit(AppState::Playing)));
    // the walls, each its own (so the one before the camera can be left out), with a skirting board and beams
    let wc = lin(WALLS[home.wall.min(3) as usize]);
    let beam = lin(0x5a3a22);
    let door = cell_center(home.door());
    let walls: [(Vec2, Vec2, Vec2); 4] = [
        // centre, size (x, z), inward
        (Vec2::new(mid.x, ORIGIN.y - 0.15), Vec2::new(size.x + 0.6, 0.3), Vec2::Y),
        (Vec2::new(ORIGIN.x - 0.15, mid.y), Vec2::new(0.3, size.y + 0.6), Vec2::X),
        (Vec2::new(ORIGIN.x + size.x + 0.15, mid.y), Vec2::new(0.3, size.y + 0.6), -Vec2::X),
        (Vec2::new(mid.x, ORIGIN.y + size.y + 0.15), Vec2::new(size.x + 0.6, 0.3), -Vec2::Y),
    ];
    for (k, (c, s, inward)) in walls.iter().enumerate() {
        let mut mb = MeshBuf::default();
        let south = k == 3;
        if south {
            // (with the door: two pieces and a lintel)
            let left = door.x - 0.9 - (ORIGIN.x - 0.3);
            let right = (ORIGIN.x + size.x + 0.3) - (door.x + 0.9);
            mb.add_solid(&cuboid(left, WALL_H, s.y), Transform::from_xyz(ORIGIN.x - 0.3 + left * 0.5, WALL_H * 0.5, c.y), wc);
            mb.add_solid(&cuboid(right, WALL_H, s.y), Transform::from_xyz(door.x + 0.9 + right * 0.5, WALL_H * 0.5, c.y), wc);
            mb.add_solid(&cuboid(1.8, 0.9, s.y), Transform::from_xyz(door.x, WALL_H - 0.45, c.y), wc);
            mb.add_solid(&cuboid(1.9, 2.5, 0.1), Transform::from_xyz(door.x, 1.25, c.y + 0.12), lin(0x6a4428));
        } else {
            mb.add_solid(&cuboid(s.x, WALL_H, s.y), Transform::from_xyz(c.x, WALL_H * 0.5, c.y), wc);
        }
        // skirting and a beam on top, on the inner side
        let inner = *c + *inward * 0.17;
        let (lx, lz) = if s.x > s.y { (s.x, 0.06) } else { (0.06, s.y) };
        mb.add_solid(&cuboid(lx, 0.25, lz), Transform::from_xyz(inner.x, 0.12, inner.y), beam);
        mb.add_solid(&cuboid(lx, 0.3, lz), Transform::from_xyz(inner.x, WALL_H - 0.15, inner.y), beam);
        // windows on the long walls
        if k == 0 || k == 3 {
            let n = (w / 3).max(1);
            for i in 0..n {
                let x = ORIGIN.x + size.x * (i as f32 + 0.5) / n as f32;
                if south && (x - door.x).abs() < 2.0 {
                    continue;
                }
                mb.add_solid(&cuboid(1.2, 1.0, 0.06), Transform::from_xyz(x, 1.9, inner.y), lin(0xbfe0f0));
                mb.add_solid(&cuboid(1.4, 0.12, 0.1), Transform::from_xyz(x, 1.35, inner.y), beam);
                mb.add_solid(&cuboid(0.08, 1.0, 0.08), Transform::from_xyz(x, 1.9, inner.y), beam);
            }
        }
        commands.spawn((Mesh3d(meshes.add(mb.build())), MeshMaterial3d(mats.plain.clone()), Wall(*inward), NotShadowCaster, HouseThing, DespawnOnExit(AppState::Playing)));
    }
    // a dark box all round, so that nothing of the far world shows through the door
    let mut dark = MeshBuf::default();
    dark.add_solid(&cuboid(size.x + 12.0, 0.2, 6.0), Transform::from_xyz(mid.x, -0.05, ORIGIN.y + size.y + 3.3), lin(0x3a5a2a));
    commands.spawn((Mesh3d(meshes.add(dark.build())), MeshMaterial3d(mats.plain.clone()), NotShadowCaster, HouseThing, DespawnOnExit(AppState::Playing)));
    // the kitchen: a counter with a stove
    if let Some(k) = home.kitchen() {
        let p = cell_center(k);
        let mut mb = MeshBuf::default();
        mb.add_solid(&cuboid(1.9, 1.0, 1.2), Transform::from_xyz(0.0, 0.5, -0.3), lin(0x9a6a3a));
        mb.add_solid(&cuboid(2.0, 0.08, 1.3), Transform::from_xyz(0.0, 1.04, -0.3), lin(0xd8c8a8));
        mb.add_solid(&cyl(0.22, 0.12, 12), Transform::from_xyz(-0.45, 1.12, -0.3), lin(0x2a2a2e));
        mb.add_solid(&cyl(0.22, 0.12, 12), Transform::from_xyz(0.45, 1.12, -0.3), lin(0x2a2a2e));
        mb.add_solid(&cyl(0.2, 0.3, 12), Transform::from_xyz(0.45, 1.3, -0.3), lin(0xb05a30));
        commands.spawn((Mesh3d(meshes.add(mb.build())), MeshMaterial3d(mats.plain.clone()), Transform::from_xyz(p.x, 0.0, p.y), HouseThing, DespawnOnExit(AppState::Playing)));
    }
    // the furniture
    for (c, (it, rot)) in &home.furniture {
        let p = cell_center(*c);
        let yaw = *rot as f32 * std::f32::consts::FRAC_PI_2;
        if let Some((path, scale, lift)) = model_of(*it) {
            commands.spawn((
                WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                Transform::from_xyz(p.x, lift.max(0.0), p.y).with_rotation(Quat::from_rotation_y(yaw)).with_scale(Vec3::splat(scale)),
                HouseThing,
                DespawnOnExit(AppState::Playing),
            ));
        } else {
            // (a potted plant: a pot and a round green crown)
            let mut mb = MeshBuf::default();
            mb.add_solid(&cyl(0.32, 0.5, 10), Transform::from_xyz(0.0, 0.25, 0.0), lin(0xb87850));
            mb.add_solid(&ico(0.5, 1), Transform::from_xyz(0.0, 0.95, 0.0), lin(0x4a9a3a));
            mb.add_solid(&ico(0.32, 1), Transform::from_xyz(0.2, 1.3, 0.1), lin(0x5ab048));
            commands.spawn((Mesh3d(meshes.add(mb.build())), MeshMaterial3d(mats.plain.clone()), Transform::from_xyz(p.x, 0.0, p.y), HouseThing, DespawnOnExit(AppState::Playing)));
        }
        if gives_light(*it) {
            commands.spawn((PointLight { color: Color::srgb(1.0, 0.72, 0.4), intensity: 120_000.0, range: 7.0, ..default() }, Transform::from_xyz(p.x, 1.6, p.y), HouseThing, DespawnOnExit(AppState::Playing)));
        }
    }
    // warm light from above
    for i in 0..((w / 4).max(1)) {
        let x = ORIGIN.x + size.x * (i as f32 + 0.5) / (w / 4).max(1) as f32;
        commands.spawn((PointLight { color: Color::srgb(1.0, 0.86, 0.66), intensity: 900_000.0, range: 18.0, ..default() }, Transform::from_xyz(x, WALL_H - 0.4, mid.y), HouseThing, DespawnOnExit(AppState::Playing)));
    }
}

/// Leave out the walls the camera looks through.
fn cut_walls(cam: Query<&GlobalTransform, With<GameCamera>>, player: Query<&Transform, With<Player>>, mut walls: Query<(&Wall, &mut Visibility)>) {
    let (Ok(c), Ok(p)) = (cam.single(), player.single()) else { return };
    let look = flat(p.translation) - flat(c.translation());
    let look = look.normalize_or_zero();
    for (w, mut vis) in &mut walls {
        // (a wall whose inner side faces away from the camera's view stands between)
        let want = if w.0.dot(look) > 0.25 { Visibility::Hidden } else { Visibility::Inherited };
        if *vis != want {
            *vis = want;
        }
    }
}

/// In and out: the player goes to the door inside, or out before the house; in bed in the morning.
fn move_player_with_house(mut events: MessageReader<GameEvent>, game: Res<Game>, terrain: Res<Terrain>, mut q: Query<(&mut Transform, &mut Mover), With<Player>>, mut cam: Query<&mut GameCamera>) {
    let mut to = None;
    for GameEvent(e) in events.read() {
        if let Ev::Inside(i) = e {
            to = Some(*i);
        }
    }
    let Some(inside) = to else { return };
    let Ok((mut tf, mut mv)) = q.single_mut() else { return };
    let (p, face) = if inside { (cell_center(game.home.door()), -Vec2::Y) } else { (HOUSE_DOOR + Vec2::new(0.0, 1.4), Vec2::Y) };
    tf.translation = Vec3::new(p.x, if inside { 0.0 } else { ground_height(&terrain, p.x, p.y) }, p.y);
    tf.rotation = Quat::from_rotation_y(face.x.atan2(face.y));
    mv.facing = face;
    mv.vel = Vec2::ZERO;
    if inside
        && let Ok(mut c) = cam.single_mut() {
            c.yaw = 0.0;
            c.pitch = c.pitch.max(0.62);
        }
}

/// Where one stands on waking: beside the bed (or, if the game says outside, before the house).
pub fn wake_spot(game: &Game) -> Option<Vec2> {
    if !game.inside {
        return None;
    }
    let bed = game.home.furniture.iter().find(|(_, (i, _))| matches!(i, Item::Bed | Item::BigBed)).map(|(c, _)| *c).unwrap_or((0, 0));
    for (dx, dy) in [(1, 0), (0, 1), (1, 1), (-1, 0), (0, -1)] {
        let c = (bed.0 + dx, bed.1 + dy);
        if game.home.free(c) {
            return Some(cell_center(c));
        }
    }
    Some(cell_center(game.home.door()))
}

/// What inside is within reach.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum HouseNear {
    Door,
    Bed(Cell),
    Kitchen,
    Furniture(Cell),
    /// a free cell ahead (to set something down)
    Free(Cell),
}

pub fn house_near(game: &Game, pos: Vec2, facing: Vec2) -> Option<HouseNear> {
    let home = &game.home;
    if pos.distance(cell_center(home.door())) < 1.0 && facing.y > 0.3 {
        return Some(HouseNear::Door);
    }
    let ahead = cell_at(pos + facing.normalize_or_zero() * 1.3);
    let here = cell_at(pos);
    let target = if ahead != here { ahead } else { cell_at(pos + facing.normalize_or_zero() * 2.0) };
    if Some(target) == home.kitchen() {
        return Some(HouseNear::Kitchen);
    }
    if let Some((it, _)) = home.furniture.get(&target) {
        return Some(if matches!(it, Item::Bed | Item::BigBed) { HouseNear::Bed(target) } else { HouseNear::Furniture(target) });
    }
    // (by the door, facing into the room, one may still set something down)
    if pos.distance(cell_center(home.door())) < 1.6 && (facing.y > -0.5 || !home.free(target)) {
        return Some(HouseNear::Door);
    }
    home.free(target).then_some(HouseNear::Free(target))
}

fn reset(mut shown: ResMut<HouseShown>) {
    *shown = HouseShown::default();
    if let Ok(mut g) = ROOM.write() {
        *g = None;
    }
}

pub struct HouseViewPlugin;

impl Plugin for HouseViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HouseShown>()
            .add_systems(OnEnter(AppState::Playing), reset)
            .add_systems(Update, (sync_house, move_player_with_house, cut_walls).run_if(in_state(AppState::Playing)).after(crate::session::SessionSet));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(clippy::assertions_on_constants)]
    fn the_room_is_apart_from_the_mine_and_the_island() {
        let far = ORIGIN + Vec2::new(20.0, 16.0);
        assert!(ORIGIN.x > crate::world::layout::WORLD_HALF + 100.0);
        // (the mine starts at UNDER_X; the biggest room ends well before)
        assert!(far.x < UNDER_X - 50.0);
        assert!(in_room(cell_center((3, 3))));
        assert!(!in_room(Vec2::new(UNDER_X + 10.0, 10.0)));
        assert_eq!(cell_at(cell_center((4, 2))), (4, 2));
    }
}
