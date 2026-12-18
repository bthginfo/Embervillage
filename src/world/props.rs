//! Procedural "painted" vegetation and rocks, merged per terrain chunk for mobile performance.

use super::layout::*;
use super::meshgen::*;
use crate::paint::flora::boulder;
use super::terrain::{road_distance, Terrain, CELL, CHUNK_CELLS, GRID};
use crate::util::*;
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PropKind {
    Oak,
    Birch,
    Pine,
    DarkTree,
    SnowPine,
    DeadTree,
    Bush,
    Rock,
    SnowRock,
    AshRock,
    Crystal,
    Mushroom,
    Flowers,
    Grass,
    Reeds,
    LavaVent,
    /// the glass of the desert: amber and green shards
    GlassShard,
    Fern,
    Stump,
    Log,
    /// spires of flowers (lupins, foxgloves)
    Spires,
    Bones,
    Pebbles,
    /// the broad leaves of the jungle floor
    Broadleaf,
    /// a toadstool that does not glow
    Toadstool,
    /// a charred stump, still smouldering
    Cinder,
    /// shards of ice
    IceShard,
    /// driftwood
    Drift,
    /// a stone hanging in the air (its top at its origin): grass on it, rock beneath going down to a point
    FloatStone,
    /// a mushroom as tall as a tree, its cap glowing underneath
    GiantShroom,
    /// a cluster of crystal as tall as a house, rose and ice-blue
    CrystalSpire,
    /// a tree fern of the primeval land: a shaggy trunk and a crown of great fronds
    TreeFern,
    /// shards of the void's own stone, violet, glowing
    AstralShard,
}

#[derive(Clone)]
pub struct Collider {
    pub center: Vec2,
    pub radius: f32,
}

/// What the camera must not stand in: the bodies of houses and towers (solid), and the crowns of trees (leafy). Each
/// is an xz circle with the height above which it begins.
#[derive(Resource, Default)]
pub struct Crowns {
    /// (centre, radius, bottom, top, leaves)
    pub cells: bevy::platform::collections::HashMap<(i32, i32), Vec<(Vec2, f32, f32, f32, bool)>>,
}

