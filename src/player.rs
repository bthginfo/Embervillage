//! The player in the world: walking (with the land, houses, trees and what lies on the farm in the way), the camera
//! that follows from above and behind (turned and zoomed by the player), the tile in front of them that a tool
//! works on, and the buttons: X uses what is in the hand, A acts on what is near (harvest, the bin, the door), Y eats.

use crate::assets::Anim;
use crate::game::farm::{self, Tile};
use crate::game::items::Item;
use crate::game::{tuning, Cmd, Ev, Game};
use crate::input::{Btn, Controls};
use crate::models::{spawn_visual, AnimCtl, FigureAssets, Held, Look, PLAYER_LOOKS};
use crate::session::{GameEvent, PlayerCommand};
use crate::states::{in_world, AppState, PlayState};
use crate::util::*;
use crate::world::layout::*;
use crate::world::props::{Colliders, Crowns};
use crate::world::terrain::{ground_height, Terrain};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;

#[derive(Component)]
pub struct Player;

/// The camera that follows the player: its turn round them, its height angle, its distance.
#[derive(Component, Clone)]
pub struct GameCamera {
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
    /// where it looks (smoothed)
    pub focus: Vec3,
}

#[derive(Component, Default)]
pub struct Mover {
    pub vel: Vec2,
    pub facing: Vec2,
    /// seconds the player stands still for a swing
    pub busy: f32,
}

/// The marker on the tile a tool would work on.
#[derive(Component)]
pub struct TileCursor;

/// What the buttons would do now (for the HUD's hints).
#[derive(Resource, Default, Clone, PartialEq)]
pub struct Prompt {
    pub a: Option<String>,
    pub x: Option<String>,
    pub y: Option<String>,
}

/// Something near the player to act on with A.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Near {
    Bin,
    Door,
    Water,
    Crop(Tile),
    Npc(crate::game::village::Npc),
    Board,
    Wild(crate::wildview::WildSpot),
    Cave(crate::below::CaveNear),
    MineDoor,
    Ranch(crate::ranchview::RanchNear),
    House(crate::houseview::HouseNear),
    Machine(Tile),
    Chest(Tile),
    Lighthouse,
}

/// What other parts of the world found within reach of the player this frame (people, the notice board).
#[derive(Resource, Default, Clone, Copy)]
pub struct Reach {
    pub npc: Option<crate::game::village::Npc>,
    pub board: bool,
    pub mine_door: bool,
    pub beacon: bool,
}

pub fn player_pos(q: &Query<&Transform, With<Player>>) -> Option<Vec2> {
    q.single().ok().map(|t| flat(t.translation))
}

pub fn spawn_player(mut commands: Commands, server: Res<AssetServer>, fa: Res<FigureAssets>, terrain: Res<Terrain>, game: Res<Game>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let p = crate::houseview::wake_spot(&game).unwrap_or(WAKE_POS);
    let h = ground_height(&terrain, p.x, p.y);
    let (model, _, parts) = PLAYER_LOOKS[(game.look as usize).min(PLAYER_LOOKS.len() - 1)];
    let root = commands
        .spawn((
            Transform::from_xyz(p.x, h, p.y).with_rotation(Quat::from_rotation_y(0.0)),
            Visibility::default(),
            Player,
            Mover { facing: Vec2::Y, ..default() },
            AnimCtl::default(),
            Held::default(),
            DespawnOnExit(AppState::Playing),
        ))
        .id();
    spawn_visual(&mut commands, &server, &fa, root, model, 1.0, Look { show: parts.to_vec(), tint: None });
    let yaw = 0.0;
    commands.spawn((
        Camera3d::default(),
        Camera { order: 0, ..default() },
        Projection::Perspective(PerspectiveProjection { fov: 50f32.to_radians(), far: 5200.0, near: 0.3, ..default() }),
        Tonemapping::None,
        DistanceFog { falloff: FogFalloff::Exponential { density: 0.0036 }, ..default() },
        Transform::from_xyz(p.x, h + 10.0, p.y + 12.0).looking_at(Vec3::new(p.x, h + 1.0, p.y), Vec3::Y),
        GameCamera { yaw, pitch: 0.78, dist: 14.0, focus: Vec3::new(p.x, h + 1.0, p.y) },
        IsDefaultUiCamera,
        DespawnOnExit(AppState::Playing),
    ));
    // the tile cursor: a thin square frame
    let mut mb = crate::world::meshgen::MeshBuf::default();
    let w = TILE * 0.5;
    let t = 0.07;
    let c = LinearRgba::new(1.0, 0.97, 0.85, 0.8);
    for (x, z, sx, sz) in [(0.0, -w, w * 2.0, t), (0.0, w, w * 2.0, t), (-w, 0.0, t, w * 2.0), (w, 0.0, t, w * 2.0)] {
        mb.add_solid(&crate::world::meshgen::cuboid(sx, 0.03, sz), Transform::from_xyz(x, 0.0, z), c);
    }
    commands.spawn((
        Mesh3d(meshes.add(mb.build())),
        MeshMaterial3d(mats.add(StandardMaterial { base_color: Color::srgba(1.0, 0.97, 0.85, 0.75), unlit: true, alpha_mode: AlphaMode::Blend, ..default() })),
        Transform::from_xyz(p.x, h, p.y),
        Visibility::Hidden,
        TileCursor,
        crate::paint::KeepStandard,
        bevy::light::NotShadowCaster,
        DespawnOnExit(AppState::Playing),
    ));
}

