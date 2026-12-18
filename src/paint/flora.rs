//! What grows: tiles of grass blades and flowers, and trees, pines and bushes made of touches of a brush.
//!
//! The way a crown is made (boughs of leaves, each touch knowing which way out of the crown it faces) and the
//! shapes of trees and pines are ported from Small Magic by Patch (src/meadow/world.js, MIT licence, version 2.2.1).

use super::{sun_dir, ATTR_DAB, ATTR_DAB_SIZE, ATTR_SEED};
use crate::util::Rng;
use crate::world::meshgen::MeshBuf;
use bevy::asset::RenderAssetUsages;
use bevy::camera::primitives::Aabb;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use std::f32::consts::TAU;

// ------------------------------------------------------------------------------------------------ grass

/// One layer of grass: `count` blades in a square tile, each of `segs` pieces.
pub fn grass_mesh(count: usize, segs: usize, seed: u64) -> Mesh {
    let mut rng = Rng::new(seed);
    let per = segs * 2 + 1;
    let mut pos = Vec::with_capacity(count * per);
    let mut seeds = Vec::with_capacity(count * per);
    let mut idx: Vec<u32> = Vec::with_capacity(count * (segs * 2 - 1) * 3);
    for _ in 0..count {
        let s = [rng.f(), rng.f(), rng.f(), rng.f()];
        let base = pos.len() as u32;
        for j in 0..segs {
            let t = j as f32 / segs as f32;
            pos.push([-1.0, t, 0.0]);
            pos.push([1.0, t, 0.0]);
            seeds.push(s);
            seeds.push(s);
        }
        pos.push([0.0, 1.0, 0.0]);
        seeds.push(s);
        for j in 0..segs - 1 {
            let a = base + j as u32 * 2;
            idx.extend_from_slice(&[a, a + 1, a + 2, a + 1, a + 3, a + 2]);
        }
        let a = base + (segs as u32 - 1) * 2;
        idx.extend_from_slice(&[a, a + 1, a + 2]);
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(ATTR_SEED, seeds)
        .with_inserted_indices(Indices::U32(idx))
}

/// Flowers: for each, a stem (three corners at its foot, middle and top, z = 0) and a head (four corners, z = 1).
pub fn flower_mesh(count: usize, seed: u64) -> Mesh {
    let mut rng = Rng::new(seed);
    let mut pos = Vec::with_capacity(count * 9);
    let mut seeds = Vec::with_capacity(count * 9);
    let mut idx: Vec<u32> = Vec::with_capacity(count * 15);
    for _ in 0..count {
        let s = [rng.f(), rng.f(), rng.f(), rng.f()];
        let b = pos.len() as u32;
        for p in [[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [-1.0, 0.5, 0.0], [1.0, 0.5, 0.0], [0.0, 1.0, 0.0]] {
            pos.push(p);
            seeds.push(s);
        }
        idx.extend_from_slice(&[b, b + 1, b + 2, b + 1, b + 3, b + 2, b + 2, b + 3, b + 4]);
        let h = pos.len() as u32;
        for p in [[-1.0, -1.0, 1.0], [1.0, -1.0, 1.0], [1.0, 1.0, 1.0], [-1.0, 1.0, 1.0]] {
            pos.push(p);
            seeds.push(s);
        }
        idx.extend_from_slice(&[h, h + 1, h + 2, h, h + 2, h + 3]);
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(ATTR_SEED, seeds)
        .with_inserted_indices(Indices::U32(idx))
}

// ------------------------------------------------------------------------------------------------ dabs

/// Touches of a brush, collected into one mesh (four corners each).
#[derive(Default)]
pub struct Dabs {
    pos: Vec<[f32; 3]>,
    nrm: Vec<[f32; 3]>,
    corner: Vec<[f32; 2]>,
    col: Vec<[f32; 4]>,
    dab: Vec<[f32; 4]>,
    size: Vec<[f32; 2]>,
    idx: Vec<u32>,
    min: Vec3,
    max: Vec3,
}

pub struct Touch {
    pub w: f32,
    pub h: f32,
    pub turn: f32,
    pub seed: f32,
    /// 0 leaves, 1 a spray of needles, 2 a soft mass
    pub kind: f32,
    pub colour: Vec3,
    /// which way out of its crown it faces
    pub normal: Vec3,
    /// 0 deep inside the crown to 1 at its surface
    pub inner: f32,
    pub sway: f32,
}

impl Dabs {
    pub fn count(&self) -> usize {
        self.pos.len() / 4
    }

    pub fn add(&mut self, p: Vec3, t: Touch) {
        if self.pos.is_empty() {
            self.min = p;
            self.max = p;
        }
        let r = t.w.max(t.h);
        self.min = self.min.min(p - Vec3::splat(r));
        self.max = self.max.max(p + Vec3::splat(r));
        let b = self.pos.len() as u32;
        for c in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
            self.pos.push(p.to_array());
            self.nrm.push(t.normal.normalize_or_zero().to_array());
            self.corner.push(c);
            self.col.push([t.colour.x, t.colour.y, t.colour.z, t.inner]);
            self.dab.push([t.turn, t.seed.min(0.999), t.kind, t.sway]);
            self.size.push([t.w, t.h]);
        }
        self.idx.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
    }

    pub fn aabb(&self) -> Aabb {
        Aabb::from_min_max(self.min - Vec3::splat(0.5), self.max + Vec3::splat(0.5))
    }

    pub fn build(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.nrm)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.corner)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.col)
            .with_inserted_attribute(ATTR_DAB, self.dab)
            .with_inserted_attribute(ATTR_DAB_SIZE, self.size)
            .with_inserted_indices(Indices::U32(self.idx))
    }
}

