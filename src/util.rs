//! Small math helpers: deterministic noise, RNG, easing.

use bevy::prelude::*;

#[inline]
pub fn hash_u32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x
}

#[inline]
pub fn hash2(x: i32, z: i32, seed: u32) -> f32 {
    let h = hash_u32((x as u32).wrapping_mul(0x9E37_79B1) ^ hash_u32((z as u32).wrapping_add(seed.wrapping_mul(0x85eb_ca6b))));
    (h & 0x00FF_FFFF) as f32 / 16_777_215.0
}

#[inline]
fn smooth(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// Value noise in [0,1].
pub fn value_noise(x: f32, z: f32, seed: u32) -> f32 {
    let xi = x.floor();
    let zi = z.floor();
    let fx = smooth(x - xi);
    let fz = smooth(z - zi);
    let (xi, zi) = (xi as i32, zi as i32);
    let a = hash2(xi, zi, seed);
    let b = hash2(xi + 1, zi, seed);
    let c = hash2(xi, zi + 1, seed);
    let d = hash2(xi + 1, zi + 1, seed);
    let ab = a + (b - a) * fx;
    let cd = c + (d - c) * fx;
    ab + (cd - ab) * fz
}

/// Fractal brownian motion, result roughly in [-1,1].
pub fn fbm(x: f32, z: f32, octaves: u32, seed: u32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 1.0;
    let mut freq = 1.0;
    let mut norm = 0.0;
    for o in 0..octaves {
        sum += (value_noise(x * freq, z * freq, seed.wrapping_add(o * 131)) * 2.0 - 1.0) * amp;
        norm += amp;
        amp *= 0.5;
        freq *= 2.03;
    }
    sum / norm
}

pub fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Distance from point p to segment ab (2D, xz).
pub fn dist_to_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
    (a + ab * t).distance(p)
}

/// Small fast PCG-ish RNG.
#[derive(Resource, Clone)]
pub struct Rng(pub u64);

impl Default for Rng {
    fn default() -> Self {
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1234567);
        Rng(t | 1)
    }
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407) | 1)
    }
    pub fn next_u32(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let x = ((self.0 >> 18) ^ self.0) >> 27;
        let rot = (self.0 >> 59) as u32;
        (x as u32).rotate_right(rot)
    }
    /// [0,1)
    pub fn f(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / 16_777_216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn int(&mut self, a: i32, b_inclusive: i32) -> i32 {
        if b_inclusive <= a {
            return a;
        }
        a + (self.next_u32() % ((b_inclusive - a + 1) as u32)) as i32
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
    pub fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[(self.next_u32() as usize) % v.len()]
    }
    pub fn in_circle(&mut self, r: f32) -> Vec2 {
        let a = self.f() * std::f32::consts::TAU;
        let d = self.f().sqrt() * r;
        Vec2::new(a.cos() * d, a.sin() * d)
    }
}

pub fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

pub fn ease_out_back(t: f32) -> f32 {
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + c3 * t * t * t + c1 * t * t
}

pub fn srgb_hex(hex: u32) -> Color {
    Color::srgb_u8(((hex >> 16) & 0xff) as u8, ((hex >> 8) & 0xff) as u8, (hex & 0xff) as u8)
}

pub fn lin_hex(hex: u32) -> LinearRgba {
    srgb_hex(hex).to_linear()
}

/// Copper → "2 Gold 3 Silber 5 Kupfer" style string (omits zero leading units).
pub fn money_str(copper: u64) -> String {
    let g = copper / 10_000;
    let s = (copper / 100) % 100;
    let c = copper % 100;
    let mut parts = Vec::new();
    if g > 0 {
        parts.push(format!("{g} Gold"));
    }
    if s > 0 || g > 0 {
        parts.push(format!("{s} Silber"));
    }
    if c > 0 || parts.is_empty() {
        parts.push(format!("{c} Kupfer"));
    }
    parts.join(" ")
}

/// Angle wrap to [-PI, PI].
pub fn wrap_angle(a: f32) -> f32 {
    let mut a = a % std::f32::consts::TAU;
    if a > std::f32::consts::PI {
        a -= std::f32::consts::TAU;
    } else if a < -std::f32::consts::PI {
        a += std::f32::consts::TAU;
    }
    a
}

pub fn yaw_to(from: Vec3, to: Vec3) -> f32 {
    let d = to - from;
    d.x.atan2(d.z)
}

pub fn flat(v: Vec3) -> Vec2 {
    Vec2::new(v.x, v.z)
}