/// Push a circle out of what stands on the farm.
fn farm_resolve(game: &Game, mut p: Vec2, r: f32) -> Vec2 {
    let Some(t0) = tile_at(p).map(|t| (t.x, t.y)) else {
        // (just outside the farm the edge tiles still count)
        let l = (p - FARM_ORIGIN) / TILE;
        if l.x < -2.0 || l.y < -2.0 || l.x > FARM_W as f32 + 1.0 || l.y > FARM_H as f32 + 1.0 {
            return p;
        }
        return farm_resolve_at(game, p, r, (l.x.floor() as i32, l.y.floor() as i32));
    };
    p = farm_resolve_at(game, p, r, t0);
    p
}

fn farm_resolve_at(game: &Game, mut p: Vec2, r: f32, t0: Tile) -> Vec2 {
    for dy in -1..=1 {
        for dx in -1..=1 {
            let t = (t0.0 + dx, t0.1 + dy);
            let Some(o) = game.farm.objs.get(&t) else { continue };
            if !o.blocks() {
                continue;
            }
            let c = farm::world_of(t);
            let rr = match o {
                farm::Obj::Tree(..) => 0.55,
                farm::Obj::Boulder(_) | farm::Obj::Stump(_) => 0.6,
                _ => 0.42,
            } + r;
            let d = p - c;
            let l = d.length();
            if l < rr && l > 1e-4 {
                p = c + d / l * rr;
            }
        }
    }
    p
}

#[allow(clippy::too_many_arguments)]
fn move_player(
    time: Res<Time>,
    controls: Res<Controls>,
    terrain: Res<Terrain>,
    colliders: Option<Res<Colliders>>,
    game: Res<Game>,
    cam: Query<&GameCamera>,
    mut q: Query<(&mut Transform, &mut Mover, &mut AnimCtl), With<Player>>,
) {
    let dt = time.delta_secs().min(0.05);
    let Ok((mut tf, mut mv, mut anim)) = q.single_mut() else { return };
    let yaw = cam.single().map(|c| c.yaw).unwrap_or(0.0);
    mv.busy = (mv.busy - dt).max(0.0);
    let input = controls.move_axis.clamp_length_max(1.0);
    // (forward on the stick is away from the camera)
    let fwd = Vec2::new(-yaw.sin(), -yaw.cos());
    let right = Vec2::new(-fwd.y, fwd.x);
    let dir = fwd * input.y + right * input.x;
    let mag = dir.length();
    let speed = if mag < 0.05 || mv.busy > 0.0 {
        0.0
    } else if controls.pressed(Btn::LB) || mag > 0.92 {
        tuning::RUN_SPEED * mag.max(0.8)
    } else {
        tuning::WALK_SPEED * mag.max(0.4)
    };
    let target = if speed > 0.0 { dir.normalize() * speed } else { Vec2::ZERO };
    mv.vel = mv.vel.lerp(target, (dt * 14.0).min(1.0));
    if mag > 0.05 && mv.busy <= 0.0 {
        mv.facing = mv.facing.lerp(dir.normalize(), (dt * 14.0).min(1.0)).normalize_or(dir.normalize());
    }
    let p = flat(tf.translation);
    let mut np = p + mv.vel * dt;
    if let Some(c) = &colliders {
        np = c.resolve(np, 0.38);
    }
    np = farm_resolve(&game, np, 0.32);
    if !crate::world::walkable_at(&terrain, np) {
        // (slide along the edge: try each axis on its own)
        let a = Vec2::new(np.x, p.y);
        let b = Vec2::new(p.x, np.y);
        np = if crate::world::walkable_at(&terrain, a) {
            a
        } else if crate::world::walkable_at(&terrain, b) {
            b
        } else {
            p
        };
    }
    let moved = np.distance(p) / dt.max(1e-4);
    tf.translation = Vec3::new(np.x, ground_height(&terrain, np.x, np.y), np.y);
    tf.rotation = Quat::from_rotation_y(mv.facing.x.atan2(mv.facing.y));
    anim.speed = if mv.vel.length() > 0.2 { moved.min(mv.vel.length()) } else { 0.0 };
}

/// From the hero towards the camera.
fn view_dir(yaw: f32, pitch: f32) -> Vec3 {
    Vec3::new(yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos())
}

