//! The sky dome and the ranges beyond the sea.
//!
//! The ranges (rings of painted mountain silhouettes, one behind another, to one snow-capped mountain) and the smooth
//! noise are ported from Small Magic by Patch (src/meadow/world.js, src/noise.js, MIT licence, version 2.2.1).

use super::ATTR_DAT;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use std::f32::consts::TAU;

/// Perlin noise, about -1..1 (Small Magic's `noise`).
pub struct Perlin {
    perm: [u8; 512],
}

impl Perlin {
    pub fn new() -> Self {
        let mut s: u32 = 20261110;
        let mut p: Vec<u8> = (0..=255u8).collect();
        for i in (1..256usize).rev() {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            let j = (s % (i as u32 + 1)) as usize;
            p.swap(i, j);
        }
        let mut perm = [0u8; 512];
        for i in 0..512 {
            perm[i] = p[i & 255];
        }
        Perlin { perm }
    }

    pub fn noise(&self, x: f32, y: f32) -> f32 {
        let fade = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
        let grad = |h: u8, x: f32, y: f32| (if h & 1 != 0 { -x } else { x }) + (if h & 2 != 0 { -y } else { y });
        let xi = (x.floor() as i32 & 255) as usize;
        let yi = (y.floor() as i32 & 255) as usize;
        let x = x - x.floor();
        let y = y - y.floor();
        let u = fade(x);
        let v = fade(y);
        let p = &self.perm;
        let a = p[xi] as usize + yi;
        let b = p[xi + 1] as usize + yi;
        let l = |p: f32, q: f32, t: f32| p + (q - p) * t;
        l(l(grad(p[a], x, y), grad(p[b], x - 1.0, y), u), l(grad(p[a + 1], x, y - 1.0), grad(p[b + 1], x - 1.0, y - 1.0), u), v) * 1.4
    }
}

impl Default for Perlin {
    fn default() -> Self {
        Self::new()
    }
}

/// A sphere seen from inside (it follows the eye).
pub fn sky_mesh() -> Mesh {
    Sphere::new(1.0).mesh().uv(48, 24)
}

/// The ranges past the sea: four rings, each further, higher and bluer, the last with the mountain on it.
pub fn ranges_mesh() -> Mesh {
    let n = Perlin::new();
    struct Range {
        far: f32,
        lo: f32,
        hi: f32,
        f: f32,
        pig: u32,
        s: f32,
        wood: f32,
        peak: bool,
    }
    let ranges = [
        Range { far: 1650.0, lo: 1.6, hi: 4.6, f: 2.4, pig: 0x2f8a52, s: 3.0, wood: 1.0, peak: false },
        Range { far: 2050.0, lo: 2.8, hi: 6.5, f: 2.0, pig: 0x3f7fa0, s: 11.0, wood: 0.5, peak: false },
        Range { far: 2600.0, lo: 4.2, hi: 9.0, f: 1.7, pig: 0x5f86c8, s: 19.0, wood: 0.0, peak: false },
        Range { far: 3300.0, lo: 5.5, hi: 10.0, f: 1.4, pig: 0x8fa8e0, s: 29.0, wood: 0.0, peak: true },
    ];
    let seg = 720;
    let mut pos = Vec::new();
    let mut col = Vec::new();
    let mut dat = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    for r in &ranges {
        let first = pos.len() as u32;
        let pig = crate::util::lin_hex(r.pig);
        for i in 0..=seg {
            let a = i as f32 / seg as f32 * TAU;
            let (sa, ca) = a.sin_cos();
            let sw = (0.5 + 0.55 * n.noise(ca * r.f + r.s, sa * r.f + r.s * 1.7) + 0.26 * n.noise(ca * r.f * 2.9 + r.s * 3.0, sa * r.f * 2.9) + 0.08 * n.noise(ca * r.f * 8.0 + 5.0, sa * r.f * 8.0 + r.s)).clamp(0.0, 1.0);
            let mut deg = r.lo + (r.hi - r.lo) * sw;
            // the mountain: to the north, a little west of the way the sun is
            if r.peak {
                let da = (a + 1.86).sin().atan2((a + 1.86).cos());
                deg += 12.0 * (-((da.abs() / 0.2).powf(1.5))).exp() * (0.92 + 0.12 * n.noise(a * 30.0, 3.0)) + 6.0 * (-(((da - 0.4).abs() / 0.14).powf(1.6))).exp();
            }
            let top = r.far * (deg.to_radians()).tan();
            pos.push([ca * r.far, top, sa * r.far]);
            pos.push([ca * r.far, -40.0, sa * r.far]);
            for k in 0..2 {
                col.push([pig.red, pig.green, pig.blue, 1.0]);
                dat.push([a, k as f32, top, r.wood + if r.peak { 10.0 } else { 0.0 }]);
            }
            if i > 0 {
                let p = first + (i as u32 - 1) * 2;
                idx.extend_from_slice(&[p, p + 2, p + 1, p + 1, p + 2, p + 3]);
            }
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
        .with_inserted_attribute(ATTR_DAT, dat)
        .with_inserted_indices(Indices::U32(idx))
}
