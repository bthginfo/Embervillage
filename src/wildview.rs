//! The wild places of the island, drawn near the player: things to pick, fallen logs, rocks and ore. Where they lie
//! is worked out from the island itself (the same for every game); what was taken the game remembers.

use crate::farmview::{obj_mesh_pub, FarmMats};
use crate::game::farm::Obj;
use crate::game::wild::{forage_item, Habitat, Node};
use crate::game::Game;
use crate::paint::flora::boulder;
use crate::player::Player;
use crate::session::GameEvent;
use crate::states::AppState;
use crate::util::*;
use crate::world::layout::*;
use crate::world::meshgen::*;
use crate::world::props::{excluded, prop_mesh, Colliders, PropKind};
use crate::world::terrain::Terrain;
use bevy::light::NotShadowCaster;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

/// The side of one cell of the grid the wild places are scattered on (m).
const CELL: f32 = 11.0;
/// How far round the player wild places are shown (m).
const SHOW_R: f32 = 70.0;
const CELLS_ACROSS: i32 = 400;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct WildSpot {
    pub id: u32,
    pub pos: Vec2,
    pub habitat: Habitat,
    pub node: Node,
}

pub fn habitat_of(z: ZoneId) -> Option<Habitat> {
    Some(match z {
        ZoneId::Meadow => Habitat::Meadow,
        ZoneId::Forest => Habitat::Forest,
        ZoneId::Autumn => Habitat::Autumn,
        ZoneId::Mountain => Habitat::Mountain,
        ZoneId::Lake => Habitat::Lake,
        ZoneId::Coast => Habitat::Coast,
        ZoneId::Moor => Habitat::Moor,
        ZoneId::Blossom => Habitat::Blossom,
        ZoneId::Frost => Habitat::Frost,
        ZoneId::Farm | ZoneId::Village | ZoneId::Under | ZoneId::Indoor => return None,
    })
}

/// The wild place in this cell of the grid, if there is one.
pub fn spot_in_cell(terrain: &Terrain, colliders: Option<&Colliders>, cx: i32, cz: i32) -> Option<WildSpot> {
    let h = hash2(cx, cz, 0x5EED);
    if h > 0.34 {
        return None;
    }
    let pos = Vec2::new((cx as f32 + 0.15 + hash2(cx, cz, 11) * 0.7) * CELL, (cz as f32 + 0.15 + hash2(cx, cz, 13) * 0.7) * CELL);
    if pos.length() > ISLAND_R + 40.0 || excluded(pos) || !terrain.walkable(pos.x, pos.y) || terrain.height(pos.x, pos.y) < WATER_Y + 0.2 {
        return None;
    }
    if colliders.is_some_and(|c| c.blocked(pos, 1.2)) {
        return None;
    }
    let habitat = habitat_of(terrain.zone(pos.x, pos.y))?;
    let k = hash2(cx, cz, 0x0DE) ;
    // (what stands here depends on the land: logs in woods, rock and ore up high, shells by the sea)
    let (log, rock, ore) = match habitat {
        Habitat::Forest | Habitat::Autumn => (0.30, 0.12, 0.0),
        Habitat::Mountain => (0.04, 0.42, 0.16),
        Habitat::Frost => (0.0, 0.40, 0.22),
        Habitat::Coast => (0.06, 0.18, 0.0),
        Habitat::Moor | Habitat::Lake => (0.12, 0.10, 0.0),
        Habitat::Meadow | Habitat::Blossom => (0.10, 0.14, 0.0),
    };
    let node = if k < log {
        Node::Log
    } else if k < log + rock {
        Node::Rock
    } else if k < log + rock + ore {
        Node::Ore
    } else {
        Node::Forage
    };
    let id = ((cx + CELLS_ACROSS / 2) as u32) * 1000 + (cz + CELLS_ACROSS / 2) as u32;
    Some(WildSpot { id, pos, habitat, node })
}

/// The wild places shown now, and which entity draws each.
#[derive(Resource, Default)]
pub struct WildShown {
    pub spots: HashMap<u32, (WildSpot, Entity, String)>,
    pub center: Option<Vec2>,
    pub day: u32,
}

#[derive(Component)]
struct WildThing;

fn key(game: &Game, s: &WildSpot) -> Option<String> {
    if !game.wild_there(s.id, s.habitat, s.node) {
        return None;
    }
    Some(match s.node {
        Node::Forage => format!("f{:?}", forage_item(s.habitat, game.season(), s.id, game.day)?),
        n => format!("{n:?}{}", s.id % 4),
    })
}