/// The pitch and distance at which nothing solid stands between the eye and the hero: with a house or the well in
/// the way, first look down over its roof, more steeply; only where that is not enough, pull in before it, so a roof
/// never hides them.
pub(crate) fn clear_view(cr: &crate::world::props::Crowns, focus: Vec3, yaw: f32, pitch: f32, dist: f32) -> (f32, f32) {
    if cr.first_block(focus, view_dir(yaw, pitch), dist).is_none() {
        return (pitch, dist);
    }
    if let Some(p) = (1..=10).map(|i| pitch + i as f32 * 0.08).find(|&p| p <= 1.35 && cr.first_block(focus, view_dir(yaw, p), dist).is_none()) {
        return (p, dist);
    }
    let at = cr.first_block(focus, view_dir(yaw, pitch), dist).unwrap_or(dist);
    (pitch, (at - 0.6).max(3.0).min(dist))
}

#[allow(clippy::too_many_arguments)]
fn follow_camera(
    time: Res<Time<Real>>,
    controls: Res<Controls>,
    crowns: Option<Res<Crowns>>,
    terrain: Res<Terrain>,
    player: Query<&Transform, (With<Player>, Without<GameCamera>)>,
    mut cam: Query<(&mut Transform, &mut GameCamera)>,
    play: Option<Res<State<PlayState>>>,
    mut pulled: Local<(Option<f32>, Vec3, Option<f32>)>,
) {
    let dt = time.delta_secs().min(0.05);
    let Ok(ptf) = player.single() else { return };
    let Ok((mut tf, mut c)) = cam.single_mut() else { return };
    let free = play.is_some_and(|p| *p.get() == PlayState::World);
    if free {
        c.yaw = wrap_angle(c.yaw - controls.look_axis.x * dt * 2.4);
        c.pitch = (c.pitch + controls.look_axis.y * dt * 1.2).clamp(0.45, 1.25);
        c.dist = (c.dist + controls.zoom * 0.9).clamp(6.0, 30.0);
        if controls.pressed(Btn::LT) {
            c.dist = (c.dist + dt * 12.0).min(30.0);
        }
        if controls.pressed(Btn::RT) {
            c.dist = (c.dist - dt * 12.0).max(6.0);
        }
    }
    let target = ptf.translation + Vec3::Y * 1.1;
    c.focus = c.focus.lerp(target, (dt * 9.0).min(1.0));
    // (below the earth and indoors: steeper and nearer, to look over the walls)
    let closed = c.focus.x > UNDER_X - 400.0;
    let mut pitch = if closed { c.pitch.max(1.0) } else { c.pitch };
    let mut d = if closed { c.dist.min(13.0) } else { c.dist };
    if let Some(cr) = crowns.as_ref() {
        (pitch, d) = clear_view(cr, c.focus, c.yaw, pitch, d);
    }
    // (in quickly, out again slowly, so it does not jump back and forth at a roof's edge; afresh after a jump of
    // the hero, into the mine, a house, or the morning)
    if target.distance(pulled.1) > 4.0 {
        pulled.0 = None;
        pulled.2 = None;
    }
    pulled.1 = target;
    let pitch = match pulled.2 {
        Some(p) if p < pitch => (p + dt * 3.0).min(pitch),
        Some(p) => (p - dt * 1.5).max(pitch),
        None => pitch,
    };
    pulled.2 = Some(pitch);
    let dir = view_dir(c.yaw, pitch);
    let eff = match pulled.0 {
        Some(p) if p < d => (p + dt * 6.0).min(d),
        Some(p) => (p - dt * 30.0).max(d),
        None => d,
    };
    pulled.0 = Some(eff);
    let d = eff;
    let mut eye = c.focus + dir * d;
    // (kept above the ground)
    let g = terrain.height(eye.x, eye.z).max(WATER_Y);
    if eye.y < g + 1.2 {
        eye.y = g + 1.2;
    }
    *tf = Transform::from_translation(eye).looking_at(c.focus, Vec3::Y);
}