/// A ramp of five greens, dark to light, and the odd touch of gold.
#[derive(Clone, Copy)]
pub struct Pal {
    pub ramp: [Vec3; 5],
    pub gold: Option<Vec3>,
}

fn c(hex: u32) -> Vec3 {
    let l = crate::util::lin_hex(hex);
    Vec3::new(l.red, l.green, l.blue)
}

pub fn pal_green() -> Pal {
    Pal { ramp: [c(0x0f4a3a), c(0x1f7a3c), c(0x4fa83a), c(0x9fd040), c(0xe2e85a)], gold: Some(c(0xf4d84a)) }
}
pub fn pal_warm() -> Pal {
    Pal { ramp: [c(0x1f5236), c(0x3c8a3a), c(0x84b838), c(0xcfd844), c(0xf6ec6a)], gold: Some(c(0xffd24a)) }
}
pub fn pal_pine() -> Pal {
    Pal { ramp: [c(0x062a30), c(0x0d4038), c(0x1b5c40), c(0x3c8448), c(0x86b050)], gold: None }
}
/// The old forest: deep, blue-green, with violet in its shadows.
pub fn pal_forest() -> Pal {
    Pal { ramp: [c(0x14283e), c(0x1a5a4a), c(0x2f8a4a), c(0x6ab848), c(0xb8dc5a)], gold: Some(c(0xc8a0f0)) }
}
/// Autumn trees at the edge of the ash.
pub fn pal_autumn() -> Pal {
    Pal { ramp: [c(0x4a2418), c(0x8a3a1c), c(0xc86a24), c(0xe8a838), c(0xf8d860)], gold: Some(c(0xffe080)) }
}
/// Pines under snow: the lightest greens are rime.
pub fn pal_snow_pine() -> Pal {
    Pal { ramp: [c(0x0a2a38), c(0x174a48), c(0x3a7a6a), c(0xb8d4d8), c(0xf4f8ff)], gold: None }
}

/// Birches: a light, yellow-green, airy leaf.
pub fn pal_birch() -> Pal {
    Pal { ramp: [c(0x2a5a34), c(0x4f9a3e), c(0x8cc446), c(0xc8e060), c(0xf0f08a)], gold: Some(c(0xfff0a0)) }
}
/// A tree in blossom: its shadows rose, its lights nearly white, a few young leaves between.
pub fn pal_blossom() -> Pal {
    Pal { ramp: [c(0x7a3a5a), c(0xc86a96), c(0xf09ac0), c(0xffc8dc), c(0xfff0f4)], gold: Some(c(0x9fd060)) }
}
/// A maple gone red.
pub fn pal_red() -> Pal {
    Pal { ramp: [c(0x3e1420), c(0x8a1e24), c(0xc8382a), c(0xee6a34), c(0xffa850)], gold: Some(c(0xffd060)) }
}
/// Willows: grey-green and silvery where the light is on them.
pub fn pal_willow() -> Pal {
    Pal { ramp: [c(0x1e3e34), c(0x3e6e46), c(0x74a050), c(0xb0c868), c(0xdce29a)], gold: None }
}
/// The thorn trees of the steppe: dusty olive, sunburnt at the top.
pub fn pal_thorn() -> Pal {
    Pal { ramp: [c(0x2e3e24), c(0x55682c), c(0x88923a), c(0xbcb650), c(0xe6d878)], gold: Some(c(0xf0c860)) }
}
/// The giants of the jungle: a wet, deep emerald with hard yellow lights.
pub fn pal_jungle() -> Pal {
    Pal { ramp: [c(0x06302e), c(0x0e5a3a), c(0x1f8a3e), c(0x62c040), c(0xd4ee58)], gold: Some(c(0xff8ab0)) }
}

fn ramp(p: &Pal, t: f32) -> Vec3 {
    let t = t.clamp(0.0, 0.999) * 4.0;
    let i = t.floor() as usize;
    p.ramp[i].lerp(p.ramp[i + 1], t - i as f32)
}

