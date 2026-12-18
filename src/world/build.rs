//! Everything about the world that can be worked out before it is shown, in the background while the game boots:
//! the land, where every tree and rock stands, the painted trees themselves, and the shadows they throw.

use super::layout::*;
use super::props::{self, ChunkProps, Colliders, TreeKind, TreeSpot};
use super::terrain::{self, Terrain};
use super::village;
use crate::paint::flora::*;
use crate::paint::shade::{Caster, ShadeMap};
use crate::settings::Quality;
use crate::util::Rng;
use crate::world::meshgen::MeshBuf;
use bevy::camera::primitives::Aabb;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

/// How finely trees are painted, and how far off each painting is drawn.
pub fn tree_detail(q: Quality) -> (Detail, Detail, f32, f32) {
    match q {
        Quality::Low => (Detail { leaf: 0.62, dens: 7.0, far: false }, Detail { leaf: 1.0, dens: 2.4, far: true }, 38.0, 170.0),
        Quality::Medium => (Detail { leaf: 0.46, dens: 12.0, far: false }, Detail { leaf: 0.82, dens: 3.4, far: true }, 58.0, 250.0),
        Quality::High => (Detail { leaf: 0.32, dens: 28.0, far: false }, Detail { leaf: 0.62, dens: 6.0, far: true }, 95.0, 380.0),
    }
}

fn grow(kind: TreeKind, variant: u32, det: Detail) -> Grown {
    let seed = 7_000 + kind as u64 * 101 + variant as u64 * 13;
    let mut r = Rng::new(seed ^ 0xA5A5);
    match kind {
        TreeKind::Green => round_tree(seed, r.range(8.5, 11.0), r.range(3.6, 4.6), &pal_green(), r.range(-0.6, 0.6), det, 0x8f5a3c),
        TreeKind::Warm => round_tree(seed, r.range(8.0, 10.0), r.range(3.4, 4.3), &pal_warm(), r.range(-0.6, 0.6), det, 0x8f5a3c),
        TreeKind::Forest => round_tree(seed, r.range(9.5, 12.5), r.range(3.8, 4.8), &pal_forest(), r.range(-0.5, 0.5), det, 0x5a4a44),
        TreeKind::Autumn => round_tree(seed, r.range(7.5, 9.5), r.range(3.2, 4.0), &pal_autumn(), r.range(-0.7, 0.7), det, 0x5a3a2a),
        TreeKind::Pine => pine(seed, r.range(11.0, 16.0), &pal_pine(), det),
        TreeKind::SnowPine => pine(seed, r.range(10.0, 15.0), &pal_snow_pine(), det),
        TreeKind::BushGreen => bush(seed, r.range(0.8, 1.2), &pal_green(), det),
        TreeKind::BushWarm => bush(seed, r.range(0.8, 1.2), &pal_warm(), det),
        TreeKind::Dead => dead_tree(seed, r.range(5.0, 8.0), 0x2a2220, true),
        TreeKind::Birch => round_tree(seed, r.range(9.5, 12.5), r.range(2.5, 3.2), &pal_birch(), r.range(-0.5, 0.5), det, 0xe8e2d6),
        TreeKind::Blossom => round_tree(seed, r.range(6.5, 8.0), r.range(3.0, 3.7), &pal_blossom(), r.range(-0.8, 0.8), det, 0x5a4038),
        TreeKind::Red => round_tree(seed, r.range(8.0, 10.5), r.range(3.4, 4.2), &pal_red(), r.range(-0.6, 0.6), det, 0x4a3430),
        TreeKind::Willow => willow(seed, r.range(8.0, 10.0), r.range(3.6, 4.6), &pal_willow(), det),
        TreeKind::Thorn => umbrella_tree(seed, r.range(6.5, 8.5), r.range(4.2, 5.4), &pal_thorn(), det, 0x6a5440),
        TreeKind::Giant => round_tree(seed, r.range(14.0, 18.0), r.range(5.2, 6.4), &pal_jungle(), r.range(-0.8, 0.8), det, 0x4a4238),
        TreeKind::Bleached => dead_tree(seed, r.range(4.5, 7.5), 0x9a9486, false),
        TreeKind::BushBlossom => bush(seed, r.range(0.8, 1.25), &pal_blossom(), det),
    }
}

/// One painted tree, near and far, as plain data (it becomes meshes on the main thread).
pub struct ProtoData {
    pub near: Dabs,
    pub far: Dabs,
    pub wood: MeshBuf,
    pub crown: Vec3,
    pub crown_r: f32,
    pub height: f32,
}