/// What is near enough to act on with A.
#[allow(clippy::too_many_arguments)]
pub fn near_thing(game: &Game, terrain: &Terrain, reach: &Reach, wild: &crate::wildview::WildShown, cave: &crate::below::Shown, ranch: &crate::ranchview::RanchShown, pos: Vec2, facing: Vec2) -> Option<Near> {
    if game.mine.floor > 0 {
        return crate::below::cave_near(cave, game, pos, facing).map(Near::Cave);
    }
    if game.inside {
        return crate::houseview::house_near(game, pos, facing).map(Near::House);
    }
    if reach.mine_door {
        return Some(Near::MineDoor);
    }
    if let Some(n) = reach.npc {
        return Some(Near::Npc(n));
    }
    if reach.board {
        return Some(Near::Board);
    }
    if reach.beacon {
        return Some(Near::Lighthouse);
    }
    if let Some(r) = crate::ranchview::ranch_near(ranch, game, pos, facing) {
        return Some(Near::Ranch(r));
    }
    if let Some(w) = crate::wildview::wild_ahead(wild, pos, facing) {
        return Some(Near::Wild(w));
    }
    let ahead = farm::tile_ahead(pos, facing);
    match game.farm.objs.get(&ahead) {
        Some(farm::Obj::Placed(Item::Chest)) => return Some(Near::Chest(ahead)),
        Some(farm::Obj::Placed(m)) if crate::game::machines::is_machine(*m) => return Some(Near::Machine(ahead)),
        _ => {}
    }
    if game.farm.soil.get(&ahead).and_then(|s| s.crop).is_some_and(|c| c.ripe()) || matches!(game.farm.objs.get(&ahead), Some(farm::Obj::Forage(_))) {
        return Some(Near::Crop(ahead));
    }
    // (a ripe crop right under the feet, too)
    let under = farm::tile_ahead(pos, Vec2::ZERO);
    if game.farm.soil.get(&under).and_then(|s| s.crop).is_some_and(|c| c.ripe()) {
        return Some(Near::Crop(under));
    }
    if pos.distance(SHIP_BIN) < 2.6 {
        return Some(Near::Bin);
    }
    if game.found_waiting() && pos.distance(crate::world::layout::FOUND_BOX) < 2.4 {
        return Some(Near::Chest(crate::game::machines::FOUND));
    }
    if pos.distance(HOUSE_DOOR) < 2.6 {
        return Some(Near::Door);
    }
    // (with the rod, water a few steps ahead counts: a shore is rarely straight; the can is filled right at the edge,
    // so a bed by the pond can still be watered)
    let rod = game.in_hand().is_some_and(|s| s.item == crate::game::items::Item::FishingRod);
    let reach: &[f32] = if rod { &[1.6, 2.5, 3.4] } else { &[1.6] };
    let wet = reach.iter().any(|d| {
        let a = pos + facing.normalize_or_zero() * *d;
        terrain.height(a.x, a.y) < WATER_Y - 0.25
    });
    if wet && pos.x < UNDER_X - 400.0 {
        return Some(Near::Water);
    }
    None
}

/// A held button starts to repeat after this long.
const HOLD_AFTER: f32 = 0.22;
/// How long a swing of a tool, and a reach of the hand (sowing, harvesting), hold the figure in place.
const SWING_SECS: f32 = 0.3;
const REACH_SECS: f32 = 0.18;