/// How finely a crown is painted.
#[derive(Clone, Copy)]
pub struct Detail {
    /// half the width of a touch of leaves
    pub leaf: f32,
    /// touches per square metre of a bough's surface
    pub dens: f32,
    /// a far tree: fewer boughs, and no wood
    pub far: bool,
}

/// A bough of leaves: a dark mass, and touches of leaves all over it and loosely round its edge.
fn clump(d: &mut Dabs, rng: &mut Rng, c0: Vec3, r: f32, pal: &Pal, mid: Vec3, det: Detail, squash: f32, sway: f32) {
    let sun = sun_dir();
    let n0 = (c0 - mid).normalize_or_zero();
    d.add(
        c0 - Vec3::Y * r * 0.08,
        Touch {
            w: r * if det.far { 0.86 } else { 0.66 },
            h: r * if det.far { 0.8 } else { 0.6 } * squash,
            turn: rng.f() * TAU,
            seed: rng.f(),
            kind: 2.0,
            colour: ramp(pal, if det.far { 0.12 } else { 0.2 } + 0.1 * rng.f()),
            normal: n0,
            inner: 0.35,
            sway,
        },
    );
    let n = (det.dens * r * r).round() as usize;
    let total = (n as f32 * 1.3) as usize;
    for i in 0..total {
        let edge = i >= n;
        let u = rng.f() * 2.0 - 1.0;
        let a = rng.f() * TAU;
        let s = (1.0 - u * u).max(0.0).sqrt();
        let k = if edge { 0.95 + 0.32 * rng.f() } else { 0.4 + 0.6 * rng.f().cbrt() };
        let p = c0 + Vec3::new(a.cos() * s * r * k, u * r * squash * k, a.sin() * s * r * k);
        // (which way out of the crown it faces: half from the bough it is on, half from the whole tree)
        let nrm = (Vec3::new(a.cos() * s, u, a.sin() * s) * 0.55 + (p - mid).normalize_or_zero() * 0.75).normalize_or_zero();
        // (its own green: lighter the more it faces the sky and the sun, with a little chance in it)
        let tone = 0.2 + 0.5 * (nrm.dot(sun) * 0.5 + 0.5) + 0.22 * (nrm.y * 0.5 + 0.5) + 0.2 * (rng.f() - 0.5) + if edge { 0.05 } else { 0.0 };
        let mut col = ramp(pal, tone);
        if let Some(g) = pal.gold {
            if tone > 0.7 && rng.f() < 0.12 {
                col = col.lerp(g, 0.5);
            }
        }
        let j = 1.0 + (rng.f() - 0.5) * 0.08;
        col = Vec3::new(col.x * (j + (rng.f() - 0.5) * 0.04), col.y * j, col.z * (j + (rng.f() - 0.5) * 0.04));
        let w = det.leaf * (0.75 + 0.6 * rng.f()) * if edge { 0.8 } else { 1.0 };
        d.add(p, Touch { w, h: w, turn: rng.f() * TAU, seed: rng.f(), kind: 0.0, colour: col, normal: nrm, inner: if edge { 1.0 } else { 0.45 + 0.55 * k.min(1.0) }, sway });
    }
}

// ------------------------------------------------------------------------------------------------ wood

fn catmull(pts: &[Vec3], t: f32) -> Vec3 {
    let n = pts.len() - 1;
    let f = (t.clamp(0.0, 1.0) * n as f32).min(n as f32 - 1e-4);
    let i = f.floor() as usize;
    let u = f - i as f32;
    let p0 = pts[i.saturating_sub(1)];
    let p1 = pts[i];
    let p2 = pts[(i + 1).min(n)];
    let p3 = pts[(i + 2).min(n)];
    let u2 = u * u;
    let u3 = u2 * u;
    0.5 * ((2.0 * p1) + (-p0 + p2) * u + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * u2 + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * u3)
}

/// A tube along a smooth line through `pts`, `radius(t)` thick, `around` sides, a ring every `every` metres.
pub fn tube(mb: &mut MeshBuf, pts: &[Vec3], radius: impl Fn(f32) -> f32, around: usize, every: f32, colour: Vec3, rng: &mut Rng, lumpy: f32) {
    let mut len = 0.0;
    for w in pts.windows(2) {
        len += w[0].distance(w[1]);
    }
    let rings = ((len / every).ceil() as usize).max(2);
    let base = mb.pos.len() as u32;
    let mut prev_side = Vec3::X;
    let phase = rng.f() * 10.0;
    for r in 0..=rings {
        let t = r as f32 / rings as f32;
        let p = catmull(pts, t);
        let ahead = (catmull(pts, (t + 0.01).min(1.0)) - catmull(pts, (t - 0.01).max(0.0))).normalize_or(Vec3::Y);
        let side = (prev_side - ahead * prev_side.dot(ahead)).normalize_or(ahead.any_orthonormal_vector());
        prev_side = side;
        let up = ahead.cross(side);
        let rad = radius(t);
        for a in 0..around {
            let ang = a as f32 / around as f32 * TAU;
            let k = 1.0 + lumpy * ((ang * 3.0 + phase).sin() * 0.5 + (ang * 5.0 + t * 9.0 + phase).sin() * 0.3);
            let dir = side * ang.cos() + up * ang.sin();
            mb.pos.push((p + dir * rad * k).to_array());
            mb.nrm.push(dir.to_array());
            let shade = 0.9 + 0.2 * rng.f();
            mb.col.push([colour.x * shade, colour.y * shade, colour.z * shade, 1.0]);
        }
    }
    let ar = around as u32;
    for r in 0..rings as u32 {
        for a in 0..ar {
            let i0 = base + r * ar + a;
            let i1 = base + r * ar + (a + 1) % ar;
            let j0 = i0 + ar;
            let j1 = i1 + ar;
            mb.idx.extend_from_slice(&[i0, j0, i1, i1, j0, j1]);
        }
    }
}