/// One painted tree, ready to be drawn many times.
pub struct Proto {
    pub near: Option<(Handle<Mesh>, Aabb)>,
    pub far: Option<(Handle<Mesh>, Aabb)>,
    pub wood: Option<Handle<Mesh>>,
    pub crown: Vec3,
    pub crown_r: f32,
    pub height: f32,
}

/// What the background job hands over.
pub struct WorldBuild {
    pub terrain: Terrain,
    pub chunks: Vec<ChunkProps>,
    pub trees: Vec<TreeSpot>,
    pub colliders: Colliders,
    pub protos: HashMap<(TreeKind, u32), ProtoData>,
    pub shade: ShadeMap,
}

/// Where everything grows, and the painted trees, ready on the main thread.
#[derive(Resource)]
pub struct Flora {
    pub chunks: Vec<ChunkProps>,
    pub trees: Vec<TreeSpot>,
    pub colliders: Colliders,
    pub protos: HashMap<(TreeKind, u32), Proto>,
}

pub fn build_world(quality: Quality) -> WorldBuild {
    let terrain = terrain::generate();
    let density = match quality {
        Quality::Low => 0.7,
        Quality::Medium => 0.88,
        Quality::High => 1.0,
    };
    let mut colliders = Colliders::default();
    let (chunks, trees) = props::generate(&terrain, &mut colliders, density);
    let (near_det, far_det, _, _) = tree_detail(quality);
    let mut protos = HashMap::new();
    for kind in TreeKind::ALL {
        for v in 0..kind.variants() {
            let near = grow(kind, v, near_det);
            let far = grow(kind, v, far_det);
            protos.insert((kind, v), ProtoData { crown: near.crown, crown_r: near.crown_r, height: near.height, near: near.dabs, far: far.dabs, wood: near.wood });
        }
    }
    // the shadows of the trees and the houses
    let mut shade = ShadeMap::new();
    for t in &trees {
        let Some(p) = protos.get(&(t.kind, t.variant)) else { continue };
        let at = Vec2::new(t.pos.x, t.pos.z);
        let s = t.scale;
        let cr = p.crown_r * s;
        if t.kind.is_bush() {
            shade.cast(&Caster::Crown { at, r: cr * 0.9, up: p.crown.y * s, density: 0.55 });
        } else if t.kind.is_pine() {
            for (k, f) in [(0.32, 0.85), (0.52, 0.62), (0.72, 0.38)] {
                shade.cast(&Caster::Crown { at, r: cr * f, up: p.height * s * k, density: 0.72 });
            }
            shade.cast(&Caster::Stem { at, r: 0.3 * s, h: p.height * s * 0.9 });
        } else if t.kind.is_dead() {
            shade.cast(&Caster::Stem { at, r: 0.22 * s, h: p.height * s });
            shade.cast(&Caster::Crown { at, r: 1.6 * s, up: p.height * s * 0.75, density: 0.25 });
        } else {
            shade.cast(&Caster::Crown { at: at + Vec2::new(p.crown.x, p.crown.z) * s, r: cr * 0.82, up: p.crown.y * s, density: 0.78 });
            shade.cast(&Caster::Stem { at, r: 0.3 * s, h: p.crown.y * s * 0.7 });
        }
    }
    for b in village::buildings() {
        if b.radius >= 2.0 {
            shade.cast(&Caster::Block { at: b.pos, r: b.radius * 0.92, h: b.radius * 1.9 });
        } else {
            shade.cast(&Caster::Stem { at: b.pos, r: b.radius * 0.7, h: b.radius * 2.4 });
        }
    }
    let _ = WORLD_HALF;
    WorldBuild { terrain, chunks, trees, colliders, protos, shade }
}

/// Make meshes of the painted trees.
pub fn upload_protos(protos: HashMap<(TreeKind, u32), ProtoData>, meshes: &mut Assets<Mesh>) -> HashMap<(TreeKind, u32), Proto> {
    let mut out = HashMap::new();
    for (k, p) in protos {
        let mk = |g: Dabs, meshes: &mut Assets<Mesh>| if g.count() == 0 { None } else { let a = g.aabb(); Some((meshes.add(g.build()), a)) };
        let wood = if p.wood.is_empty() { None } else { Some(meshes.add(p.wood.build())) };
        out.insert(k, Proto { near: mk(p.near, meshes), far: mk(p.far, meshes), wood, crown: p.crown, crown_r: p.crown_r, height: p.height });
    }
    out
}