#[allow(clippy::too_many_arguments, clippy::field_reassign_with_default)]
fn act(
    mut controls: ResMut<Controls>,
    terrain: Res<Terrain>,
    game: Res<Game>,
    mut q: Query<(&Transform, &mut Mover), With<Player>>,
    mut cmds: MessageWriter<PlayerCommand>,
    mut next: ResMut<NextState<PlayState>>,
    mut prompt: ResMut<Prompt>,
    mut open: ResMut<crate::ui::OpenPanel>,
    reach: Res<Reach>,
    wild: Res<crate::wildview::WildShown>,
    cave: Res<crate::below::Shown>,
    (ranch, mut fishing): (Res<crate::ranchview::RanchShown>, ResMut<crate::fishing::Fishing>),
    (time, mut held): (Res<Time>, Local<[f32; 2]>),
) {
    // (how long A and X have been held: a held button goes on working, tile after tile)
    for (i, b) in [Btn::A, Btn::X].into_iter().enumerate() {
        held[i] = if controls.pressed(b) { held[i] + time.delta_secs() } else { 0.0 };
    }
    let Ok((tf, mv)) = q.single_mut() else { return };
    let pos = flat(tf.translation);
    let facing = mv.facing;
    if fishing.active() {
        let p = Prompt { a: Some("Einholen".into()), ..default() };
        if *prompt != p {
            *prompt = p;
        }
        return;
    }
    // the hotbar
    if let Some(i) = controls.key_slot.filter(|i| *i < crate::game::HOTBAR) {
        cmds.write(PlayerCommand(Cmd::Select(i)));
    }
    if controls.just_pressed(Btn::RB) {
        cmds.write(PlayerCommand(Cmd::Select((game.selected + 1) % crate::game::HOTBAR)));
    }
    if controls.just_pressed(Btn::LB) && controls.move_axis.length() < 0.1 {
        cmds.write(PlayerCommand(Cmd::Select((game.selected + crate::game::HOTBAR - 1) % crate::game::HOTBAR)));
    }
    let near = near_thing(&game, &terrain, &reach, &wild, &cave, &ranch, pos, facing);
    use crate::below::CaveNear;
    let cave_rock = match near {
        Some(Near::Cave(CaveNear::Rock(i))) => Some(i),
        _ => None,
    };
    use crate::game::wild::Node;
    let wild_tool = match near {
        Some(Near::Wild(w)) if w.node != Node::Forage => Some(w),
        _ => None,
    };
    let hand = game.in_hand().map(|s| s.item);
    let ahead = farm::tile_ahead(pos, facing);
    // what the buttons would do
    // (the right tool for what is in the way comes to hand by itself, if it is in the row of ten)
    let want = if cave_rock.is_some() {
        Some(Item::Pickaxe)
    } else if let Some(w) = wild_tool {
        w.node.tool()
    } else if farm::on_farm(ahead) && game.mine.floor == 0 && !game.inside {
        game.farm.objs.get(&ahead).filter(|o| !matches!(o, farm::Obj::Placed(_))).and_then(|o| o.needs())
    } else {
        None
    };
    let auto_slot = match (hand, want) {
        (Some(h), Some(w)) if h != w && h.is_tool() && h != Item::FishingRod => game.inv.slots.iter().take(crate::game::HOTBAR).position(|s| s.is_some_and(|s| s.item == w)),
        _ => None,
    };
    // (what the X button will work with)
    let tool = if auto_slot.is_some() { want } else { hand };
    let mut p = Prompt::default();
    p.a = near.map(|n| match n {
        Near::Bin => "Versandkiste".to_string(),
        Near::Door => "Hineingehen".to_string(),
        Near::Water if hand == Some(Item::WateringCan) => "Auffüllen".to_string(),
        Near::Water => "Wasser".to_string(),
        Near::Crop(_) => "Ernten".to_string(),
        Near::Npc(n) => format!("Mit {} reden", n.name()),
        Near::Board => "Aushang lesen".to_string(),
        Near::Lighthouse if game.beacon_lit => String::new(),
        Near::Lighthouse if crate::game::quests::STORY.get(game.quests.story).is_some_and(|s| s.goal == crate::game::quests::Goal::Beacon) => "Glutlicht entzünden".to_string(),
        Near::Lighthouse => "Leuchtturm ansehen".to_string(),
        Near::Cave(CaveNear::Down) => "Leiter hinab".to_string(),
        Near::Cave(CaveNear::Up) => "Nach oben".to_string(),
        Near::Cave(CaveNear::Rock(_)) => "Stein (Spitzhacke)".to_string(),
        Near::MineDoor => "Förderkorb".to_string(),
        Near::Chest(t) if t == crate::game::machines::FOUND => "Fundkiste öffnen".to_string(),
        Near::Chest(_) => "Truhe öffnen".to_string(),
        Near::Machine(t) => {
            let m = match game.farm.objs.get(&t) {
                Some(farm::Obj::Placed(m)) => *m,
                _ => Item::Chest,
            };
            match game.farm.work.get(&t) {
                Some(w) if game.machine_ready(t) => format!("{} nehmen", w.out.item.name()),
                Some(_) => format!("{} arbeitet …", m.name()),
                None => match hand.and_then(|h| crate::game::machines::recipe(m, h)) {
                    Some((n, out, _)) => format!("Hinein ({n}×) → {}", out.name()),
                    None if m == Item::BeeHouse => "Bienen bei der Arbeit".to_string(),
                    None => format!("{} (etwas Passendes in die Hand)", m.name()),
                },
            }
        }
        Near::House(h) => {
            use crate::houseview::HouseNear as H;
            match h {
                H::Door => "Hinausgehen".to_string(),
                H::Bed(_) => "Schlafen".to_string(),
                H::Kitchen => "Kochen".to_string(),
                H::Furniture(_) => "Aufheben".to_string(),
                H::Free(_) => String::new(),
            }
        }
        Near::Ranch(crate::ranchview::RanchNear::Feeder) => format!("Heu einfüllen ({})", game.ranch.hay),
        Near::Ranch(crate::ranchview::RanchNear::Animal(id)) => match game.ranch.animals.iter().find(|a| a.id == id) {
            Some(a) if a.ready.is_some() => format!("{} nehmen", a.kind.def().product.name()),
            Some(a) if !a.petted => format!("{} streicheln", a.name),
            Some(a) => match a.hearts() {
                1 => format!("{} · 1 Herz", a.name),
                h => format!("{} · {h} Herzen", a.name),
            },
            None => "Tier".to_string(),
        },
        Near::Wild(w) => match w.node {
            Node::Forage => "Aufheben".to_string(),
            Node::Log => "Holz (Axt)".to_string(),
            _ => "Stein (Spitzhacke)".to_string(),
        },
    });
    if wild_tool.is_some() || cave_rock.is_some() || p.a.as_deref() == Some("") {
        p.a = None;
    }
    if near == Some(Near::Water) && hand != Some(Item::WateringCan) {
        p.a = None;
    }
    p.x = tool.map(|h| match h {
        Item::Hoe => "Hacken".into(),
        Item::WateringCan => format!("Gießen ({}/{})", game.water, game.can_capacity()),
        Item::FishingRod if near == Some(Near::Water) => "Angeln".into(),
        Item::FishingRod => String::new(),
        Item::Axe if wild_tool.is_some_and(|w| w.node == Node::Log) => "Holz hacken".into(),
        Item::Axe => "Hacken (Holz)".into(),
        Item::Pickaxe => "Zerschlagen".into(),
        Item::Sword if game.mine.floor > 0 => "Schlagen".into(),
        _ if game.mine.floor > 0 => String::new(),
        _ if wild_tool.is_some() => "Abbauen".into(),
        Item::Scythe => "Mähen".into(),
        Item::Sword => "Schlagen".into(),
        i if i.crop().is_some() => "Säen".into(),
        i if i.edible() => "Essen".into(),
        i => format!("{} benutzen", i.name()),
    });
    p.y = hand.filter(|h| h.edible()).map(|_| "Essen".into());
    let idle_tool = hand.is_some_and(|h| (h.is_tool() || h.crop().is_some()) && h != Item::FishingRod && !(h == Item::WateringCan && near == Some(Near::Water))) && !farm::on_farm(ahead) && wild_tool.is_none() && game.mine.floor == 0;
    // (furniture belongs in the house: outside it has nothing to do)
    let furniture_outside = hand.is_some_and(|h| h.cat() == crate::game::items::Cat::Furniture) && !game.inside;
    if p.x.as_deref() == Some("") || idle_tool || furniture_outside || (game.mine.floor > 0 && hand == Some(Item::Pickaxe) && cave_rock.is_none()) {
        p.x = None;
    }
    if game.inside {
        use crate::houseview::HouseNear as H;
        let furn = hand.is_some_and(|h| h.cat() == crate::game::items::Cat::Furniture);
        p.x = match near {
            Some(Near::House(H::Free(_))) if furn => Some("Aufstellen".into()),
            _ if hand.is_some_and(|h| h.edible()) => Some("Essen".into()),
            _ => None,
        };
        if let Some(Near::House(H::Furniture(_) | H::Bed(_))) = near {
            p.y = Some("Drehen".into());
        }
        if let Some(Near::House(H::Bed(_))) = near
            && game.home.beds() > 1 {
                p.x = Some("Aufheben".into());
            }
    }
    // (food: one button is enough)
    if p.x.is_some() && p.x == p.y {
        p.x = None;
    }
    if *prompt != p {
        *prompt = p;
    }
    if controls.just_pressed(Btn::Start) {
        controls.consume(Btn::Start);
        *open = crate::ui::OpenPanel::Menu;
        next.set(PlayState::Menu);
        return;
    }
    if mv.busy > 0.0 {
        return;
    }
    // (held, A goes on harvesting and picking up; nothing else: a door or a talk is opened by a press)
    let a_again = held[0] > HOLD_AFTER
        && !controls.just_pressed(Btn::A)
        && match near {
            // (only where it would give something: a full backpack is said once, not over and over)
            Some(Near::Crop(t)) => game.clone().apply(Cmd::Harvest(t)).is_ok(),
            Some(Near::Wild(w)) => w.node == Node::Forage && game.clone().apply(Cmd::Gather { spot: w.id, habitat: w.habitat, node: w.node }).is_ok(),
            _ => false,
        };
    if controls.just_pressed(Btn::A) || a_again {
        controls.consume(Btn::A);
        match near {
            Some(Near::Crop(t)) => {
                cmds.write(PlayerCommand(Cmd::Harvest(t)));
            }
            Some(Near::Bin) => {
                *open = crate::ui::OpenPanel::Bin;
                next.set(PlayState::Shop);
            }
            Some(Near::Door) => {
                cmds.write(PlayerCommand(Cmd::EnterHouse));
            }
            Some(Near::Chest(t)) => {
                *open = crate::ui::OpenPanel::Chest(t);
                next.set(PlayState::Shop);
            }
            Some(Near::Machine(t)) => {
                if game.farm.work.contains_key(&t) {
                    cmds.write(PlayerCommand(Cmd::EmptyMachine(t)));
                } else {
                    cmds.write(PlayerCommand(Cmd::LoadMachine(t)));
                }
            }
            Some(Near::House(h)) => {
                use crate::houseview::HouseNear as H;
                match h {
                    H::Door => {
                        cmds.write(PlayerCommand(Cmd::LeaveHouse));
                    }
                    H::Bed(_) => {
                        *open = crate::ui::OpenPanel::Sleep;
                        next.set(PlayState::Confirm);
                    }
                    H::Kitchen => {
                        *open = crate::ui::OpenPanel::Cook;
                        next.set(PlayState::Dialogue);
                    }
                    H::Furniture(c) => {
                        cmds.write(PlayerCommand(Cmd::TakeFurniture(c)));
                    }
                    H::Free(_) => {}
                }
            }
            Some(Near::Water) if hand == Some(Item::WateringCan) => {
                cmds.write(PlayerCommand(Cmd::Refill));
            }
            Some(Near::Npc(n)) => {
                *open = crate::ui::OpenPanel::Talk(n);
                next.set(PlayState::Dialogue);
            }
            Some(Near::Board) => {
                *open = crate::ui::OpenPanel::Board;
                next.set(PlayState::Dialogue);
            }
            Some(Near::Lighthouse) if !game.beacon_lit => {
                cmds.write(PlayerCommand(Cmd::LightBeacon));
            }
            Some(Near::Cave(CaveNear::Down)) => {
                cmds.write(PlayerCommand(Cmd::Descend));
            }
            Some(Near::Cave(CaveNear::Up)) => {
                cmds.write(PlayerCommand(Cmd::LeaveMine));
            }
            Some(Near::Ranch(crate::ranchview::RanchNear::Feeder)) => {
                cmds.write(PlayerCommand(Cmd::FillFeeder));
            }
            Some(Near::Ranch(crate::ranchview::RanchNear::Animal(id))) => {
                if game.ranch.animals.iter().any(|a| a.id == id && a.ready.is_some()) {
                    cmds.write(PlayerCommand(Cmd::Collect(id)));
                } else {
                    cmds.write(PlayerCommand(Cmd::Pet(id)));
                }
            }
            Some(Near::MineDoor) => {
                *open = crate::ui::OpenPanel::Lift;
                next.set(PlayState::Dialogue);
            }
            Some(Near::Wild(w)) if w.node == Node::Forage => {
                cmds.write(PlayerCommand(Cmd::Gather { spot: w.id, habitat: w.habitat, node: w.node }));
            }
            _ => {}
        }
    }
    // (held, X goes on with the tool or the seeds, but only where that does something: no words of refusal, no
    // wasted swing; food, the rod and furniture are never repeated)
    let x_again = held[1] > HOLD_AFTER && !controls.just_pressed(Btn::X) && hand.is_some_and(|h| (h.is_tool() && h != Item::FishingRod) || h.crop().is_some());
    if controls.just_pressed(Btn::X) || x_again {
        controls.consume(Btn::X);
        let mut sim = None;
        if let Some(i) = auto_slot {
            if !x_again {
                cmds.write(PlayerCommand(Cmd::Select(i)));
            }
            let mut g = game.clone();
            g.selected = i;
            sim = Some(g);
        }
        let hand = tool;
        // (a repeat is only sent if it would do something)
        let mut send = |c: Cmd| {
            if !x_again || sim.clone().unwrap_or_else(|| game.clone()).apply(c).is_ok() {
                if x_again && sim.is_some() {
                    cmds.write(PlayerCommand(Cmd::Select(sim.as_ref().map_or(game.selected, |g| g.selected))));
                }
                cmds.write(PlayerCommand(c));
            }
        };
        if x_again && game.inside {
            return;
        }
        if let Some(Near::House(crate::houseview::HouseNear::Bed(c))) = near {
            if game.home.beds() > 1 {
                cmds.write(PlayerCommand(Cmd::TakeFurniture(c)));
            }
            return;
        }
        match hand {
            Some(Item::WateringCan) if near == Some(Near::Water) => {
                send(Cmd::Refill);
            }
            Some(Item::FishingRod) => {
                if near == Some(Near::Water) {
                    crate::fishing::cast(&mut fishing, &game, pos, facing);
                }
            }
            Some(Item::Pickaxe) if cave_rock.is_some() => {
                send(Cmd::MineRock(cave_rock.expect("rock")));
            }
            Some(_) if game.mine.floor > 0 => {
                // (below the earth there is no field to work)
            }
            Some(h) if game.inside => match near {
                Some(Near::House(crate::houseview::HouseNear::Free(c))) if h.cat() == crate::game::items::Cat::Furniture => {
                    cmds.write(PlayerCommand(Cmd::PlaceFurniture(c)));
                }
                _ if h.edible() => {
                    cmds.write(PlayerCommand(Cmd::Eat));
                }
                _ => {}
            },
            Some(Item::Axe | Item::Pickaxe) if wild_tool.is_some() => {
                let w = wild_tool.expect("wild");
                send(Cmd::Gather { spot: w.id, habitat: w.habitat, node: w.node });
            }
            Some(h) if h.edible() && !farm::on_farm(ahead) => {
                cmds.write(PlayerCommand(Cmd::Eat));
            }
            Some(h) if h.cat() == crate::game::items::Cat::Furniture => {
                // (outside, furniture stays in the hand)
            }
            Some(h) if !farm::on_farm(ahead) && (h.is_tool() || h.crop().is_some()) => {
                // (away from the farm a tool in the empty air does nothing)
            }
            Some(h @ (Item::Hoe | Item::WateringCan)) if game.tools.of(h) > 0 => {
                // (a better tool works on along the row the player faces)
                let d = if facing.x.abs() > facing.y.abs() { (facing.x.signum() as i32, 0) } else { (0, facing.y.signum() as i32) };
                send(Cmd::UseRow(ahead, d));
            }
            Some(_) => {
                send(Cmd::UseOn(ahead));
            }
            None => {}
        }
    }
    if controls.just_pressed(Btn::Y) {
        controls.consume(Btn::Y);
        if let Some(Near::House(crate::houseview::HouseNear::Furniture(c) | crate::houseview::HouseNear::Bed(c))) = near {
            cmds.write(PlayerCommand(Cmd::TurnFurniture(c)));
        } else if hand.is_some_and(|h| h.edible()) {
            cmds.write(PlayerCommand(Cmd::Eat));
        }
    }
}