/// A lump of rock: a ball with flats on it, kneaded.
pub fn boulder(mb: &mut MeshBuf, at: Vec3, s: f32, colour: Vec3, rng: &mut Rng) {
    let m = Sphere::new(1.0).mesh().ico(2).unwrap();
    let sx = s * (0.9 + 0.4 * rng.f());
    let sy = s * (0.6 + 0.25 * rng.f());
    let sz = s * (0.8 + 0.35 * rng.f());
    let seed = rng.next_u32();
    let yaw = rng.f() * TAU;
    let rot = Quat::from_rotation_y(yaw);
    let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) = m.attribute(Mesh::ATTRIBUTE_POSITION) else { return };
    let base = mb.pos.len() as u32;
    for v in p {
        let d = Vec3::from(*v);
        let n = crate::util::value_noise(d.x * 1.7 + d.z * 0.7, d.y * 1.7 + d.z * 1.3, seed) * 0.5
            + crate::util::value_noise(d.x * 3.9, d.z * 3.9 + d.y * 2.0, seed + 7) * 0.25;
        // (a few flats: the lump is cut where it bulges)
        let k = (0.82 + n * 0.4).min(1.02);
        let q = Vec3::new(d.x * sx, (d.y * sy).max(-sy * 0.45), d.z * sz) * k;
        mb.pos.push((at + rot * q).to_array());
        mb.nrm.push((rot * Vec3::new(d.x / sx, d.y / sy, d.z / sz)).normalize().to_array());
        mb.col.push([colour.x, colour.y, colour.z, 1.0]);
    }
    if let Some(bevy::mesh::Indices::U32(ix)) = m.indices() {
        mb.idx.extend(ix.iter().map(|i| i + base));
    } else if let Some(bevy::mesh::Indices::U16(ix)) = m.indices() {
        mb.idx.extend(ix.iter().map(|i| *i as u32 + base));
    }
}

// ------------------------------------------------------------------------------------------------ trees

/// A tree made: its touches of leaves, its wood, and where its crown is (for the camera, and for its shadow).
pub struct Grown {
    pub dabs: Dabs,
    pub wood: MeshBuf,
    pub crown: Vec3,
    pub crown_r: f32,
    pub height: f32,
}

const BARK: u32 = 0x8f5a3c;
const PINE_BARK: u32 = 0x6a4030;