fn mesh_for(game: &Game, s: &WildSpot) -> (MeshBuf, u8) {
    let mut rng = Rng::new(s.id as u64);
    match s.node {
        Node::Forage => {
            let it = forage_item(s.habitat, game.season(), s.id, game.day).expect("forage");
            obj_mesh_pub(Obj::Forage(it), ((s.id % 1000) as i32, (s.id / 1000) as i32))
        }
        Node::Log => {
            let mb = prop_mesh(PropKind::Log, s.id % 6);
            (mb.transformed(Transform::from_scale(Vec3::splat(1.1))), 2)
        }
        Node::Rock => {
            let mut mb = MeshBuf::default();
            boulder(&mut mb, Vec3::new(0.0, 0.05, 0.0), 0.62 + rng.f() * 0.18, Vec3::new(0.42, 0.4, 0.37), &mut rng);
            (mb, 1)
        }
        Node::Ore => {
            let mut mb = MeshBuf::default();
            boulder(&mut mb, Vec3::new(0.0, 0.05, 0.0), 0.7, Vec3::new(0.3, 0.27, 0.27), &mut rng);
            let c = if s.habitat == Habitat::Frost { lin(0xd8dce8) } else { lin(0xd2763a) };
            for k in 0..5 {
                let a = k as f32 * 1.26 + rng.f();
                let p = Vec3::new(a.cos() * 0.52, 0.32 + rng.f() * 0.3, a.sin() * 0.52);
                mb.add_solid(&ico(0.1 + rng.f() * 0.05, 0), Transform::from_translation(p), c);
            }
            (mb, 0)
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn stream_wild(
    mut commands: Commands,
    game: Res<Game>,
    terrain: Res<Terrain>,
    colliders: Option<Res<Colliders>>,
    mats: Res<FarmMats>,
    mut shown: ResMut<WildShown>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut cache: Local<HashMap<String, Handle<Mesh>>>,
    player: Query<&Transform, With<Player>>,
) {
    let Ok(ptf) = player.single() else { return };
    let p = flat(ptf.translation);
    if p.x > UNDER_X - 400.0 {
        // (below the earth nothing wild of the surface is shown)
        if !shown.spots.is_empty() {
            for (_, (_, e, _)) in shown.spots.drain() {
                commands.entity(e).despawn();
            }
        }
        return;
    }
    let moved = shown.center.is_none_or(|c| c.distance(p) > 6.0);
    if !moved && !game.is_changed() {
        return;
    }
    if moved {
        shown.center = Some(p);
    }
    shown.day = game.day;
    let mut want: HashMap<u32, (WildSpot, String)> = HashMap::default();
    let r = (SHOW_R / CELL).ceil() as i32;
    let (cx0, cz0) = ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32);
    for dz in -r..=r {
        for dx in -r..=r {
            let Some(s) = spot_in_cell(&terrain, colliders.as_deref(), cx0 + dx, cz0 + dz) else { continue };
            if s.pos.distance(p) > SHOW_R {
                continue;
            }
            if let Some(k) = key(&game, &s) {
                want.insert(s.id, (s, k));
            }
        }
    }
    let gone: Vec<u32> = shown.spots.iter().filter(|(id, (_, _, k))| want.get(*id).is_none_or(|(_, kk)| kk != k)).map(|(id, _)| *id).collect();
    for id in gone {
        if let Some((_, e, _)) = shown.spots.remove(&id) {
            commands.entity(e).despawn();
        }
    }
    for (id, (s, k)) in want {
        if shown.spots.contains_key(&id) {
            continue;
        }
        let (mb, mat) = mesh_for(&game, &s);
        let mh = cache.entry(k.clone()).or_insert_with(|| meshes.add(mb.build())).clone();
        let y = terrain.height(s.pos.x, s.pos.y);
        let turn = hash2(id as i32, 3, 91) * std::f32::consts::TAU;
        let mat = match mat {
            1 => mats.rock.clone(),
            2 => mats.bark.clone(),
            _ => mats.plain.clone(),
        };
        let e = commands
            .spawn((Mesh3d(mh), MeshMaterial3d(mat), Transform::from_xyz(s.pos.x, y, s.pos.y).with_rotation(Quat::from_rotation_y(turn)), NotShadowCaster, WildThing, DespawnOnExit(AppState::Playing)))
            .id();
        shown.spots.insert(id, (s, e, k));
    }
}

/// The wild place nearest in front of the player, within reach.
pub fn wild_ahead(shown: &WildShown, pos: Vec2, facing: Vec2) -> Option<WildSpot> {
    let f = facing.normalize_or_zero();
    shown
        .spots
        .values()
        .map(|(s, _, _)| *s)
        .filter(|s| {
            let d = s.pos - pos;
            let reach = if s.node == Node::Forage { 1.7 } else { 2.1 };
            d.length() < reach && (d.length() < 0.8 || d.normalize().dot(f) > 0.3)
        })
        .min_by(|a, b| a.pos.distance(pos).total_cmp(&b.pos.distance(pos)))
}

/// A struck log or rock wobbles.
fn wobble_wild(mut commands: Commands, mut events: MessageReader<GameEvent>, shown: Res<WildShown>, q: Query<&Transform>) {
    for GameEvent(e) in events.read() {
        if let crate::game::Ev::WildHit { spot, broken: false } = e {
            if let Some((_, ent, _)) = shown.spots.get(spot) {
                if let Ok(tf) = q.get(*ent) {
                    commands.entity(*ent).insert(crate::farmview::Wobble { t: 0.0, base: tf.rotation });
                }
            }
        }
    }
}

fn reset(mut shown: ResMut<WildShown>) {
    *shown = WildShown::default();
}

pub struct WildViewPlugin;

impl Plugin for WildViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WildShown>()
            .add_systems(OnEnter(AppState::Playing), reset)
            .add_systems(Update, (stream_wild, wobble_wild).run_if(in_state(AppState::Playing)).before(crate::player::PlayerSet));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_have_their_own_ids() {
        let a = ((10 + CELLS_ACROSS / 2) as u32) * 1000 + (20 + CELLS_ACROSS / 2) as u32;
        let b = ((20 + CELLS_ACROSS / 2) as u32) * 1000 + (10 + CELLS_ACROSS / 2) as u32;
        assert_ne!(a, b);
        // (the island fits in the grid)
        assert!((ISLAND_R + 40.0) / CELL < (CELLS_ACROSS / 2) as f32);
    }
}