/// The figure answers what happened: a swing, reaching down, eating; and holds the tool in the hand.
fn react(mut events: MessageReader<GameEvent>, game: Res<Game>, mut q: Query<(&mut AnimCtl, &mut Mover, &mut Held), With<Player>>) {
    let Ok((mut anim, mut mv, mut held)) = q.single_mut() else { return };
    held.item = game.in_hand().map(|s| s.item).filter(|i| i.is_tool());
    for GameEvent(e) in events.read() {
        match e {
            Ev::Swing(t) => {
                anim.trigger(match t {
                    Item::Scythe | Item::Sword => Anim::Slice,
                    Item::WateringCan => Anim::Use,
                    _ => Anim::Chop,
                });
                anim.rate = 1.6;
                mv.busy = SWING_SECS;
            }
            Ev::Hurt(_) => {
                anim.trigger(Anim::Hit);
                anim.rate = 1.4;
            }
            Ev::Planted(..) | Ev::Harvested(..) | Ev::Refilled | Ev::Gifted(..) => {
                anim.trigger(Anim::Interact);
                anim.rate = 1.8;
                mv.busy = REACH_SECS;
            }
            Ev::Ate(..) => {
                anim.trigger(Anim::Use);
                anim.rate = 1.2;
                mv.busy = 0.5;
            }
            Ev::LevelUp(..) => {
                anim.trigger(Anim::Cheer);
                anim.rate = 1.0;
            }
            _ => {}
        }
    }
}