/// A round tree: a trunk that forks, boughs out to its crown, and the crown a dome of boughs of leaves. (Its shape
/// comes from one stream of chance and its touches from another, so that the near and the far painting of the same
/// tree have the same boughs in the same places.)
pub fn round_tree(seed: u64, h: f32, spread: f32, pal: &Pal, lean: f32, det: Detail, bark: u32) -> Grown {
    let mut rs = Rng::new(seed);
    let mut rl = Rng::new(seed ^ 0x9E37_79B9_7F4A_7C15);
    let mut d = Dabs::default();
    let mut wood = MeshBuf::default();
    let y0 = -0.25;
    let r0 = 0.1 + h * 0.034;
    let fork = Vec3::new(lean * 0.4 + (rs.f() - 0.5) * 0.4, y0 + h * 0.42, (rs.f() - 0.5) * 0.4);
    let top = Vec3::new(lean, y0 + h * 0.66, (rs.f() - 0.5) * 0.5);
    let mid = Vec3::new(lean, y0 + h * 0.66, 0.0);
    let bark_c = c(bark);
    let lower = Vec3::new(lean * 0.1 + (rs.f() - 0.5) * 0.3, y0 + h * 0.2, (rs.f() - 0.5) * 0.3);
    if !det.far {
        let pts = [Vec3::new(0.0, y0, 0.0), lower, fork, top];
        tube(&mut wood, &pts, |t| r0 * (1.3 - 0.95 * t) * (1.0 + 0.9 * (0.1 - t).max(0.0) / 0.1), 9, 0.45, bark_c, &mut rl, 0.06);
    } else {
        // (far off, the trunk is a few dark touches)
        for k in 0..3 {
            let t = k as f32 / 3.0;
            let p = Vec3::new(lean * t * 0.5, y0 + h * (0.1 + t * 0.4), 0.0);
            d.add(p, Touch { w: r0 * 1.6, h: h * 0.14, turn: 0.0, seed: rl.f(), kind: 2.0, colour: bark_c * 0.55, normal: Vec3::new(0.3, 0.2, 0.9), inner: 0.5, sway: 0.0 });
        }
    }
    clump(&mut d, &mut rl, top + Vec3::Y * spread * 0.55, spread * 0.52, pal, mid, det, 0.8, 0.6);
    for _ in 0..3 {
        let p = top + Vec3::new((rs.f() - 0.5) * spread * 0.9, spread * (0.5 + 0.3 * rs.f()), (rs.f() - 0.5) * spread * 0.9);
        if !det.far {
            clump(&mut d, &mut rl, p, spread * 0.36, pal, mid, det, 0.8, 0.6);
        }
    }
    let boughs = 7;
    for i in 0..boughs {
        let a = i as f32 / boughs as f32 * TAU + rs.f() * 0.6;
        let out = spread * (0.62 + 0.22 * rs.f());
        let end = Vec3::new(mid.x + a.cos() * out, mid.y + (rs.f() - 0.25) * spread * 0.4, mid.z + a.sin() * out);
        let from = fork.lerp(top, rs.f() * 0.7);
        let r1 = spread * (0.4 + 0.12 * rs.f());
        let p2 = Vec3::new(end.x + (rs.f() - 0.5) * spread * 0.5, end.y + spread * (0.22 + 0.2 * rs.f()), end.z + (rs.f() - 0.5) * spread * 0.5);
        let r2 = spread * (0.3 + 0.1 * rs.f());
        if !det.far {
            let midp = from.lerp(end, 0.55) + Vec3::Y * 0.2 * out;
            tube(&mut wood, &[from, midp, end], |t| r0 * (0.42 - 0.34 * t), 6, 0.6, bark_c, &mut rl, 0.0);
        }
        clump(&mut d, &mut rl, end, r1 * if det.far { 1.12 } else { 1.0 }, pal, mid, det, 0.8, 0.6);
        if !det.far {
            clump(&mut d, &mut rl, p2, r2, pal, mid, det, 0.8, 0.6);
        }
    }
    for k in 0..4 {
        let p = Vec3::new(mid.x + (rs.f() - 0.5) * spread * 0.9, mid.y + spread * (0.3 + 0.3 * rs.f()), mid.z + (rs.f() - 0.5) * spread * 0.9);
        let r = spread * (0.34 + 0.1 * rs.f());
        if !det.far || k < 2 {
            clump(&mut d, &mut rl, p, r, pal, mid, det, 0.8, 0.6);
        }
    }
    Grown { dabs: d, wood, crown: mid + Vec3::Y * spread * 0.3, crown_r: spread * 1.05, height: h }
}

