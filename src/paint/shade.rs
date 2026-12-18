//! The shadows of trees and houses, laid into one picture of the land when the world is made (0.5 m to a point).
//! The sun does not move, so they never need doing again; every painted thing reads them.

use super::sun_dir;
use bevy::asset::RenderAssetUsages;
use bevy::image::{Image, ImageSampler};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

pub const SHADE_N: usize = 2048;
const HALF: f32 = crate::world::layout::WORLD_HALF;
const TEXEL: f32 = 2.0 * HALF / SHADE_N as f32;

/// Something that throws a shadow.
pub enum Caster {
    /// a crown: its middle, how far it reaches, and how far up from the ground its middle is
    Crown { at: Vec2, r: f32, up: f32, density: f32 },
    /// a trunk or post: its foot, how thick, how tall
    Stem { at: Vec2, r: f32, h: f32 },
    /// a house: its foot (a round of this radius), how tall
    Block { at: Vec2, r: f32, h: f32 },
}

pub struct ShadeMap {
    pub data: Vec<u8>,
}

fn hash(x: i32, y: i32) -> f32 {
    crate::util::hash2(x, y, 977)
}

impl ShadeMap {
    pub fn new() -> Self {
        ShadeMap { data: vec![255; SHADE_N * SHADE_N] }
    }

    fn texel(p: Vec2) -> (i32, i32) {
        (((p.x + HALF) / TEXEL) as i32, ((p.y + HALF) / TEXEL) as i32)
    }

    fn put(&mut self, x: i32, y: i32, sun: f32) {
        if x < 0 || y < 0 || x >= SHADE_N as i32 || y >= SHADE_N as i32 {
            return;
        }
        let i = y as usize * SHADE_N + x as usize;
        let v = (sun.clamp(0.0, 1.0) * 255.0) as u8;
        if v < self.data[i] {
            self.data[i] = v;
        }
    }

    pub fn cast(&mut self, c: &Caster) {
        let s = sun_dir();
        // which way shadows fall along the ground, and how far for each metre of height
        let away = -Vec2::new(s.x, s.z).normalize();
        let per_m = Vec2::new(s.x, s.z).length() / s.y;
        let side = Vec2::new(-away.y, away.x);
        match *c {
            Caster::Crown { at, r, up, density } => {
                let centre = at + away * up * per_m;
                let long = r / s.y.max(0.2);
                let reach = long.max(r) + 1.0;
                let (x0, y0) = Self::texel(centre - Vec2::splat(reach));
                let (x1, y1) = Self::texel(centre + Vec2::splat(reach));
                for y in y0..=y1 {
                    for x in x0..=x1 {
                        let p = Vec2::new((x as f32 + 0.5) * TEXEL - HALF, (y as f32 + 0.5) * TEXEL - HALF);
                        let d = p - centre;
                        let u = d.dot(away) / long;
                        let v = d.dot(side) / r;
                        let e = (u * u + v * v).sqrt();
                        if e >= 1.05 {
                            continue;
                        }
                        // (light comes through a crown here and there: its shadow is dappled, and soft at its edge)
                        let dapple = 0.82 + 0.18 * hash(x / 2, y / 2);
                        let a = (1.0 - crate::util::smoothstep(0.55, 1.05, e)) * density * dapple;
                        self.put(x, y, 1.0 - a);
                    }
                }
            }
            Caster::Stem { at, r, h } | Caster::Block { at, r, h } => {
                let block = matches!(c, Caster::Block { .. });
                let end = at + away * h * per_m;
                let lo = at.min(end) - Vec2::splat(r + 1.0);
                let hi = at.max(end) + Vec2::splat(r + 1.0);
                let (x0, y0) = Self::texel(lo);
                let (x1, y1) = Self::texel(hi);
                let seg = end - at;
                let l2 = seg.length_squared().max(1e-4);
                for y in y0..=y1 {
                    for x in x0..=x1 {
                        let p = Vec2::new((x as f32 + 0.5) * TEXEL - HALF, (y as f32 + 0.5) * TEXEL - HALF);
                        let t = ((p - at).dot(seg) / l2).clamp(0.0, 1.0);
                        let d = p.distance(at + seg * t);
                        // (a house's own floor is not in its shadow: only what lies beyond its walls)
                        if block && p.distance(at) < r * 0.85 {
                            continue;
                        }
                        let edge = if block { 0.9 } else { 0.35 };
                        let a = 1.0 - crate::util::smoothstep(r - edge * 0.5, r + edge * 0.5, d);
                        if a <= 0.0 {
                            continue;
                        }
                        self.put(x, y, 1.0 - a * if block { 0.8 } else { 0.7 });
                    }
                }
            }
        }
    }

    pub fn image(self) -> Image {
        let mut img = Image::new(
            Extent3d { width: SHADE_N as u32, height: SHADE_N as u32, depth_or_array_layers: 1 },
            TextureDimension::D2,
            self.data,
            TextureFormat::R8Unorm,
            RenderAssetUsages::RENDER_WORLD,
        );
        img.sampler = ImageSampler::linear();
        img
    }
}

impl Default for ShadeMap {
    fn default() -> Self {
        Self::new()
    }
}