fn place_cursor(game: Res<Game>, terrain: Res<Terrain>, q: Query<(&Transform, &Mover), With<Player>>, mut cur: Query<(&mut Transform, &mut Visibility), (With<TileCursor>, Without<Player>)>) {
    let Ok((tf, mv)) = q.single() else { return };
    let Ok((mut ctf, mut vis)) = cur.single_mut() else { return };
    let t = farm::tile_ahead(flat(tf.translation), mv.facing);
    let show = game.mine.floor == 0 && !game.inside && farm::on_farm(t) && game.in_hand().is_some_and(|s| s.item.is_tool() || s.item.crop().is_some() || s.item.cat() == crate::game::items::Cat::Machine || s.item == Item::Fertilizer);
    *vis = if show { Visibility::Inherited } else { Visibility::Hidden };
    if show {
        let c = farm::world_of(t);
        ctf.translation = Vec3::new(c.x, terrain.height(c.x, c.y) + 0.06, c.y);
    }
}

/// Back at the house in the morning.
pub fn wake_up(terrain: &Terrain, game: &Game, q: &mut Query<(&mut Transform, &mut Mover), With<Player>>) {
    if let Ok((mut tf, mut mv)) = q.single_mut() {
        let p = crate::houseview::wake_spot(game).unwrap_or(WAKE_POS);
        tf.translation = Vec3::new(p.x, ground_height(terrain, p.x, p.y), p.y);
        mv.facing = Vec2::Y;
        mv.vel = Vec2::ZERO;
    }
}