/// A pine: a tall dark stem, tiers of boughs that droop and lift at their ends, bare stubs low down.
pub fn pine(seed: u64, h: f32, pal: &Pal, det: Detail) -> Grown {
    let mut rng = Rng::new(seed);
    let mut d = Dabs::default();
    let mut wood = MeshBuf::default();
    let y0 = -0.25;
    let r0 = 0.16 + h * 0.016;
    let bark_c = c(PINE_BARK);
    let pts = [Vec3::new(0.0, y0, 0.0), Vec3::new((rng.f() - 0.5) * 0.3, y0 + h * 0.5, (rng.f() - 0.5) * 0.3), Vec3::new(0.0, y0 + h * 0.98, 0.0)];
    if !det.far {
        tube(&mut wood, &pts, |t| r0 * (1.25 - 1.1 * t) * (1.0 + 0.7 * (0.08 - t).max(0.0) / 0.08), 8, 0.6, bark_c, &mut rng, 0.04);
        // the stubs of boughs it has lost
        for _ in 0..5 {
            let a = rng.f() * TAU;
            let y = y0 + h * (0.1 + 0.2 * rng.f());
            let l = 0.5 + 0.9 * rng.f();
            tube(&mut wood, &[Vec3::new(0.0, y, 0.0), Vec3::new(a.cos() * l, y + 0.15 * l, a.sin() * l)], |t| 0.06 - 0.045 * t, 4, 0.5, c(0x4a2c26), &mut rng, 0.0);
        }
    } else {
        for k in 0..2 {
            let t = k as f32 / 2.0;
            d.add(Vec3::new(0.0, y0 + h * (0.08 + t * 0.14), 0.0), Touch { w: r0 * 1.5, h: h * 0.1, turn: 0.0, seed: rng.f(), kind: 2.0, colour: bark_c * 0.5, normal: Vec3::new(0.3, 0.2, 0.9), inner: 0.5, sway: 0.0 });
        }
    }
    let sun = sun_dir();
    let tiers = (h * if det.far { 0.6 } else { 0.95 }).round().max(4.0) as usize;
    let from = 0.2;
    let step_len = if det.far { 0.9 } else { (0.27 / det.dens.max(1.0) * 40.0).clamp(0.27, 0.8) };
    for k in 0..tiers {
        let t = k as f32 / (tiers - 1) as f32;
        let y = y0 + h * (from + (1.0 - from) * t);
        let reach = (1.0 - t).powf(0.85) * h * 0.3 + 0.5;
        let arms = if det.far { 5 } else { 7 + (rng.f() * 2.0) as usize };
        for j in 0..arms {
            let a = j as f32 / arms as f32 * TAU + k as f32 * 0.9 + rng.f() * 0.5;
            let dx = a.cos();
            let dz = a.sin();
            let len = reach * (0.75 + 0.4 * rng.f());
            let steps = ((len / step_len).round() as usize).max(3);
            for s in 1..=steps {
                let u = s as f32 / steps as f32;
                let out = len * u;
                let droop = -len * 0.34 * (u * 2.4).sin() + len * 0.1 * u * u;
                let nrm = Vec3::new(dx * 0.6, 0.75, dz * 0.6).normalize();
                let col = ramp(pal, (0.25 + 0.55 * u + 0.25 * (rng.f() - 0.5)) * (0.7 + 0.3 * (nrm.dot(sun) * 0.5 + 0.5)));
                let w = (if det.far { 1.0 } else { 0.44 * (step_len / 0.27).sqrt() }) * (1.05 - 0.4 * u) * (0.85 + 0.3 * rng.f());
                // (the bough itself, under its needles: a dark flat mass, so that a pine is a solid thing and not a haze of lines)
                if s % 2 == 1 || det.far {
                    let body = pal.ramp[0].lerp(pal.ramp[1], 0.3 + 0.5 * u);
                    d.add(
                        Vec3::new(dx * out * 0.96, y + droop - 0.1, dz * out * 0.96),
                        Touch { w: w * 1.15, h: w * 0.42, turn: (rng.f() - 0.5) * 0.3, seed: rng.f(), kind: 2.0, colour: body, normal: nrm, inner: 0.4 + 0.5 * u, sway: 0.3 + 0.5 * u },
                    );
                }
                d.add(
                    Vec3::new(dx * out + (rng.f() - 0.5) * 0.15, y + droop + (rng.f() - 0.5) * 0.1, dz * out + (rng.f() - 0.5) * 0.15),
                    Touch { w, h: w * 1.05, turn: (rng.f() - 0.5) * 0.7, seed: rng.f(), kind: 1.0, colour: col, normal: nrm, inner: 0.45 + 0.55 * u, sway: 0.3 + 0.5 * u },
                );
            }
        }
    }
    Grown { dabs: d, wood, crown: Vec3::new(0.0, y0 + h * 0.5, 0.0), crown_r: h * 0.3 + 0.5, height: h }
}

/// A bush: a low heap of leaves.
pub fn bush(seed: u64, r: f32, pal: &Pal, det: Detail) -> Grown {
    let mut rng = Rng::new(seed);
    let mut d = Dabs::default();
    let mid = Vec3::new(0.0, r * 0.3, 0.0);
    let det = Detail { leaf: det.leaf * 0.55, dens: det.dens * 2.2, far: det.far };
    clump(&mut d, &mut rng, Vec3::new(0.0, r * 0.5, 0.0), r, pal, mid, det, 0.7, 0.4);
    for _ in 0..2 {
        let p = Vec3::new((rng.f() - 0.5) * r * 1.5, r * 0.34, (rng.f() - 0.5) * r * 1.5);
        clump(&mut d, &mut rng, p, r * 0.62, pal, mid, det, 0.7, 0.4);
    }
    Grown { dabs: d, wood: MeshBuf::default(), crown: mid, crown_r: r * 1.3, height: r }
}