impl Crowns {
    const CELL: f32 = 16.0;
    /// Something solid (a house): the camera is pulled in before it.
    pub fn add(&mut self, c: Vec2, r: f32, bottom: f32) {
        self.put(c, r, bottom, f32::INFINITY, false);
    }
    /// A house: solid from its foot up to its roof.
    pub fn add_house(&mut self, c: Vec2, r: f32, bottom: f32, top: f32) {
        self.put(c, r, bottom, top, false);
    }
    /// A tree's crown: the camera may pass into it (the leaves between it and the hero are drawn away, see
    /// `leaf.wesl`), so that standing by a tree does not bring the eye right up to the hero.
    pub fn add_leaves(&mut self, c: Vec2, r: f32, bottom: f32) {
        self.put(c, r, bottom, f32::INFINITY, true);
    }
    fn put(&mut self, c: Vec2, r: f32, bottom: f32, top: f32, leaves: bool) {
        let k = ((c.x / Self::CELL).floor() as i32, (c.y / Self::CELL).floor() as i32);
        self.cells.entry(k).or_default().push((c, r, bottom, top, leaves));
    }
    /// Whether this point is inside something solid (crowns of leaves do not count).
    pub fn hit(&self, p: Vec3) -> bool {
        let kx = (p.x / Self::CELL).floor() as i32;
        let kz = (p.z / Self::CELL).floor() as i32;
        for dx in -1..=1 {
            for dz in -1..=1 {
                if let Some(v) = self.cells.get(&(kx + dx, kz + dz)) {
                    for (c, r, bottom, top, leaves) in v {
                        if !leaves && p.y > *bottom && p.y < *top && Vec2::new(p.x, p.z).distance(*c) < *r {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    /// How far from the hero (at `from`) along `dir` the first solid thing stands, if nearer than `max`. A house the
    /// hero stands right by (inside its rough circle, outside its walls) only counts deeper in than the hero is.
    pub fn first_block(&self, from: Vec3, dir: Vec3, max: f32) -> Option<f32> {
        let mut s = 1.2;
        while s < max {
            let p = from + dir * s;
            let kx = (p.x / Self::CELL).floor() as i32;
            let kz = (p.z / Self::CELL).floor() as i32;
            for dx in -1..=1 {
                for dz in -1..=1 {
                    let Some(v) = self.cells.get(&(kx + dx, kz + dz)) else { continue };
                    for (c, r, bottom, top, leaves) in v {
                        if *leaves || p.y <= *bottom || p.y >= *top {
                            continue;
                        }
                        let d = Vec2::new(p.x, p.z).distance(*c);
                        let hero = Vec2::new(from.x, from.z).distance(*c);
                        let limit = if hero < *r { (hero - 0.8).min(*r) } else { *r };
                        if d < limit {
                            return Some(s);
                        }
                    }
                }
            }
            s += 0.4;
        }
        None
    }
}

/// Static circle colliders bucketed in a 16 m grid; and the few that come and go (the people and wagons a quest
/// brings to a place, while they are there), kept apart and checked as well.
#[derive(Resource, Default, Clone)]
pub struct Colliders {
    pub cells: bevy::platform::collections::HashMap<(i32, i32), Vec<Collider>>,
    pub transient: Vec<Collider>,
}

impl Colliders {
    const CELL: f32 = 16.0;
    pub fn add(&mut self, center: Vec2, radius: f32) {
        let k = ((center.x / Self::CELL).floor() as i32, (center.y / Self::CELL).floor() as i32);
        self.cells.entry(k).or_default().push(Collider { center, radius });
    }
    /// Push a circle out of all static colliders.
    pub fn resolve(&self, mut p: Vec2, r: f32) -> Vec2 {
        let kx = (p.x / Self::CELL).floor() as i32;
        let kz = (p.y / Self::CELL).floor() as i32;
        for dx in -1..=1 {
            for dz in -1..=1 {
                if let Some(v) = self.cells.get(&(kx + dx, kz + dz)) {
                    for c in v {
                        let d = p - c.center;
                        let min = c.radius + r;
                        let l2 = d.length_squared();
                        if l2 < min * min && l2 > 1e-6 {
                            let l = l2.sqrt();
                            p = c.center + d / l * min;
                        }
                    }
                }
            }
        }
        for c in &self.transient {
            let d = p - c.center;
            let min = c.radius + r;
            let l2 = d.length_squared();
            if l2 < min * min && l2 > 1e-6 {
                p = c.center + d / l2.sqrt() * min;
            }
        }
        p
    }
    pub fn blocked(&self, p: Vec2, r: f32) -> bool {
        let kx = (p.x / Self::CELL).floor() as i32;
        let kz = (p.y / Self::CELL).floor() as i32;
        for dx in -1..=1 {
            for dz in -1..=1 {
                if let Some(v) = self.cells.get(&(kx + dx, kz + dz)) {
                    for c in v {
                        if p.distance_squared(c.center) < (c.radius + r).powi(2) {
                            return true;
                        }
                    }
                }
            }
        }
        self.transient.iter().any(|c| p.distance_squared(c.center) < (c.radius + r).powi(2))
    }
}

fn v3(c: LinearRgba) -> Vec3 {
    Vec3::new(c.red, c.green, c.blue)
}

/// A crystal: a six-sided shaft drawn to a point, each of its faces its own brightness (they glow of themselves, so
/// it is by this that the faces are told apart).
fn prism(mb: &mut MeshBuf, base: Vec3, dir: Vec3, h: f32, r: f32, col: LinearRgba, rng: &mut Rng) {
    let rot = Quat::from_rotation_arc(Vec3::Y, dir.normalize_or(Vec3::Y)) * Quat::from_rotation_y(rng.f() * std::f32::consts::TAU);
    let shaft = h * rng.range(0.62, 0.8);
    let ring = |y: f32, k: f32, i: usize| {
        let a = i as f32 / 6.0 * std::f32::consts::TAU;
        base + rot * Vec3::new(a.cos() * r * k, y, a.sin() * r * k)
    };
    let tip = base + rot * Vec3::new(0.0, h, 0.0);
    for i in 0..6 {
        let j = (i + 1) % 6;
        let k = 0.55 + 1.05 * rng.f();
        let lo = (col * (0.5 * k)).to_f32_array();
        let hi = (col * (1.25 * k)).to_f32_array();
        let (a, b, c2, d) = (ring(-0.2, 1.0, i), ring(-0.2, 1.0, j), ring(shaft, 0.82, j), ring(shaft, 0.82, i));
        let n = (b - a).cross(d - a).normalize_or_zero();
        let at = mb.pos.len() as u32;
        for (v, c) in [(a, lo), (b, lo), (c2, hi), (d, hi), (tip, (col * (1.7 * k)).to_f32_array())] {
            mb.pos.push(v.to_array());
            mb.nrm.push((-n).to_array());
            mb.col.push([c[0], c[1], c[2], 1.0]);
        }
        mb.idx.extend_from_slice(&[at, at + 2, at + 1, at, at + 3, at + 2, at + 3, at + 4, at + 2]);
    }
}

/// A leaf or a frond: a strip along a line that arches, `w(t)` wide, seen from both sides.
fn blade(mb: &mut MeshBuf, pts: &[Vec3], w: impl Fn(f32) -> f32, lo: LinearRgba, hi: LinearRgba) {
    let n = pts.len();
    let at = mb.pos.len() as u32;
    for (i, p) in pts.iter().enumerate() {
        let t = i as f32 / (n - 1) as f32;
        let ahead = (pts[(i + 1).min(n - 1)] - pts[i.saturating_sub(1)]).normalize_or(Vec3::Y);
        let side = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = side.cross(ahead).normalize_or(Vec3::Y);
        let c = mix(lo, hi, t);
        for sgn in [-1.0, 1.0] {
            // (a little folded along its rib)
            mb.pos.push((*p + side * sgn * w(t) + up * w(t) * 0.25).to_array());
            mb.nrm.push((up + side * sgn * 0.35).normalize().to_array());
            mb.col.push(c);
        }
    }
    for i in 0..(n as u32 - 1) {
        let a = at + i * 2;
        mb.idx.extend_from_slice(&[a, a + 1, a + 2, a + 1, a + 3, a + 2, a, a + 2, a + 1, a + 1, a + 2, a + 3]);
    }
}

/// A small stone of a few flats.
fn pebble(mb: &mut MeshBuf, at: Vec3, s: f32, col: LinearRgba, rng: &mut Rng) {
    let sub = if s > 0.3 { 1 } else { 0 };
    let seed = rng.next_u32();
    let sc = Vec3::new(s * rng.range(0.8, 1.3), s * rng.range(0.45, 0.7), s * rng.range(0.8, 1.2));
    let hi = col * 1.25;
    mb.add(&ico(1.0, sub), Transform::from_translation(at + Vec3::Y * sc.y * 0.4).with_scale(sc).with_rotation(Quat::from_rotation_y(rng.f() * std::f32::consts::TAU)), move |lp, _, n| {
        let _ = hash2((lp.x * 9.0) as i32, (lp.z * 9.0) as i32, seed);
        mix(col, hi, n.y * 0.5 + 0.4)
    });
}

/// A length of wood (a stump standing, a log lying): bark outside, pale rings at its cut ends.
fn timber(mb: &mut MeshBuf, a: Vec3, b: Vec3, r: f32, bark: LinearRgba, cut: LinearRgba, rng: &mut Rng) {
    let sides = 7;
    crate::paint::flora::tube(mb, &[a, a.lerp(b, 0.5), b], |t| r * (1.08 - 0.16 * t), sides, a.distance(b) / 2.0, v3(bark), rng, 0.1);
    let axis = (b - a).normalize_or(Vec3::Y);
    for (p, n, k) in [(a, -axis, 1.08), (b, axis, 0.92)] {
        let side = n.any_orthonormal_vector();
        let up = n.cross(side);
        let at = mb.pos.len() as u32;
        mb.pos.push(p.to_array());
        mb.nrm.push(n.to_array());
        mb.col.push((cut * 0.8).to_f32_array());
        for i in 0..sides {
            let ang = i as f32 / sides as f32 * std::f32::consts::TAU;
            mb.pos.push((p + (side * ang.cos() + up * ang.sin()) * r * k * 0.97).to_array());
            mb.nrm.push(n.to_array());
            mb.col.push(cut.to_f32_array());
        }
        for i in 0..sides as u32 {
            let j = (i + 1) % sides as u32;
            mb.idx.extend_from_slice(&[at, at + 1 + i, at + 1 + j, at, at + 1 + j, at + 1 + i]);
        }
    }
}

/// A toadstool: a stem that swells at the foot, and a domed cap, flat beneath, spotted or with a pale rim.
fn toadstool(mb: &mut MeshBuf, p: Vec3, h: f32, stem: LinearRgba, cap: LinearRgba, spot: LinearRgba, rng: &mut Rng) {
    let lean = Vec3::new(rng.range(-0.12, 0.12), 1.0, rng.range(-0.12, 0.12)).normalize();
    let rot = Quat::from_rotation_arc(Vec3::Y, lean);
    let rs = 0.05 * h + 0.035;
    mb.add(&cone(rs * 1.7, h * 1.15, 6), Transform::from_translation(p + rot * Vec3::Y * h * 0.5).with_rotation(rot), move |lp, _, _| mix(stem * 0.7, stem, lp.y / h + 0.5));
    let cr = 0.3 * h + 0.12;
    let seed = rng.next_u32();
    let mut m = ico(1.0, 1);
    if let Some(bevy::mesh::VertexAttributeValues::Float32x3(v)) = m.attribute_mut(Mesh::ATTRIBUTE_POSITION) {
        for q in v.iter_mut() {
            q[1] = if q[1] < 0.0 { q[1] * 0.12 } else { q[1] * 0.62 };
        }
    }
    mb.add(&m, Transform::from_translation(p + rot * Vec3::Y * h).with_rotation(rot).with_scale(Vec3::splat(cr)), move |lp, _, _| {
        if lp.y < 0.0 {
            return (stem * 0.75).to_f32_array();
        }
        let dots = hash2((lp.x * 3.4 + 20.0) as i32, (lp.z * 3.4 + 20.0) as i32, seed);
        if dots > 0.8 && lp.y > 0.12 {
            spot.to_f32_array()
        } else {
            mix(cap * 1.15, cap * 0.7, lp.y * 1.4)
        }
    });
}

fn jitter_color(c: LinearRgba, n: f32, amt: f32) -> LinearRgba {
    let f = 1.0 + (n - 0.5) * amt;
    LinearRgba::rgb(c.red * f, c.green * f, c.blue * f)
}

/// Build a single prop mesh in local space (origin at ground).
pub fn prop_mesh(kind: PropKind, seed: u32) -> MeshBuf {
    let mut rng = Rng::new(seed as u64 * 7919 + 13);
    let mut mb = MeshBuf::default();
    match kind {
        PropKind::Oak | PropKind::Birch | PropKind::DarkTree => {
            let (trunk_c, leaf_dark, leaf_light, h) = match kind {
                PropKind::Oak => (lin(0x6a4a30), lin(0x2f7a3c), lin(0xa8d848), rng.range(4.5, 6.5)),
                PropKind::Birch => (lin(0xe8e0d0), lin(0x5aa040), lin(0xd8e868), rng.range(5.5, 7.5)),
                _ => (lin(0x3a2a24), lin(0x1a3a2e), lin(0x5a8a5a), rng.range(5.0, 7.5)),
            };
            let trunk = cyl(0.28, h, 6);
            mb.add_solid(&trunk, Transform::from_xyz(0.0, h * 0.5, 0.0).with_scale(Vec3::new(1.0, 1.0, 1.0)), trunk_c);
            let blobs = rng.int(4, 7);
            let crown_y = h * 0.95;
            let crown_r = rng.range(1.9, 2.7);
            for i in 0..blobs {
                let a = i as f32 / blobs as f32 * std::f32::consts::TAU + rng.f();
                let d = if i == 0 { 0.0 } else { rng.range(0.7, 1.5) };
                let r = crown_r * rng.range(0.65, 1.0) * if i == 0 { 1.15 } else { 1.0 };
                let cy = crown_y + rng.range(-0.6, 0.9);
                let c = Vec3::new(a.cos() * d, cy, a.sin() * d);
                let tone = rng.f();
                let dl = leaf_dark;
                let ll = jitter_color(leaf_light, tone, 0.25);
                let top = crown_y + crown_r * 1.6;
                let bottom = crown_y - crown_r;
                mb.add(&ico(r, 1), Transform::from_translation(c), move |_, wp, n| {
                    let t = ((wp.y - bottom) / (top - bottom)).clamp(0.0, 1.0);
                    let light = (n.dot(Vec3::new(0.4, 0.9, 0.2).normalize()) * 0.5 + 0.5) * 0.5;
                    mix(dl, ll, t * 0.75 + light)
                });
            }
            if kind == PropKind::Birch {
                // dark birch marks
                for _ in 0..4 {
                    let y = rng.range(0.6, h * 0.7);
                    mb.add_solid(&cuboid(0.6, 0.1, 0.6), Transform::from_xyz(0.0, y, 0.0).with_scale(Vec3::new(1.0, 1.0, 1.0)), lin(0x302820));
                }
            }
        }
        PropKind::Pine | PropKind::SnowPine => {
            let h = rng.range(6.0, 9.5);
            mb.add_solid(&cyl(0.26, h * 0.4, 6), Transform::from_xyz(0.0, h * 0.2, 0.0), lin(0x4a3424));
            let layers = 4;
            for i in 0..layers {
                let t = i as f32 / layers as f32;
                let r = (1.0 - t) * 2.4 + 0.6;
                let lh = h * 0.38;
                let y = h * 0.22 + t * h * 0.6 + lh * 0.5;
                let snowy = kind == PropKind::SnowPine;
                let dark = if snowy { lin(0x2a5a4a) } else { lin(0x1c4a32) };
                let light = if snowy { lin(0x5a9a7a) } else { lin(0x4f9a4a) };
                let snow = lin(0xf4f8ff);
                let yb = y - lh * 0.5;
                mb.add(&cone(r, lh, 9), Transform::from_xyz(0.0, y, 0.0).with_rotation(Quat::from_rotation_y(rng.f() * 6.0)), move |lp, _, n| {
                    let tt = (lp.y / lh + 0.5).clamp(0.0, 1.0);
                    let mut c = mix(dark, light, tt * 0.6 + n.y.max(0.0) * 0.3);
                    if snowy && n.y > 0.35 {
                        c = mix(LinearRgba::from_f32_array(c), snow, 0.85);
                    }
                    let _ = yb;
                    c
                });
            }
        }
        PropKind::DeadTree => {
            let h = rng.range(4.0, 6.5);
            let bark = lin(0x2a2220);
            mb.add_solid(&cyl(0.25, h, 5), Transform::from_xyz(0.0, h * 0.5, 0.0), bark);
            for _ in 0..rng.int(3, 5) {
                let y = rng.range(h * 0.4, h * 0.9);
                let a = rng.f() * std::f32::consts::TAU;
                let len = rng.range(1.2, 2.4);
                let dir = Vec3::new(a.cos(), rng.range(0.4, 1.0), a.sin()).normalize();
                let mid = Vec3::new(0.0, y, 0.0) + dir * len * 0.5;
                mb.add_solid(&cyl(0.09, len, 4), Transform::from_translation(mid).with_rotation(Quat::from_rotation_arc(Vec3::Y, dir)), bark);
                // ember tip
                mb.add_solid(&ico(0.12, 0), Transform::from_translation(Vec3::new(0.0, y, 0.0) + dir * len), lin(0xff6a1c) * 2.0);
            }
        }
        PropKind::Bush => {
            let base = lin(0x2f7a3c);
            let hi = lin(0x8fc840);
            for _ in 0..rng.int(3, 5) {
                let p = Vec3::new(rng.range(-0.8, 0.8), rng.range(0.4, 0.8), rng.range(-0.8, 0.8));
                mb.add(&ico(rng.range(0.6, 1.0), 1), Transform::from_translation(p), move |_, wp, n| mix(base, hi, wp.y * 0.6 + n.y * 0.3));
            }
        }
        PropKind::Rock | PropKind::SnowRock | PropKind::AshRock => {
            let s = rng.range(0.8, 2.6);
            let (a, b) = match kind {
                PropKind::Rock => (lin(0x7a756e), lin(0xbab4aa)),
                PropKind::SnowRock => (lin(0x7a8494), lin(0xf2f6fb)),
                _ => (lin(0x2a201c), lin(0x5a4a40)),
            };
            let mut m = ico(1.0, 1);
            if let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) = m.attribute_mut(Mesh::ATTRIBUTE_POSITION) {
                for v in p.iter_mut() {
                    let k = 0.75 + 0.45 * hash2((v[0] * 10.0) as i32, (v[2] * 10.0 + v[1] * 7.0) as i32, seed);
                    v[0] *= k;
                    v[1] *= k * 0.7;
                    v[2] *= k;
                }
            }
            let snowy = kind == PropKind::SnowRock;
            mb.add(&m, Transform::from_xyz(0.0, s * 0.3, 0.0).with_scale(Vec3::splat(s)).with_rotation(Quat::from_rotation_y(rng.f() * 6.0)), move |_, _, n| {
                if snowy && n.y > 0.45 {
                    b.to_f32_array()
                } else {
                    mix(a, b, n.y * 0.5 + 0.25)
                }
            });
        }
        PropKind::Crystal | PropKind::GlassShard | PropKind::IceShard => {
            let (cols, n, hmax): (&[u32], i32, f32) = match kind {
                PropKind::Crystal => (&[0x8fe6ff, 0x7ad0ff, 0xb8f0ff], rng.int(4, 7), 3.4),
                PropKind::GlassShard => (&[0xf0c060, 0x9ee0b0, 0xffe0a0, 0x7ac8c0], rng.int(3, 6), 2.2),
                _ => (&[0xc8f0ff, 0xa0dcff], rng.int(3, 5), 1.1),
            };
            // (one tall, the rest leaning out from its foot, smaller the further out)
            for i in 0..n {
                let out = if i == 0 { 0.0 } else { rng.range(0.25, 0.75) };
                let a = rng.f() * std::f32::consts::TAU;
                let h = hmax * (1.0 - 0.6 * out) * rng.range(0.55, 1.0);
                let dir = Vec3::new(a.cos() * out * 0.8, 1.0, a.sin() * out * 0.8).normalize();
                let col = lin(cols[rng.int(0, cols.len() as i32 - 1) as usize]);
                prism(&mut mb, Vec3::new(a.cos() * out * 0.7, 0.0, a.sin() * out * 0.7), dir, h, h * rng.range(0.1, 0.16) + 0.06, col, &mut rng);
            }
            if kind != PropKind::IceShard {
                for _ in 0..3 {
                    let a = rng.f() * std::f32::consts::TAU;
                    pebble(&mut mb, Vec3::new(a.cos() * 0.9, 0.0, a.sin() * 0.9), rng.range(0.2, 0.4), if kind == PropKind::Crystal { lin(0x8a96a8) } else { lin(0xb89a6a) }, &mut rng);
                }
            }
        }
        PropKind::Mushroom | PropKind::Toadstool => {
            let glows = kind == PropKind::Mushroom;
            let hue = rng.int(0, 2);
            for i in 0..rng.int(2, 5) {
                let h = if i == 0 { rng.range(0.8, 1.5) } else { rng.range(0.25, 0.8) } * if glows { 1.0 } else { 0.6 };
                let p = Vec3::new(rng.range(-0.6, 0.6), 0.0, rng.range(-0.6, 0.6));
                let (cap, spot) = if glows {
                    ([lin(0xa060ff) * 1.5, lin(0x60a0ff) * 1.4, lin(0x60e0c0) * 1.3][hue as usize], lin(0xffffff) * 1.8)
                } else {
                    ([lin(0xc8402a), lin(0xb8823a), lin(0xe8d8b8)][hue as usize], lin(0xfff4e0))
                };
                toadstool(&mut mb, p, h, lin(0xe8dcc8), cap, spot, &mut rng);
            }
        }
        PropKind::Flowers => {
            let palette = [lin(0xf7cf2a), lin(0xf09ac8), lin(0xe8452f), lin(0x3f6fe6), lin(0xffffff)];
            let stem = lin(0x3a8a30);
            let c = palette[rng.int(0, 4) as usize];
            for _ in 0..rng.int(4, 8) {
                let p = Vec3::new(rng.range(-0.7, 0.7), 0.0, rng.range(-0.7, 0.7));
                let h = rng.range(0.25, 0.55);
                mb.add_solid(&cuboid(0.03, h, 0.03), Transform::from_translation(p + Vec3::Y * h * 0.5), stem);
                mb.add_solid(&ico(0.08, 0), Transform::from_translation(p + Vec3::Y * h), c * 1.3);
            }
        }
        PropKind::Grass | PropKind::Reeds => {
            let (lo, hi, hmax) = if kind == PropKind::Reeds { (lin(0x3a5a2c), lin(0xc8c070), 1.7) } else { (lin(0x2f7a3c), lin(0xc8e858), 0.6) };
            for _ in 0..rng.int(5, 7) {
                let p = Vec3::new(rng.range(-0.6, 0.6), 0.0, rng.range(-0.6, 0.6));
                let h = rng.range(hmax * 0.5, hmax);
                let lean = Vec3::new(rng.range(-0.35, 0.35), 0.0, rng.range(-0.35, 0.35)) * h;
                blade(&mut mb, &[p, p + Vec3::Y * h * 0.6 + lean * 0.3, p + Vec3::Y * h + lean * 1.2], |t| 0.055 * (1.0 - t * t), lo, hi);
            }
            if kind == PropKind::Reeds {
                // bulrushes among them
                for _ in 0..rng.int(0, 2) {
                    let p = Vec3::new(rng.range(-0.4, 0.4), 0.0, rng.range(-0.4, 0.4));
                    let h = rng.range(1.3, 2.0);
                    mb.add_solid(&cone(0.03, h, 3), Transform::from_translation(p + Vec3::Y * h * 0.5), lin(0x6a7a3a));
                    mb.add_solid(&cyl(0.05, 0.3, 5), Transform::from_translation(p + Vec3::Y * (h - 0.3)), lin(0x6a3c24));
                }
            }
        }
        PropKind::LavaVent => {
            // a low cone of black rock, broken open, the fire standing in it and running out along cracks
            let glow = lin(0xff5a10) * 6.0;
            let rock = lin(0x2a201c);
            let n = 9;
            for i in 0..n {
                let a = i as f32 / n as f32 * std::f32::consts::TAU + rng.f() * 0.3;
                let r = rng.range(1.25, 1.6);
                let s = rng.range(0.45, 0.8);
                let seed = rng.next_u32();
                let hi = lin(0x4a3a34);
                mb.add(&ico(1.0, 1), Transform::from_xyz(a.cos() * r, s * 0.25, a.sin() * r).with_scale(Vec3::new(s, s * rng.range(0.6, 1.1), s)).with_rotation(Quat::from_rotation_y(rng.f() * 6.0)), move |lp, _, nn| {
                    // (the side that faces the fire is lit by it)
                    let _ = seed;
                    let inward = Vec3::new(-a.cos(), 0.2, -a.sin()).dot(nn).max(0.0);
                    let c = mix(rock, hi, nn.y * 0.5 + 0.3);
                    let _ = lp;
                    [c[0] + 0.3 * inward, c[1] + 0.07 * inward, c[2], 1.0]
                });
            }
            mb.add(&cyl(1.25, 0.12, 12), Transform::from_xyz(0.0, 0.1, 0.0), move |lp, _, _| {
                let k = 1.0 - (lp.x * lp.x + lp.z * lp.z).sqrt() / 1.25 * 0.6;
                (glow * k).to_f32_array()
            });
            for _ in 0..rng.int(3, 5) {
                let a = rng.f() * std::f32::consts::TAU;
                let l = rng.range(2.2, 3.6);
                let bend = rng.range(-0.5, 0.5);
                let pts: Vec<Vec3> = (0..5).map(|k| {
                    let t = k as f32 / 4.0;
                    let aa = a + bend * t;
                    Vec3::new(aa.cos() * (1.2 + l * t), 0.06, aa.sin() * (1.2 + l * t))
                }).collect();
                blade(&mut mb, &pts, |t| 0.09 * (1.0 - t) + 0.015, glow * 0.6, glow * 0.25);
            }
        }
        PropKind::Fern => {
            let lo = lin(0x1f5a30);
            let hi = [lin(0x7ac040), lin(0x5aa848), lin(0x9ac850)][rng.int(0, 2) as usize];
            let n = rng.int(6, 8);
            for i in 0..n {
                let a = i as f32 / n as f32 * std::f32::consts::TAU + rng.f() * 0.5;
                let l = rng.range(0.7, 1.25);
                let up = rng.range(0.45, 0.8);
                let d = Vec3::new(a.cos(), 0.0, a.sin());
                let pts = [Vec3::ZERO, d * l * 0.3 + Vec3::Y * up * 0.75, d * l * 0.7 + Vec3::Y * up, d * l + Vec3::Y * up * 0.55];
                blade(&mut mb, &pts, |t| 0.2 * (t * 3.0).min(1.0) * (1.0 - t).powf(0.7) + 0.01, lo, hi);
            }
        }
        PropKind::Broadleaf => {
            let lo = lin(0x0e4a30);
            let hi = [lin(0x4ab848), lin(0x2a9a50), lin(0x8ad040)][rng.int(0, 2) as usize];
            let n = rng.int(5, 7);
            for i in 0..n {
                let a = i as f32 / n as f32 * std::f32::consts::TAU + rng.f() * 0.6;
                let l = rng.range(1.0, 1.9);
                let up = rng.range(0.7, 1.5);
                let d = Vec3::new(a.cos(), 0.0, a.sin());
                let pts = [Vec3::ZERO, d * l * 0.25 + Vec3::Y * up * 0.7, d * l * 0.6 + Vec3::Y * up, d * l * 0.9 + Vec3::Y * up * 0.8, d * l + Vec3::Y * up * 0.45];
                blade(&mut mb, &pts, |t| 0.42 * (t * 2.2).min(1.0).powf(0.8) * (1.0 - t).powf(0.5) + 0.02, lo, hi);
            }
            // (and now and then it is in flower)
            if rng.chance(0.4) {
                let h = rng.range(1.0, 1.6);
                mb.add_solid(&cyl(0.025, h, 4), Transform::from_xyz(0.0, h * 0.5, 0.0), lin(0x3a8a30));
                let c = [lin(0xff5a8a), lin(0xffa030), lin(0xf04030)][rng.int(0, 2) as usize];
                mb.add(&cone(0.16, 0.45, 5), Transform::from_xyz(0.0, h + 0.15, 0.0), move |lp, _, _| mix(c * 0.7, c * 1.2, lp.y / 0.45 + 0.5));
            }
        }
        PropKind::Spires => {
            let c = [lin(0x6a5ae6), lin(0xd060c8), lin(0xf2f2ff), lin(0xf08aa8), lin(0xf2c83a)][rng.int(0, 4) as usize];
            let leaf_lo = lin(0x2a6a30);
            let leaf_hi = lin(0x7ab840);
            for _ in 0..rng.int(3, 5) {
                let p = Vec3::new(rng.range(-0.5, 0.5), 0.0, rng.range(-0.5, 0.5));
                let h = rng.range(0.5, 1.05);
                let lean = Vec3::new(rng.range(-0.1, 0.1), 1.0, rng.range(-0.1, 0.1)).normalize();
                let rot = Quat::from_rotation_arc(Vec3::Y, lean);
                let fh = h;
                mb.add(&cone(0.07, fh, 5), Transform::from_translation(p + rot * Vec3::Y * fh * 0.5).with_rotation(rot), move |lp, _, _| {
                    // (a green stalk below; above it its bells in rows, the top ones still shut and green)
                    let t = lp.y / fh + 0.5;
                    let row = ((t * 9.0).fract() - 0.5).abs() * 2.0;
                    if t < 0.38 { mix(leaf_lo, leaf_hi, t * 2.0) } else if t > 0.9 { mix(c, leaf_hi, 0.6) } else { mix(c * 0.6, c * 1.25, row) }
                });
                for _ in 0..2 {
                    let a = rng.f() * std::f32::consts::TAU;
                    let d = Vec3::new(a.cos(), 0.0, a.sin());
                    blade(&mut mb, &[p, p + d * 0.16 + Vec3::Y * 0.2, p + d * 0.36 + Vec3::Y * 0.16], |t| 0.07 * (1.0 - t) + 0.01, leaf_lo, leaf_hi);
                }
            }
        }
        PropKind::Stump | PropKind::Cinder => {
            let burnt = kind == PropKind::Cinder;
            let (bark, cut) = if burnt { (lin(0x1e1816), lin(0x2e2420)) } else { (lin(0x6a4a34), lin(0xd8b88a)) };
            let h = rng.range(0.35, if burnt { 0.95 } else { 0.7 });
            let r = rng.range(0.28, 0.48);
            timber(&mut mb, Vec3::new(0.0, -0.15, 0.0), Vec3::new(rng.range(-0.06, 0.06), h, rng.range(-0.06, 0.06)), r, bark, cut, &mut rng);
            // roots
            for _ in 0..rng.int(3, 4) {
                let a = rng.f() * std::f32::consts::TAU;
                let d = Vec3::new(a.cos(), 0.0, a.sin());
                crate::paint::flora::tube(&mut mb, &[d * r * 0.6 + Vec3::Y * 0.3, d * r * 1.5 + Vec3::Y * 0.1, d * r * 2.4 - Vec3::Y * 0.1], |t| r * 0.3 * (1.0 - 0.7 * t), 5, 1.0, v3(bark), &mut rng, 0.0);
            }
            if burnt {
                mb.add_solid(&ico(r * 0.38, 0), Transform::from_xyz(0.0, h, 0.0).with_scale(Vec3::new(1.0, 0.25, 1.0)), lin(0xff4a10) * 1.5);
            } else if rng.chance(0.5) {
                let a = rng.f() * std::f32::consts::TAU;
                toadstool(&mut mb, Vec3::new(a.cos() * (r + 0.2), 0.0, a.sin() * (r + 0.2)), rng.range(0.2, 0.35), lin(0xe8dcc8), lin(0xb8823a), lin(0xfff4e0), &mut rng);
            }
        }
        PropKind::Log | PropKind::Drift => {
            let drift = kind == PropKind::Drift;
            let (bark, cut) = if drift { (lin(0xb8ac98), lin(0xd8cfc0)) } else { (lin(0x5e4432), lin(0xd0b080)) };
            let l = rng.range(1.6, 3.2);
            let r = rng.range(0.2, if drift { 0.28 } else { 0.4 });
            let a = Vec3::new(-l * 0.5, r * 0.75, 0.0);
            let b = Vec3::new(l * 0.5, r * 0.75 + rng.range(-0.08, 0.12), rng.range(-0.2, 0.2));
            timber(&mut mb, a, b, r, bark, cut, &mut rng);
            // the stub of a bough
            let t = rng.range(0.3, 0.7);
            let from = a.lerp(b, t);
            let dir = Vec3::new(rng.range(-0.3, 0.3), 0.8, if rng.chance(0.5) { 0.7 } else { -0.7 }).normalize();
            crate::paint::flora::tube(&mut mb, &[from, from + dir * rng.range(0.4, 0.9)], |u| r * 0.4 * (1.0 - 0.5 * u), 5, 0.6, v3(bark), &mut rng, 0.0);
            if !drift {
                // moss along its back, and brackets on its side
                for _ in 0..rng.int(2, 4) {
                    let p = a.lerp(b, rng.f()) + Vec3::Y * r * 0.75;
                    let g = lin(0x4a8a34);
                    let gh = lin(0x8ab848);
                    mb.add(&ico(r * rng.range(0.7, 1.1), 0), Transform::from_translation(p).with_scale(Vec3::new(1.5, 0.35, 0.9)), move |_, _, n| mix(g, gh, n.y));
                }
                for _ in 0..rng.int(0, 3) {
                    let p = a.lerp(b, rng.f()) + Vec3::new(0.0, rng.range(-0.1, 0.15), r * 0.95);
                    mb.add_solid(&cyl(rng.range(0.1, 0.18), 0.04, 6), Transform::from_translation(p), lin(0xe0a860));
                }
            }
        }
        PropKind::Bones => {
            // what is left of something big: a run of ribs, half sunk
            let bone = lin(0xe6dcc4);
            let n = rng.int(3, 5);
            let s = rng.range(0.7, 1.4);
            for i in 0..n {
                let x = (i as f32 - (n - 1) as f32 * 0.5) * 0.5 * s;
                let k = s * (1.0 - 0.12 * (i as f32 - (n - 1) as f32 * 0.5).abs());
                for sgn in [-1.0f32, 1.0] {
                    if rng.chance(0.15) {
                        continue;
                    }
                    // (each rib a bow: out from the spine on the ground, up, and in again over it)
                    let pts = [Vec3::new(x, 0.0, sgn * 0.1 * k), Vec3::new(x, 0.15 * k, sgn * 0.7 * k), Vec3::new(x + 0.04, 0.7 * k, sgn * 0.85 * k), Vec3::new(x + 0.08, 1.1 * k, sgn * 0.5 * k), Vec3::new(x + 0.1, 1.2 * k, sgn * 0.12 * k)];
                    crate::paint::flora::tube(&mut mb, &pts, |t| 0.085 * s * (1.0 - 0.55 * t), 4, 0.5, v3(bone), &mut rng, 0.0);
                }
            }
            crate::paint::flora::tube(&mut mb, &[Vec3::new(-0.3 * n as f32 * s, 0.05, 0.0), Vec3::new(0.3 * n as f32 * s, 0.1, 0.0)], |_| 0.12 * s, 5, 0.6, v3(bone * 0.9), &mut rng, 0.15);
        }
        PropKind::FloatStone => {
            // (its top a little rounded, grassed; beneath it the rock in a rough cone, stepped, to a point)
            let r = rng.range(1.6, 3.2);
            let depth = r * rng.range(1.6, 2.6);
            let rock_lo = lin(0x4a4658);
            let rock_hi = lin(0x9a96a8);
            let grass_lo = lin(0x4a7a3a);
            let grass_hi = lin(0x9ac070);
            let mut top = ico(1.0, 2);
            if let Some(bevy::mesh::VertexAttributeValues::Float32x3(v)) = top.attribute_mut(Mesh::ATTRIBUTE_POSITION) {
                for q in v.iter_mut() {
                    let k = 0.85 + 0.3 * hash2((q[0] * 6.0) as i32, (q[2] * 6.0) as i32, seed);
                    q[0] *= k;
                    q[2] *= k;
                    q[1] = if q[1] > 0.0 { q[1] * 0.22 } else { q[1] * 0.3 };
                }
            }
            mb.add(&top, Transform::from_scale(Vec3::new(r, r, r)), move |_, _, n| if n.y > 0.3 { mix(grass_lo, grass_hi, n.y * 0.8) } else { mix(rock_lo, rock_hi, 0.5 + n.y * 0.4) });
            let steps = rng.int(3, 4);
            for i in 0..steps {
                let t = (i as f32 + 1.0) / steps as f32;
                let rr = r * (1.0 - t * 0.78);
                let y = -depth * t * 0.85;
                let off = Vec3::new(rng.range(-0.2, 0.2) * r, 0.0, rng.range(-0.2, 0.2) * r);
                let mut chunk = ico(1.0, 1);
                if let Some(bevy::mesh::VertexAttributeValues::Float32x3(v)) = chunk.attribute_mut(Mesh::ATTRIBUTE_POSITION) {
                    for q in v.iter_mut() {
                        let k = 0.8 + 0.4 * hash2((q[0] * 7.0 + i as f32) as i32, (q[2] * 7.0 + q[1] * 3.0) as i32, seed + i as u32);
                        q[0] *= k;
                        q[2] *= k;
                    }
                }
                mb.add(&chunk, Transform::from_translation(off + Vec3::Y * y).with_scale(Vec3::new(rr, depth / steps as f32 * 0.9, rr)).with_rotation(Quat::from_rotation_y(rng.f() * 6.0)), move |_, _, n| mix(rock_lo, rock_hi, 0.35 + n.y * 0.3));
            }
            mb.add(&cone(r * 0.3, depth * 0.5, 6), Transform::from_xyz(0.0, -depth * 0.95, 0.0).with_rotation(Quat::from_rotation_x(std::f32::consts::PI)), move |_, _, n| mix(rock_lo, rock_hi, 0.3 + n.y * 0.2));
            // (roots and moss trailing from its underside, a crystal or two glowing in it)
            for _ in 0..rng.int(2, 4) {
                let a = rng.f() * std::f32::consts::TAU;
                let from = Vec3::new(a.cos() * r * 0.8, -r * 0.15, a.sin() * r * 0.8);
                let l = rng.range(1.0, 2.2);
                blade(&mut mb, &[from, from + Vec3::new(0.05, -l * 0.5, 0.0), from + Vec3::new(0.1, -l, 0.05)], |t| 0.08 * (1.0 - t) + 0.01, grass_lo, lin(0x2a4a28));
            }
            if rng.chance(0.6) {
                let a = rng.f() * std::f32::consts::TAU;
                prism(&mut mb, Vec3::new(a.cos() * r * 0.5, -depth * 0.4, a.sin() * r * 0.5), Vec3::new(a.cos(), -0.6, a.sin()), r * 0.6, r * 0.09, lin(0x9a7aff) * 1.6, &mut rng);
            }
        }
        PropKind::GiantShroom => {
            // (a pale stem, thick, a little bent; a wide cap, its top dark and spotted, its gills glowing beneath)
            let h = rng.range(4.5, 9.5);
            let cr = h * rng.range(0.38, 0.55);
            let hue = rng.int(0, 2) as usize;
            let (top, glow) = [
                (lin(0x5a2a7a), lin(0x60f0d0) * 2.2),
                (lin(0x1e4a5a), lin(0xc070ff) * 2.0),
                (lin(0x6a3a2a), lin(0xffc060) * 2.0),
            ][hue];
            let stem = lin(0xd8d0c0);
            let lean = Vec3::new(rng.range(-0.18, 0.18), 1.0, rng.range(-0.18, 0.18)).normalize();
            let mid = Vec3::new(rng.range(-0.4, 0.4), h * 0.5, rng.range(-0.4, 0.4));
            crate::paint::flora::tube(&mut mb, &[Vec3::ZERO, mid, lean * h], |t| h * 0.07 * (1.35 - 0.6 * t), 8, h / 3.0, v3(stem), &mut rng, 0.12);
            let seed2 = rng.next_u32();
            let mut cap = ico(1.0, 2);
            if let Some(bevy::mesh::VertexAttributeValues::Float32x3(v)) = cap.attribute_mut(Mesh::ATTRIBUTE_POSITION) {
                for q in v.iter_mut() {
                    q[1] = if q[1] < 0.0 { q[1] * 0.1 } else { q[1] * 0.55 };
                }
            }
            mb.add(&cap, Transform::from_translation(lean * h).with_scale(Vec3::splat(cr)), move |lp, _, _| {
                if lp.y < 0.02 {
                    // (the gills: rings of light)
                    let rr = (lp.x * lp.x + lp.z * lp.z).sqrt();
                    let ring = ((rr * 9.0).fract() - 0.5).abs() * 2.0;
                    return mix(glow * 0.35, glow, ring);
                }
                let dots = hash2((lp.x * 4.0 + 20.0) as i32, (lp.z * 4.0 + 20.0) as i32, seed2);
                if dots > 0.78 && lp.y > 0.1 { (glow * 0.8).to_f32_array() } else { mix(top * 1.2, top * 0.6, lp.y * 1.5) }
            });
            // (small ones at its foot)
            for _ in 0..rng.int(2, 4) {
                let a = rng.f() * std::f32::consts::TAU;
                let d = rng.range(0.8, 1.8);
                toadstool(&mut mb, Vec3::new(a.cos() * d, 0.0, a.sin() * d), rng.range(0.4, 1.0), stem, top, glow, &mut rng);
            }
        }
        PropKind::CrystalSpire => {
            let cols: [u32; 4] = [0xffa8d8, 0xa8e8ff, 0xd8a8ff, 0xfff0ff];
            let hmax = rng.range(5.0, 11.0);
            let n = rng.int(5, 9);
            for i in 0..n {
                let out = if i == 0 { 0.0 } else { rng.range(0.2, 0.85) };
                let a = rng.f() * std::f32::consts::TAU;
                let h = hmax * (1.0 - 0.65 * out) * rng.range(0.6, 1.0);
                let dir = Vec3::new(a.cos() * out * 0.9, 1.0, a.sin() * out * 0.9).normalize();
                let col = lin(cols[rng.int(0, 3) as usize]) * 1.15;
                prism(&mut mb, Vec3::new(a.cos() * out * 1.6, -0.3, a.sin() * out * 1.6), dir, h, h * rng.range(0.09, 0.14) + 0.1, col, &mut rng);
            }
            for _ in 0..4 {
                let a = rng.f() * std::f32::consts::TAU;
                pebble(&mut mb, Vec3::new(a.cos() * 2.2, 0.0, a.sin() * 2.2), rng.range(0.3, 0.6), lin(0xb8a8c8), &mut rng);
            }
        }
        PropKind::TreeFern => {
            let h = rng.range(2.5, 5.0);
            let bark = lin(0x4a3424);
            let lean = Vec3::new(rng.range(-0.25, 0.25), 1.0, rng.range(-0.25, 0.25)).normalize();
            crate::paint::flora::tube(&mut mb, &[Vec3::ZERO, lean * h * 0.5 + Vec3::new(0.1, 0.0, 0.0), lean * h], |t| 0.22 * (1.2 - 0.4 * t), 7, 0.8, v3(bark), &mut rng, 0.25);
            let top = lean * h;
            let lo = lin(0x1a4a18);
            let hi = [lin(0x6ab030), lin(0x8ac838), lin(0x5a9a2a)][rng.int(0, 2) as usize];
            let n = rng.int(8, 11);
            for i in 0..n {
                let a = i as f32 / n as f32 * std::f32::consts::TAU + rng.f() * 0.4;
                let l = rng.range(2.2, 3.4);
                let up = rng.range(0.4, 1.0);
                let d = Vec3::new(a.cos(), 0.0, a.sin());
                let pts = [top, top + d * l * 0.3 + Vec3::Y * up, top + d * l * 0.65 + Vec3::Y * up * 0.9, top + d * l - Vec3::Y * up * 0.3];
                blade(&mut mb, &pts, |t| 0.32 * (t * 3.0).min(1.0) * (1.0 - t).powf(0.6) + 0.02, lo, hi);
            }
            // (a curled fiddlehead or two in the middle)
            mb.add_solid(&ico(0.18, 1), Transform::from_translation(top + Vec3::Y * 0.25), lin(0x8ac040));
        }
        PropKind::AstralShard => {
            let cols: [u32; 3] = [0x9a6aff, 0x6a8aff, 0xe0a0ff];
            let n = rng.int(3, 6);
            for i in 0..n {
                let out = if i == 0 { 0.0 } else { rng.range(0.25, 0.8) };
                let a = rng.f() * std::f32::consts::TAU;
                let h = 2.6 * (1.0 - 0.55 * out) * rng.range(0.6, 1.0);
                let dir = Vec3::new(a.cos() * out, 1.0, a.sin() * out).normalize();
                prism(&mut mb, Vec3::new(a.cos() * out * 0.8, -0.1, a.sin() * out * 0.8), dir, h, h * 0.13 + 0.05, lin(cols[rng.int(0, 2) as usize]) * 2.0, &mut rng);
            }
            pebble(&mut mb, Vec3::ZERO, 0.5, lin(0x2a2440), &mut rng);
        }
        PropKind::Pebbles => {
            let c = lin(0x9a948a);
            for _ in 0..rng.int(3, 6) {
                pebble(&mut mb, Vec3::new(rng.range(-0.8, 0.8), 0.0, rng.range(-0.8, 0.8)), rng.range(0.12, 0.38), c, &mut rng);
            }
        }
    }
    mb
}

/// The kinds of tree, each made of touches of a brush (see `paint::flora`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TreeKind {
    Green,
    Warm,
    Forest,
    Autumn,
    Pine,
    SnowPine,
    BushGreen,
    BushWarm,
    Dead,
    Birch,
    Blossom,
    Red,
    Willow,
    Thorn,
    Giant,
    /// a dead tree bleached grey
    Bleached,
    BushBlossom,
}

impl TreeKind {
    pub const ALL: [TreeKind; 17] = [
        TreeKind::Green,
        TreeKind::Warm,
        TreeKind::Forest,
        TreeKind::Autumn,
        TreeKind::Pine,
        TreeKind::SnowPine,
        TreeKind::BushGreen,
        TreeKind::BushWarm,
        TreeKind::Dead,
        TreeKind::Birch,
        TreeKind::Blossom,
        TreeKind::Red,
        TreeKind::Willow,
        TreeKind::Thorn,
        TreeKind::Giant,
        TreeKind::Bleached,
        TreeKind::BushBlossom,
    ];
    pub fn variants(self) -> u32 {
        match self {
            TreeKind::Green | TreeKind::Forest => 6,
            TreeKind::Pine | TreeKind::SnowPine => 5,
            TreeKind::Warm | TreeKind::Dead | TreeKind::Birch | TreeKind::Bleached | TreeKind::Autumn | TreeKind::Blossom => 4,
            _ => 3,
        }
    }
    pub fn is_bush(self) -> bool {
        matches!(self, TreeKind::BushGreen | TreeKind::BushWarm | TreeKind::BushBlossom)
    }
    pub fn is_dead(self) -> bool {
        matches!(self, TreeKind::Dead | TreeKind::Bleached)
    }
    /// Another kind in this one's place, here and there, by where it stands (no dice thrown for it).
    pub fn varied(self, zone: ZoneId, x: f32, z: f32) -> TreeKind {
        use TreeKind::*;
        let h = hash2((x * 3.0) as i32, (z * 3.0) as i32, 5501);
        let grove = value_noise(x * 0.011, z * 0.011, 5503);
        match (zone, self) {
            (ZoneId::Meadow, Green | Warm) if grove > 0.6 && h < 0.75 => Birch,
            (ZoneId::Meadow, Green | Warm) if h > 0.92 => Blossom,
            (ZoneId::Meadow, BushGreen | BushWarm) if h > 0.6 => BushBlossom,
            (ZoneId::Forest, Forest | Green) if h > 0.96 => Red,
            (ZoneId::Forest, Forest | Green) if grove > 0.66 && h < 0.5 => Birch,
            (ZoneId::Forest, Green) if h < 0.12 => Giant,
            (ZoneId::Autumn, Autumn) if h > 0.75 => Red,
            (ZoneId::Autumn, Autumn | Warm) if grove > 0.7 && h < 0.4 => Birch,
            (ZoneId::Coast, Warm) if h < 0.55 => Birch,
            (ZoneId::Moor, Dead) => Bleached,
            (ZoneId::Moor, Forest) if h < 0.65 => Willow,
            (ZoneId::Lake, Green | Warm) if h < 0.5 => Willow,
            (ZoneId::Blossom, Green | Warm) if h < 0.8 => Blossom,
            (ZoneId::Blossom, BushGreen | BushWarm) => BushBlossom,
            (ZoneId::Mountain, Pine) if h > 0.94 => Dead,
            _ => self,
        }
    }
    pub fn is_pine(self) -> bool {
        matches!(self, TreeKind::Pine | TreeKind::SnowPine)
    }
}

/// Where a tree stands.
pub struct TreeSpot {
    pub pos: Vec3,
    pub kind: TreeKind,
    pub variant: u32,
    pub scale: f32,
}

enum Pick {
    Tree(TreeKind),
    Rock(usize),
    Plain(PropKind),
}

/// Which props grow at a point (weights depend on zone & noise).
fn choose_prop(zone: ZoneId, n: f32, n2: f32, rng: &mut Rng) -> Option<Pick> {
    match zone {
        ZoneId::Meadow | ZoneId::Blossom => {
            let dens = smoothstep(0.52, 0.82, n);
            if rng.chance(0.02 + dens * 0.28) {
                return Some(Pick::Tree(if rng.chance(0.6) { TreeKind::Green } else { TreeKind::Warm }));
            }
            if rng.chance(0.07) {
                return Some(Pick::Tree(if rng.chance(0.6) { TreeKind::BushGreen } else { TreeKind::BushWarm }));
            }
            if rng.chance(0.03) {
                return Some(Pick::Rock(0));
            }
            if zone == ZoneId::Blossom && rng.chance(0.06) {
                return Some(Pick::Plain(PropKind::Spires));
            }
            None
        }
        ZoneId::Forest => {
            let dens = smoothstep(0.25, 0.6, n);
            if rng.chance(0.1 + dens * 0.4) {
                return Some(Pick::Tree(match rng.int(0, 9) {
                    0..=3 => TreeKind::Pine,
                    4..=8 => TreeKind::Forest,
                    _ => TreeKind::Green,
                }));
            }
            if rng.chance(0.12) {
                return Some(Pick::Plain(PropKind::Mushroom));
            }
            if rng.chance(0.08) {
                return Some(Pick::Tree(TreeKind::BushGreen));
            }
            if rng.chance(0.04) {
                return Some(Pick::Rock(0));
            }
            None
        }
        ZoneId::Autumn => {
            let dens = smoothstep(0.3, 0.65, n);
            if rng.chance(0.06 + dens * 0.36) {
                return Some(Pick::Tree(if rng.chance(0.75) { TreeKind::Autumn } else { TreeKind::Warm }));
            }
            if rng.chance(0.07) {
                return Some(Pick::Tree(TreeKind::BushWarm));
            }
            if rng.chance(0.06) {
                return Some(Pick::Plain(PropKind::Mushroom));
            }
            if rng.chance(0.03) {
                return Some(Pick::Rock(0));
            }
            None
        }
        ZoneId::Mountain => {
            if rng.chance(0.03 + smoothstep(0.55, 0.85, n) * 0.2) {
                return Some(Pick::Tree(TreeKind::Pine));
            }
            if rng.chance(0.1) {
                return Some(Pick::Rock(0));
            }
            if rng.chance(0.02 * n2) {
                return Some(Pick::Plain(PropKind::Crystal));
            }
            None
        }
        ZoneId::Frost => {
            let dens = smoothstep(0.4, 0.75, n);
            if rng.chance(0.05 + dens * 0.32) {
                return Some(Pick::Tree(TreeKind::SnowPine));
            }
            if rng.chance(0.1) {
                return Some(Pick::Rock(1));
            }
            if rng.chance(0.04 * n2) {
                return Some(Pick::Plain(PropKind::Crystal));
            }
            None
        }
        ZoneId::Coast => {
            if rng.chance(0.012 + smoothstep(0.6, 0.85, n) * 0.12) {
                return Some(Pick::Tree(if rng.chance(0.5) { TreeKind::Pine } else { TreeKind::Warm }));
            }
            if rng.chance(0.05) {
                return Some(Pick::Tree(TreeKind::BushWarm));
            }
            if rng.chance(0.05) {
                return Some(Pick::Rock(0));
            }
            if rng.chance(0.03 * n2) {
                return Some(Pick::Plain(PropKind::Reeds));
            }
            None
        }
        ZoneId::Moor => {
            let dens = smoothstep(0.35, 0.7, n);
            if rng.chance(0.04 + dens * 0.12) {
                return Some(Pick::Tree(match rng.int(0, 9) {
                    0..=3 => TreeKind::Dead,
                    4..=7 => TreeKind::Forest,
                    _ => TreeKind::Pine,
                }));
            }
            if rng.chance(0.16) {
                return Some(Pick::Plain(PropKind::Reeds));
            }
            if rng.chance(0.08) {
                return Some(Pick::Plain(PropKind::Mushroom));
            }
            if rng.chance(0.03) {
                return Some(Pick::Rock(0));
            }
            None
        }
        ZoneId::Lake => {
            if rng.chance(0.03 + smoothstep(0.6, 0.85, n) * 0.1) {
                return Some(Pick::Tree(if rng.chance(0.5) { TreeKind::Green } else { TreeKind::Warm }));
            }
            if rng.chance(0.04) {
                return Some(Pick::Rock(0));
            }
            if rng.chance(0.08) {
                return Some(Pick::Plain(PropKind::Reeds));
            }
            None
        }
        ZoneId::Farm | ZoneId::Village | ZoneId::Under | ZoneId::Indoor => None,
    }
}

/// Places where nothing wild grows: the farm, the village, before the gates, the pier.
pub fn excluded(p: Vec2) -> bool {
    if super::terrain::farm_inside(p) > -10.0 {
        return true;
    }
    if p.distance(VILLAGE) < VILLAGE_R + 6.0 {
        return true;
    }
    for g in GATES {
        if p.distance(g.pos) < 16.0 {
            return true;
        }
    }
    p.distance(PIER) < 14.0
}

#[derive(Clone)]
pub struct ChunkProps {
    pub origin: Vec3,
    /// painted rock: grey, snowy, dark
    pub rock: [MeshBuf; 3],
    /// plain painted things (mushrooms, crystals, reeds)
    pub plain: MeshBuf,
}

const ROCK_TINTS: [[u32; 4]; 3] = [
    [0xb4aea4, 0xa8a298, 0xc0b8aa, 0x9c988f],
    [0xa8b4c4, 0x98a6b8, 0xb8c2d0, 0x8c98aa],
    [0x6a5e58, 0x5e5450, 0x766860, 0x544c48],
];

fn tint(hex: u32) -> Vec3 {
    let l = lin_hex(hex);
    Vec3::new(l.red, l.green, l.blue)
}

/// Generate all vegetation and rocks. Trees come back as spots (drawn from shared painted prototypes); rocks and
/// small things are merged per terrain chunk. Also fills colliders.
pub fn generate(terrain: &Terrain, colliders: &mut Colliders, density: f32) -> (Vec<ChunkProps>, Vec<TreeSpot>) {
    let chunks = (GRID - 1) / CHUNK_CELLS;
    let chunk_size = CHUNK_CELLS as f32 * CELL;
    let plain_kinds = [
        PropKind::Crystal, PropKind::Mushroom, PropKind::Reeds, PropKind::Fern, PropKind::Stump, PropKind::Log, PropKind::Spires, PropKind::Pebbles,
        PropKind::Broadleaf, PropKind::Toadstool, PropKind::IceShard, PropKind::Drift,
    ];
    const VARIANTS: usize = 6;
    let mut variants: Vec<(PropKind, Vec<MeshBuf>)> = Vec::new();
    for k in plain_kinds {
        let v = (0..VARIANTS as u32).map(|s| prop_mesh(k, s + k as u32 * 31)).collect();
        variants.push((k, v));
    }
    let get = |k: PropKind, i: usize| -> &MeshBuf { &variants.iter().find(|(kk, _)| *kk == k).unwrap().1[i % VARIANTS] };

    let mut out = Vec::new();
    let mut trees = Vec::new();
    let mut rng = Rng::new(424242);
    let spacing = 7.6 / density.sqrt();
    for cz in 0..chunks {
        for cx in 0..chunks {
            let origin = Vec3::new(cx as f32 * chunk_size - WORLD_HALF, 0.0, cz as f32 * chunk_size - WORLD_HALF);
            let mut rock: [MeshBuf; 3] = Default::default();
            let mut plain = MeshBuf::default();
            let steps = (chunk_size / spacing) as i32;
            for iz in 0..steps {
                for ix in 0..steps {
                    let x = origin.x + (ix as f32 + rng.f()) * spacing;
                    let z = origin.z + (iz as f32 + rng.f()) * spacing;
                    let p = Vec2::new(x, z);
                    let h = terrain.height(x, z);
                    if h < 0.6 || excluded(p) {
                        if h > -0.2 && h < 0.8 && rng.chance(0.3) && !excluded(p) {
                            let m = get(PropKind::Reeds, rng.int(0, 3) as usize);
                            plain.append(&m.transformed(Transform::from_xyz(x - origin.x, h, z - origin.z)));
                        }
                        continue;
                    }
                    if road_distance(p) < ROAD_HALF_WIDTH + 2.5 {
                        continue;
                    }
                    let zone = terrain.zone(x, z);
                    let nrm = terrain.normal(x, z);
                    if nrm.y < 0.78 {
                        if rng.chance(0.15) {
                            let k = if zone == ZoneId::Frost { 1 } else { 0 };
                            let s = rng.range(0.8, 2.2);
                            let t = tint(ROCK_TINTS[k][rng.int(0, 3) as usize]);
                            boulder(&mut rock[k], Vec3::new(x - origin.x, h + s * 0.05, z - origin.z), s, t, &mut rng);
                        }
                        continue;
                    }
                    let n = value_noise(x * 0.02, z * 0.02, 901);
                    let n2 = value_noise(x * 0.05, z * 0.05, 907);
                    match choose_prop(zone, n, n2, &mut rng) {
                        Some(Pick::Tree(kind)) => {
                            let scale = rng.range(0.82, 1.18);
                            let variant = rng.int(0, kind.variants() as i32 - 1) as u32;
                            let kind = kind.varied(zone, x, z);
                            let variant = variant % kind.variants();
                            let clear = if kind.is_pine() { 3.5 } else if kind.is_bush() || kind.is_dead() { 0.0 } else { 5.5 * scale };
                            if road_distance(p) < ROAD_HALF_WIDTH + 2.5 + clear {
                                continue;
                            }
                            trees.push(TreeSpot { pos: Vec3::new(x, h, z), kind, variant, scale });
                            if !kind.is_bush() {
                                colliders.add(p, if kind.is_dead() { 0.45 } else { 0.55 } * scale);
                            }
                        }
                        Some(Pick::Rock(k)) => {
                            let s = rng.range(0.6, 1.8);
                            let t = tint(ROCK_TINTS[k][rng.int(0, 3) as usize]);
                            boulder(&mut rock[k], Vec3::new(x - origin.x, h + s * 0.05, z - origin.z), s, t, &mut rng);
                            if s > 0.9 {
                                colliders.add(p, s * 0.85);
                            }
                        }
                        Some(Pick::Plain(kind)) => {
                            let scale = rng.range(0.8, 1.25);
                            let kind = match (zone, kind) {
                                (ZoneId::Moor | ZoneId::Autumn, PropKind::Mushroom) if hash2(x as i32, z as i32, 5507) < 0.5 => PropKind::Toadstool,
                                (_, k) => k,
                            };
                            let m = get(kind, rng.int(0, 3) as usize);
                            let tf = Transform::from_xyz(x - origin.x, h - 0.1, z - origin.z).with_rotation(Quat::from_rotation_y(rng.f() * std::f32::consts::TAU)).with_scale(Vec3::splat(scale));
                            plain.append(&m.transformed(tf));
                            if kind == PropKind::Crystal {
                                colliders.add(p, 0.6 * scale);
                            }
                        }
                        None => {}
                    }
                }
            }
            // the small things between: ferns, stumps, fallen wood, spires of flowers (dice of their own)
            let mut ur = Rng::new(0x5EED_0000 + (cz as u64) * 4099 + cx as u64);
            let ustep = 6.0 / density.sqrt();
            let usteps = (chunk_size / ustep) as i32;
            for iz in 0..usteps {
                for ix in 0..usteps {
                    let x = origin.x + (ix as f32 + ur.f()) * ustep;
                    let z = origin.z + (iz as f32 + ur.f()) * ustep;
                    let (roll, pick, turn, scale) = (ur.f(), ur.f(), ur.f() * std::f32::consts::TAU, ur.range(0.8, 1.3));
                    let p = Vec2::new(x, z);
                    let h = terrain.height(x, z);
                    if h < 0.7 || road_distance(p) < ROAD_HALF_WIDTH + 1.8 || terrain.normal(x, z).y < 0.82 || excluded(p) {
                        continue;
                    }
                    let patch = smoothstep(0.35, 0.7, value_noise(x * 0.045, z * 0.045, 5521));
                    let pick_of = |list: &[(PropKind, f32)]| -> Option<PropKind> {
                        let total: f32 = list.iter().map(|l| l.1).sum();
                        let mut t = pick * total;
                        for (k, w) in list {
                            if t < *w {
                                return Some(*k);
                            }
                            t -= w;
                        }
                        None
                    };
                    use PropKind::*;
                    let (chance, list): (f32, &[(PropKind, f32)]) = match terrain.zone(x, z) {
                        ZoneId::Meadow => (0.03 + 0.07 * patch, &[(Spires, 5.0), (Pebbles, 2.0), (Stump, 1.0), (Log, 0.7), (Fern, 1.5)]),
                        ZoneId::Blossom => (0.05 + 0.1 * patch, &[(Spires, 8.0), (Fern, 1.0), (Pebbles, 1.0)]),
                        ZoneId::Forest => (0.06 + 0.14 * patch, &[(Fern, 7.0), (Log, 1.5), (Stump, 1.5), (Toadstool, 1.5), (Pebbles, 1.0), (Broadleaf, 1.5)]),
                        ZoneId::Autumn => (0.05 + 0.1 * patch, &[(Fern, 3.0), (Log, 1.5), (Stump, 1.5), (Toadstool, 2.5), (Spires, 1.0)]),
                        ZoneId::Mountain => (0.04 + 0.06 * patch, &[(Pebbles, 5.0), (Fern, 1.0), (Stump, 0.5)]),
                        ZoneId::Frost => (0.04 + 0.06 * patch, &[(IceShard, 3.0), (Pebbles, 2.0), (Drift, 0.6)]),
                        ZoneId::Coast => (0.04 + 0.07 * patch, &[(Drift, 3.0), (Pebbles, 3.0), (Spires, 1.0), (Fern, 0.6)]),
                        ZoneId::Moor => (0.05 + 0.09 * patch, &[(Fern, 3.0), (Log, 2.0), (Stump, 1.5), (Toadstool, 2.0)]),
                        ZoneId::Lake => (0.04, &[(Pebbles, 3.0), (Drift, 1.0), (Fern, 1.0)]),
                        ZoneId::Farm | ZoneId::Village | ZoneId::Under | ZoneId::Indoor => (0.0, &[]),
                    };
                    if roll >= chance {
                        continue;
                    }
                    let Some(kind) = pick_of(list) else { continue };
                    let m = get(kind, (pick * 977.0) as usize);
                    plain.append(&m.transformed(Transform::from_xyz(x - origin.x, h - 0.04, z - origin.z).with_rotation(Quat::from_rotation_y(turn)).with_scale(Vec3::splat(scale))));
                }
            }
            out.push(ChunkProps { origin, rock, plain });
        }
    }
    // the trees the village planted round its square, and the old oak by the farmhouse
    for (k, p) in village_trees().into_iter().enumerate() {
        let kind = match k % 4 {
            0 => TreeKind::Blossom,
            1 => TreeKind::Green,
            2 => TreeKind::Birch,
            _ => TreeKind::Warm,
        };
        let h = terrain.height(p.x, p.y);
        let scale = 0.9 + 0.2 * hash2(k as i32, 3, 5531);
        trees.push(TreeSpot { pos: Vec3::new(p.x, h, p.y), kind, variant: (k as u32 * 7 + 3) % kind.variants(), scale });
        colliders.add(p, 0.55 * scale);
    }
    (out, trees)
}

/// Where the village's own trees stand: a ring round the square, gaps toward the roads.
pub fn village_trees() -> Vec<Vec2> {
    let mut v = Vec::new();
    for i in 0..14 {
        let a = i as f32 / 14.0 * std::f32::consts::TAU + 0.2;
        let p = VILLAGE + Vec2::from_angle(a) * (VILLAGE_R - 6.0);
        if road_distance(p) > ROAD_HALF_WIDTH + 6.0 {
            v.push(p);
        }
    }
    // by the farmhouse
    v.push(HOUSE_POS + Vec2::new(-14.0, -6.0));
    v.push(HOUSE_POS + Vec2::new(16.0, -9.0));
    v
}

#[cfg(test)]
mod camera_tests {
    use super::*;

    #[test]
    fn houses_block_the_view_only_where_they_are() {
        let mut cr = Crowns::default();
        cr.add_house(Vec2::ZERO, 5.0, -2.0, 12.0);
        // (from out in the street, looking across the house: blocked)
        assert!(cr.first_block(Vec3::new(9.0, 1.0, 0.0), Vec3::NEG_X, 20.0).is_some());
        // (looking away from the house: free)
        assert!(cr.first_block(Vec3::new(9.0, 1.0, 0.0), Vec3::X, 20.0).is_none());
        // (standing at the wall, inside the rough circle, looking away: free; looking in: blocked)
        assert!(cr.first_block(Vec3::new(4.5, 1.0, 0.0), Vec3::new(1.0, 0.6, 0.0).normalize(), 20.0).is_none());
        assert!(cr.first_block(Vec3::new(4.5, 1.0, 0.0), Vec3::NEG_X, 20.0).is_some());
        // (high over the roof: free)
        assert!(cr.first_block(Vec3::new(9.0, 13.0, 0.0), Vec3::NEG_X, 20.0).is_none());
        // (leaves never block)
        let mut trees = Crowns::default();
        trees.add_leaves(Vec2::ZERO, 5.0, 2.0);
        assert!(trees.first_block(Vec3::new(9.0, 3.0, 0.0), Vec3::NEG_X, 20.0).is_none());
    }
}