/// Which zone the player is in (for the light, music and the HUD).
fn track_zone(terrain: Res<Terrain>, q: Query<&Transform, With<Player>>, mut zone: ResMut<crate::world::CurrentZone>) {
    let Ok(tf) = q.single() else { return };
    let z = terrain.zone(tf.translation.x, tf.translation.z);
    if zone.0 != z {
        zone.0 = z;
    }
}

/// The player's systems (the session reads the commands they send after them).
#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub struct PlayerSet;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Prompt>()
            .init_resource::<Reach>()
            .add_systems(OnEnter(AppState::Playing), spawn_player)
            .add_systems(Update, (move_player.run_if(in_world), act.run_if(in_world), react, place_cursor, follow_camera, track_zone).chain().in_set(PlayerSet).run_if(in_state(AppState::Playing)));
    }
}

#[cfg(test)]
mod view_tests {
    use super::*;
    use crate::world::props::Crowns;

    /// Next to the well, looking across it, the camera looks down over its roof and keeps its distance; next to a
    /// tall house it may also come nearer; in the open nothing changes. The line is clear in every case.
    #[test]
    fn the_camera_looks_over_a_roof_before_it_comes_nearer() {
        let mut well = Crowns::default();
        well.add_house(Vec2::ZERO, 1.96, -2.0, 3.3);
        let focus = Vec3::new(0.0, 1.1, -1.8);
        // (yaw 0 looks from +z: the camera stands across the well)
        let (p, d) = clear_view(&well, focus, 0.0, 0.7, 13.0);
        assert!(p > 0.7 && p <= 1.35 && d == 13.0, "pitch {p}, dist {d}");
        assert!(well.first_block(focus, view_dir(0.0, p), d).is_none());
        // (looking away from it: unchanged)
        assert_eq!(clear_view(&well, focus, std::f32::consts::PI, 0.7, 13.0), (0.7, 13.0));
        // (a tall house right behind the hero: steeper and, where needed, nearer, but never inside it)
        let mut house = Crowns::default();
        house.add_house(Vec2::ZERO, 6.0, -2.0, 30.0);
        let focus = Vec3::new(0.0, 1.1, -7.0);
        let (p, d) = clear_view(&house, focus, 0.0, 0.7, 20.0);
        assert!(d < 20.0 || p > 0.7);
        assert!(house.first_block(focus, view_dir(0.0, p), d).is_none() || d == 3.0, "pitch {p}, dist {d}");
    }
}