/// A tree whose crown is a flat roof (the thorn trees of the steppe): a stem that leans and forks, boughs spreading
/// wide to one level, and the leaves lying on them in low broad cushions.
pub fn umbrella_tree(seed: u64, h: f32, spread: f32, pal: &Pal, det: Detail, bark: u32) -> Grown {
    let mut rs = Rng::new(seed);
    let mut rl = Rng::new(seed ^ 0x51ED_2701);
    let mut d = Dabs::default();
    let mut wood = MeshBuf::default();
    let y0 = -0.25;
    let r0 = 0.12 + h * 0.03;
    let bark_c = c(bark);
    let lean = Vec3::new((rs.f() - 0.5) * 1.6, 0.0, (rs.f() - 0.5) * 1.6);
    let fork = Vec3::new(lean.x * 0.5, y0 + h * 0.52, lean.z * 0.5);
    let mid = Vec3::new(lean.x, y0 + h * 0.9, lean.z);
    if !det.far {
        tube(&mut wood, &[Vec3::new(0.0, y0, 0.0), Vec3::new(lean.x * 0.15, y0 + h * 0.25, lean.z * 0.15), fork], |t| r0 * (1.3 - 0.6 * t) * (1.0 + 0.9 * (0.1 - t).max(0.0) / 0.1), 8, 0.5, bark_c, &mut rl, 0.08);
    } else {
        for k in 0..3 {
            let t = k as f32 / 3.0;
            d.add(Vec3::new(lean.x * 0.5 * t, y0 + h * (0.1 + t * 0.4), lean.z * 0.5 * t), Touch { w: r0 * 1.6, h: h * 0.16, turn: 0.0, seed: rl.f(), kind: 2.0, colour: bark_c * 0.55, normal: Vec3::new(0.3, 0.2, 0.9), inner: 0.5, sway: 0.0 });
        }
    }
    let boughs = 6;
    for i in 0..boughs {
        let a = i as f32 / boughs as f32 * TAU + rs.f() * 0.7;
        let out = spread * (0.55 + 0.4 * rs.f());
        let end = Vec3::new(mid.x + a.cos() * out, mid.y + (rs.f() - 0.5) * h * 0.06, mid.z + a.sin() * out);
        if !det.far {
            let knee = fork.lerp(end, 0.5) + Vec3::Y * h * 0.1;
            tube(&mut wood, &[fork, knee, end], |t| r0 * (0.6 - 0.48 * t), 6, 0.6, bark_c, &mut rl, 0.0);
        }
        let r = spread * (0.42 + 0.1 * rs.f());
        clump(&mut d, &mut rl, end + Vec3::Y * r * 0.2, r * if det.far { 1.15 } else { 1.0 }, pal, mid - Vec3::Y * spread, det, 0.42, 0.5);
        if !det.far {
            let p2 = end.lerp(mid, 0.5) + Vec3::new((rs.f() - 0.5) * spread * 0.4, r * 0.25, (rs.f() - 0.5) * spread * 0.4);
            clump(&mut d, &mut rl, p2, r * 0.8, pal, mid - Vec3::Y * spread, det, 0.42, 0.5);
        }
    }
    clump(&mut d, &mut rl, mid + Vec3::Y * spread * 0.14, spread * 0.5, pal, mid - Vec3::Y * spread, det, 0.42, 0.5);
    Grown { dabs: d, wood, crown: mid, crown_r: spread * 1.2, height: h }
}

/// A willow: a short thick stem, a low dome of leaves, and from all round its rim long curtains hanging nearly to the
/// ground, moving more the lower they hang.
pub fn willow(seed: u64, h: f32, spread: f32, pal: &Pal, det: Detail) -> Grown {
    let mut rs = Rng::new(seed);
    let mut rl = Rng::new(seed ^ 0x77A1_0C55);
    let mut d = Dabs::default();
    let mut wood = MeshBuf::default();
    let y0 = -0.25;
    let r0 = 0.2 + h * 0.035;
    let bark_c = c(0x4a4034);
    let lean = (rs.f() - 0.5) * 1.2;
    let fork = Vec3::new(lean * 0.4, y0 + h * 0.4, (rs.f() - 0.5) * 0.4);
    let mid = Vec3::new(lean, y0 + h * 0.72, 0.0);
    if !det.far {
        tube(&mut wood, &[Vec3::new(0.0, y0, 0.0), Vec3::new(lean * 0.1, y0 + h * 0.2, 0.0), fork], |t| r0 * (1.35 - 0.6 * t) * (1.0 + 0.9 * (0.1 - t).max(0.0) / 0.1), 9, 0.45, bark_c, &mut rl, 0.1);
    } else {
        for k in 0..2 {
            let t = k as f32 / 2.0;
            d.add(Vec3::new(lean * 0.3 * t, y0 + h * (0.1 + t * 0.25), 0.0), Touch { w: r0 * 1.6, h: h * 0.14, turn: 0.0, seed: rl.f(), kind: 2.0, colour: bark_c * 0.55, normal: Vec3::new(0.3, 0.2, 0.9), inner: 0.5, sway: 0.0 });
        }
    }
    clump(&mut d, &mut rl, mid + Vec3::Y * spread * 0.2, spread * 0.6, pal, mid, det, 0.6, 0.5);
    let sun = sun_dir();
    let boughs = if det.far { 7 } else { 11 };
    for i in 0..boughs {
        let a = i as f32 / boughs as f32 * TAU + rs.f() * 0.5;
        let out = spread * (0.7 + 0.3 * rs.f());
        let end = Vec3::new(mid.x + a.cos() * out, mid.y + spread * (0.05 + 0.2 * rs.f()), mid.z + a.sin() * out);
        if !det.far {
            let knee = fork.lerp(end, 0.55) + Vec3::Y * spread * 0.45;
            tube(&mut wood, &[fork, knee, end], |t| r0 * (0.5 - 0.42 * t), 5, 0.7, bark_c, &mut rl, 0.0);
            clump(&mut d, &mut rl, fork.lerp(end, 0.6) + Vec3::Y * spread * 0.4, spread * 0.36, pal, mid, det, 0.6, 0.5);
        }
        clump(&mut d, &mut rl, end, spread * 0.34, pal, mid, det, 0.6, 0.6);
        // the curtain under this bough's end
        let strands = if det.far { 2 } else { 4 };
        for _ in 0..strands {
            let b = a + (rs.f() - 0.5) * 0.7;
            let o = out * (0.82 + 0.3 * rs.f());
            let top = Vec3::new(mid.x + b.cos() * o, end.y - spread * 0.1, mid.z + b.sin() * o);
            let len = (top.y - y0 - 0.5 - 1.2 * rs.f()).max(1.0);
            let step = if det.far { 0.8 } else { (det.leaf * 0.9).clamp(0.28, 0.6) };
            let n = (len / step) as usize;
            let nrm = Vec3::new(b.cos(), 0.35, b.sin()).normalize();
            for k in 0..n {
                let u = k as f32 / n.max(1) as f32;
                let p = top + Vec3::new(b.cos() * 0.25 * u + (rl.f() - 0.5) * 0.12, -len * u, b.sin() * 0.25 * u + (rl.f() - 0.5) * 0.12);
                let tone = 0.3 + 0.4 * (nrm.dot(sun) * 0.5 + 0.5) + 0.25 * (rl.f() - 0.5) + 0.12 * u;
                let w = (if det.far { 0.7 } else { det.leaf * 0.7 }) * (1.0 - 0.35 * u) * (0.85 + 0.3 * rl.f());
                d.add(p, Touch { w, h: w * 1.5, turn: (rl.f() - 0.5) * 0.5, seed: rl.f(), kind: 0.0, colour: ramp(pal, tone), normal: nrm, inner: 0.7 + 0.3 * u, sway: 0.5 + 1.1 * u });
            }
        }
    }
    Grown { dabs: d, wood, crown: mid, crown_r: spread * 1.1, height: h }
}

/// A dead tree: bare boughs. Those of the ash are black and their ends still glow; elsewhere they are bleached.
pub fn dead_tree(seed: u64, h: f32, bark: u32, embers: bool) -> Grown {
    let mut rng = Rng::new(seed);
    let mut wood = MeshBuf::default();
    let bark_c = c(bark);
    let r0 = 0.12 + h * 0.03;
    let lean = Vec3::new((rng.f() - 0.5) * 0.8, 0.0, (rng.f() - 0.5) * 0.8);
    let pts = [Vec3::new(0.0, -0.3, 0.0), Vec3::new(lean.x * 0.3, h * 0.45, lean.z * 0.3), Vec3::new(lean.x, h, lean.z)];
    tube(&mut wood, &pts, |t| r0 * (1.3 - 1.05 * t), 7, 0.5, bark_c, &mut rng, 0.12);
    for _ in 0..rng.int(3, 6) {
        let t = rng.range(0.4, 0.9);
        let from = catmull(&pts, t);
        let a = rng.f() * TAU;
        let len = rng.range(1.2, 2.8) * (h / 6.0);
        let dir = Vec3::new(a.cos(), rng.range(0.3, 0.9), a.sin()).normalize();
        let end = from + dir * len;
        let midp = from.lerp(end, 0.5) + Vec3::new(rng.range(-0.3, 0.3), 0.2, rng.range(-0.3, 0.3));
        tube(&mut wood, &[from, midp, end], |u| r0 * 0.45 * (1.0 - 0.8 * u), 5, 0.5, bark_c, &mut rng, 0.0);
        // (a twig or two off it)
        for _ in 0..2 {
            let t2 = rng.range(0.45, 0.85);
            let f2 = from.lerp(end, t2);
            let a2 = a + rng.range(-1.2, 1.2);
            let e2 = f2 + Vec3::new(a2.cos(), rng.range(0.4, 1.1), a2.sin()).normalize() * len * rng.range(0.25, 0.45);
            tube(&mut wood, &[f2, f2.lerp(e2, 0.5) + Vec3::Y * 0.08, e2], |u| r0 * 0.2 * (1.0 - 0.8 * u), 4, 0.5, bark_c, &mut rng, 0.0);
        }
        // (an ember at its end)
        if embers {
            let glow = c(0xff6a1c) * 3.0;
            let m = Sphere::new(0.13).mesh().ico(1).unwrap();
            wood.add(&m, Transform::from_translation(end), move |_, _, _| [glow.x, glow.y, glow.z, 1.0]);
        }
    }
    Grown { dabs: Dabs::default(), wood, crown: Vec3::new(0.0, h * 0.7, 0.0), crown_r: 1.5, height: h }
}
