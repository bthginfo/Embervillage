//! Procedural heightmap terrain with painted vertex colours (after Emberwake's `world/terrain.rs`, with the island of
//! Embervillage laid out in `layout.rs`).

use super::layout::*;
use crate::util::*;
use bevy::asset::RenderAssetUsages;
use bevy::image::{Image, ImageSampler};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

pub const CELL: f32 = 2.0;
pub const GRID: usize = (WORLD_HALF * 2.0 / CELL) as usize + 1; // vertices per side
pub const CHUNK_CELLS: usize = 32;

/// Sampled terrain data used by gameplay (ground height, zones) and rendering.
#[derive(Resource)]
pub struct Terrain {
    pub heights: Vec<f32>,
    pub colors: Vec<[f32; 3]>,
    pub zones: Vec<u8>,
    pub road: Vec<f32>,
    /// What the land is, per point: r bare earth (roads, yards), g shore, b flowers, a how well grass grows.
    pub kind: Vec<[u8; 4]>,
    /// The four kinds of land's weights per point (meadow, forest, autumn, frost).
    pub zone_w: Vec<[u8; 4]>,
}

impl Terrain {
    #[inline]
    fn idx(ix: usize, iz: usize) -> usize {
        iz * GRID + ix
    }

    fn grid_coords(x: f32, z: f32) -> (f32, f32) {
        ((x + WORLD_HALF) / CELL, (z + WORLD_HALF) / CELL)
    }

    /// Bilinear terrain height (matches the rendered mesh closely). Under the earth and indoors the floor is at 0.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        if x > UNDER_X - 400.0 {
            return 0.0;
        }
        let (gx, gz) = Self::grid_coords(x, z);
        let gx = gx.clamp(0.0, (GRID - 1) as f32 - 0.001);
        let gz = gz.clamp(0.0, (GRID - 1) as f32 - 0.001);
        let ix = gx.floor() as usize;
        let iz = gz.floor() as usize;
        let fx = gx - ix as f32;
        let fz = gz - iz as f32;
        let h00 = self.heights[Self::idx(ix, iz)];
        let h10 = self.heights[Self::idx(ix + 1, iz)];
        let h01 = self.heights[Self::idx(ix, iz + 1)];
        let h11 = self.heights[Self::idx(ix + 1, iz + 1)];
        // match triangle split used by the mesh (diagonal 00-11)
        if fx > fz {
            h00 + (h10 - h00) * fx + (h11 - h10) * fz
        } else {
            h00 + (h01 - h00) * fz + (h11 - h01) * fx
        }
    }

    pub fn normal(&self, x: f32, z: f32) -> Vec3 {
        let e = 1.0;
        let hl = self.height(x - e, z);
        let hr = self.height(x + e, z);
        let hd = self.height(x, z - e);
        let hu = self.height(x, z + e);
        Vec3::new(hl - hr, 2.0 * e, hd - hu).normalize()
    }

    pub fn zone(&self, x: f32, z: f32) -> ZoneId {
        if x > UNDER_X - 400.0 {
            if crate::houseview::in_room(bevy::math::Vec2::new(x, z)) {
                return ZoneId::Indoor;
            }
            return ZoneId::Under;
        }
        let (gx, gz) = Self::grid_coords(x, z);
        let ix = (gx.round() as isize).clamp(0, GRID as isize - 1) as usize;
        let iz = (gz.round() as isize).clamp(0, GRID as isize - 1) as usize;
        ZoneId::from_u8(self.zones[Self::idx(ix, iz)])
    }

    pub fn road_factor(&self, x: f32, z: f32) -> f32 {
        let (gx, gz) = Self::grid_coords(x, z);
        let ix = (gx.round() as isize).clamp(0, GRID as isize - 1) as usize;
        let iz = (gz.round() as isize).clamp(0, GRID as isize - 1) as usize;
        self.road[Self::idx(ix, iz)]
    }

    /// Can someone walk here? (not deep water, not off the map, not up a cliff)
    pub fn walkable(&self, x: f32, z: f32) -> bool {
        if x > UNDER_X - 400.0 {
            return true;
        }
        if x.abs() > WORLD_HALF - 8.0 || z.abs() > WORLD_HALF - 8.0 {
            return false;
        }
        if on_pier(x, z) {
            return true;
        }
        self.height(x, z) > WATER_Y - 0.6
    }
}

/// The pier: planks out over the water from the south coast.
pub fn on_pier(x: f32, z: f32) -> bool {
    (x - PIER.x).abs() < 2.2 && z > PIER.y - 4.0 && z < PIER.y + 40.0
}

/// Ground height including walkable structures (the pier).
pub fn ground_height(terrain: &Terrain, x: f32, z: f32) -> f32 {
    let h = terrain.height(x, z);
    if on_pier(x, z) {
        return h.max(0.9);
    }
    h
}

struct ZoneSample {
    /// the four kinds of land (meadow, forest, autumn, frost)
    weights: [f32; 4],
    /// each region of [`ZONE_CENTERS`]
    region: [f32; ZONE_CENTERS.len()],
    nearest: usize,
    edge: f32,
}

impl ZoneSample {
    fn of(&self, z: ZoneId) -> f32 {
        ZONE_CENTERS.iter().zip(self.region.iter()).filter(|(c, _)| c.zone == z).map(|(_, w)| *w).sum()
    }
}

fn zone_sample(p: Vec2) -> ZoneSample {
    let warp = Vec2::new(fbm(p.x * 0.0032, p.y * 0.0032, 4, 11), fbm(p.x * 0.0032 + 9.1, p.y * 0.0032, 4, 17)) * 80.0;
    let q = p + warp;
    const N: usize = ZONE_CENTERS.len();
    let mut d = [0.0f32; N];
    for (i, zc) in ZONE_CENTERS.iter().enumerate() {
        // (the farm and the village keep to their own ground: no warp at their hearts)
        let reach = match zc.zone {
            ZoneId::Farm => -60.0,
            ZoneId::Village => -50.0,
            ZoneId::Lake => -20.0,
            _ => 0.0,
        };
        let qq = if matches!(zc.zone, ZoneId::Farm | ZoneId::Village) { p } else { q };
        d[i] = qq.distance(zc.center) + reach;
    }
    let mut order: [usize; N] = std::array::from_fn(|i| i);
    order.sort_by(|a, b| d[*a].partial_cmp(&d[*b]).unwrap());
    let d1 = d[order[0]];
    let d2 = d[order[1]];
    let mut region = [0.0f32; N];
    let mut sum = 0.0;
    for i in 0..N {
        let w = 1.0 / ((d[i] - d1) + 14.0).powi(3);
        region[i] = w;
        sum += w;
    }
    let mut weights = [0.0f32; 4];
    for i in 0..N {
        region[i] /= sum;
        weights[ZONE_CENTERS[i].zone.biome()] += region[i];
    }
    ZoneSample { weights, region, nearest: order[0], edge: d2 - d1 }
}

pub fn road_distance(p: Vec2) -> f32 {
    let mut best = f32::MAX;
    for road in ROADS {
        for w in road.windows(2) {
            best = best.min(dist_to_segment(p, w[0], w[1]));
        }
    }
    best
}

/// How far a point lies inside the farm's land: > 0 inside (metres to its edge), < 0 outside.
pub fn farm_inside(p: Vec2) -> f32 {
    let r = farm_rect();
    let dx = (p.x - r.min.x).min(r.max.x - p.x);
    let dz = (p.y - r.min.y).min(r.max.y - p.y);
    dx.min(dz)
}

/// The island's outline: 0 at its heart, 1 at the coast.
fn island_r(p: Vec2) -> f32 {
    let a = p.y.atan2(p.x);
    let wob = 0.06 * (a * 3.0 + 0.7).sin() + 0.04 * (a * 5.0 + 2.1).sin() + 0.03 * (a * 9.0).cos();
    // (a long bay in the south-west between the autumn grove and the coast)
    let bay = smoothstep(220.0, 40.0, p.distance(Vec2::new(-420.0, 900.0))) * 0.18;
    p.length() / ISLAND_R + wob + bay + 0.06 * fbm(p.x * 0.006, p.y * 0.006, 3, 5)
}

fn raw_height(p: Vec2, zs: &ZoneSample, road_d: f32) -> f32 {
    let mut base = 0.0;
    let mut hills = 0.0;
    for (i, zc) in ZONE_CENTERS.iter().enumerate() {
        base += zc.base * zs.region[i];
        hills += zc.hills * zs.region[i];
    }
    let road_m = smoothstep(ROAD_HALF_WIDTH + 14.0, ROAD_HALF_WIDTH, road_d);
    let n = fbm(p.x * 0.011, p.y * 0.011, 4, 3);
    let mut h = base + hills * n * (1.0 - road_m * 0.75);
    // small detail
    h += fbm(p.x * 0.05, p.y * 0.05, 2, 21) * 0.5;
    // soft ridges between regions (with passes where roads cross)
    let ridge = smoothstep(40.0, 0.0, zs.edge) * (6.0 + 6.0 * fbm(p.x * 0.02, p.y * 0.02, 3, 31));
    h += ridge * (1.0 - road_m * 0.96) * (1.0 - zs.of(ZoneId::Moor)) * (1.0 - zs.of(ZoneId::Coast));
    // the mountains: peaks of rock, higher toward the frost
    let mtn = zs.of(ZoneId::Mountain) + zs.of(ZoneId::Frost) * 1.3;
    if mtn > 0.01 {
        let m = fbm(p.x * 0.006 + 3.0, p.y * 0.006, 4, 41).max(0.0);
        h += mtn * m.powf(1.3) * 40.0 * (1.0 - road_m * 0.9);
    }
    // the moor: low and flat, dark pools between tussocks
    let moor_w = zs.of(ZoneId::Moor);
    if moor_w > 0.01 {
        let pool = smoothstep(-0.04, 0.26, fbm(p.x * 0.02 + 3.0, p.y * 0.02 + 5.0, 3, 91));
        let target = -0.5 - 0.25 * fbm(p.x * 0.08, p.y * 0.08, 2, 93).abs();
        h = lerp(h, target, moor_w * pool * (1.0 - road_m));
    }
    // the blossom hills: round and soft
    let bl = zs.of(ZoneId::Blossom);
    if bl > 0.01 {
        h += bl * ((p.x * 0.018).sin() * (p.y * 0.015).cos() * 0.5 + 0.5) * 6.0 * (1.0 - road_m);
    }
    // the lake's bowl, with a little island in it
    let (lc, lr) = LAKE;
    let dl = p.distance(lc) + fbm(p.x * 0.03, p.y * 0.03, 2, 61) * 12.0;
    h = lerp(h, -5.0, smoothstep(lr + 30.0, lr - 8.0, dl));
    h = lerp(h, 2.8, smoothstep(16.0, 8.0, p.distance(lc + Vec2::new(18.0, -12.0))));
    // a brook from the lake down past the farm to the sea in the west
    let brook = [Vec2::new(220.0, -200.0), Vec2::new(120.0, -150.0), Vec2::new(-80.0, -40.0), Vec2::new(-180.0, 10.0), Vec2::new(-330.0, 30.0), Vec2::new(-520.0, 80.0), Vec2::new(-700.0, 120.0), Vec2::new(-900.0, 170.0), Vec2::new(-1100.0, 200.0)];
    let mut bd = f32::MAX;
    for w in brook.windows(2) {
        bd = bd.min(dist_to_segment(p, w[0], w[1]));
    }
    let bw = 3.2 + 1.5 * fbm(p.x * 0.02, p.y * 0.02, 2, 71).abs();
    let bridge = road_m > 0.6;
    if !bridge {
        h = lerp(h, -1.2, smoothstep(bw + 3.0, bw - 0.5, bd));
    } else {
        h = lerp(h, h.min(3.0), smoothstep(bw + 4.0, bw, bd));
    }
    // the farm: level, a gentle tilt toward the brook
    let fi = farm_inside(p);
    let farm_level = 1.9 + (p.y - FARM_ORIGIN.y) * 0.003;
    h = lerp(h, farm_level, smoothstep(-26.0, 2.0, fi));
    // the farm's pond
    let (pc, pr) = FARM_POND;
    let dp = p.distance(pc) + fbm(p.x * 0.2, p.y * 0.2, 2, 63) * 0.8;
    h = lerp(h, -2.2, smoothstep(pr + 1.0, pr - 2.5, dp));
    // the village: a broad level plateau with the square in its middle
    h = lerp(h, 4.2, smoothstep(VILLAGE_R + 30.0, VILLAGE_R - 10.0, p.distance(VILLAGE)));
    // the gates below: a level place before each
    for g in GATES {
        let t = smoothstep(26.0, 10.0, p.distance(g.pos));
        let lvl = match g.id {
            GateId::Crypt => 2.4,
            _ => h.max(6.0),
        };
        h = lerp(h, lvl, t);
    }
    // the sea round the island
    let r = island_r(p);
    let coast = smoothstep(1.02, 0.86, r);
    // (beaches: the land comes down gently to the sea)
    let shore_k = smoothstep(0.98, 0.9, r);
    h = lerp(h * shore_k + 1.5 * (1.0 - shore_k), h, smoothstep(0.92, 0.8, r));
    lerp(-9.0, h, coast)
}

const BIOME_COLORS: [[u32; 4]; 4] = [
    // light, mid, dark, accent
    [0x9fd040, 0x58ae3c, 0x2f8a40, 0xe2e85a], // meadow
    [0x4f8f3a, 0x2f6e36, 0x1c4a30, 0x6a5a8a], // forest (purple moss accent)
    [0xd8a040, 0xc07028, 0x8a4a20, 0xe8c850], // autumn
    [0xf2f6fb, 0xdde6f2, 0xb8c8e0, 0x9fe6ff], // frost
];

fn paint(p: Vec2, h: f32, slope: f32, zs: &ZoneSample, road_d: f32) -> [f32; 3] {
    let mut col = Vec3::ZERO;
    let n1 = value_noise(p.x * 0.06, p.y * 0.06, 71);
    let n2 = value_noise(p.x * 0.013, p.y * 0.013, 73);
    for i in 0..4 {
        let w = zs.weights[i];
        if w < 0.001 {
            continue;
        }
        let pal = BIOME_COLORS[i];
        let light = lin_hex(pal[0]).to_vec3();
        let mid = lin_hex(pal[1]).to_vec3();
        let dark = lin_hex(pal[2]).to_vec3();
        let accent = lin_hex(pal[3]).to_vec3();
        let t = (n2 * 0.7 + n1 * 0.3).clamp(0.0, 1.0);
        let mut c = if t < 0.5 { dark.lerp(mid, t * 2.0) } else { mid.lerp(light, (t - 0.5) * 2.0) };
        let acc = smoothstep(0.78, 0.92, value_noise(p.x * 0.09 + 5.0, p.y * 0.09, 79));
        c = c.lerp(accent, acc * 0.35);
        col += c * w;
    }
    let rock = lin_hex(if zs.weights[3] > 0.5 { 0x8e98a8 } else { 0x9c988f }).to_vec3() * (0.8 + 0.3 * n1);
    col = col.lerp(rock, smoothstep(0.42, 0.62, slope));
    let road = lin_hex(0xb89060).to_vec3();
    let rm = smoothstep(ROAD_HALF_WIDTH + 1.2, ROAD_HALF_WIDTH - 1.0, road_d + n1 * 1.4);
    col = col.lerp(road, rm * 0.92);
    col = col.lerp(lin_hex(0x3c4a2c).to_vec3() * (0.8 + 0.4 * n1), zs.of(ZoneId::Moor) * 0.45);
    col = col.lerp(lin_hex(0xb8c878).to_vec3(), zs.of(ZoneId::Coast) * 0.3);
    if h < 1.4 {
        let sand = lin_hex(0xe0cf98).to_vec3();
        let sand = sand.lerp(lin_hex(0x2e2a20).to_vec3(), zs.of(ZoneId::Moor));
        col = col.lerp(sand, smoothstep(1.4, 0.4, h));
    }
    if h < -0.5 {
        col = col.lerp(lin_hex(0x3a6a70).to_vec3(), smoothstep(-0.5, -4.0, h));
    }
    [col.x, col.y, col.z]
}

pub fn generate() -> Terrain {
    let n = GRID * GRID;
    let mut heights = vec![0.0; n];
    let mut zones = vec![0u8; n];
    let mut road = vec![0.0; n];
    let mut samples: Vec<ZoneSample> = Vec::with_capacity(n);
    let mut road_ds = vec![0.0; n];
    for iz in 0..GRID {
        for ix in 0..GRID {
            let p = Vec2::new(ix as f32 * CELL - WORLD_HALF, iz as f32 * CELL - WORLD_HALF);
            let zs = zone_sample(p);
            let rd = road_distance(p);
            let h = raw_height(p, &zs, rd);
            let i = iz * GRID + ix;
            heights[i] = h;
            zones[i] = if farm_inside(p) > -6.0 {
                ZoneId::Farm as u8
            } else if p.distance(LAKE.0) < LAKE.1 + 6.0 {
                ZoneId::Lake as u8
            } else {
                ZONE_CENTERS[zs.nearest].zone as u8
            };
            road[i] = smoothstep(ROAD_HALF_WIDTH + 1.0, ROAD_HALF_WIDTH - 1.0, rd);
            road_ds[i] = rd;
            samples.push(zs);
        }
    }
    let mut colors = vec![[0.0; 3]; n];
    let mut kind = vec![[0u8; 4]; n];
    let mut zone_w = vec![[0u8; 4]; n];
    let perlin = crate::paint::sky::Perlin::new();
    for iz in 0..GRID {
        for ix in 0..GRID {
            let i = iz * GRID + ix;
            let hl = heights[iz * GRID + ix.saturating_sub(1)];
            let hr = heights[iz * GRID + (ix + 1).min(GRID - 1)];
            let hd = heights[iz.saturating_sub(1) * GRID + ix];
            let hu = heights[(iz + 1).min(GRID - 1) * GRID + ix];
            let nrm = Vec3::new(hl - hr, 2.0 * CELL, hd - hu).normalize();
            let slope = 1.0 - nrm.y;
            let p = Vec2::new(ix as f32 * CELL - WORLD_HALF, iz as f32 * CELL - WORLD_HALF);
            colors[i] = paint(p, heights[i], slope * 2.2, &samples[i], road_ds[i]);
            kind[i] = land_kind(p, heights[i], nrm.y, &samples[i], road_ds[i], &perlin);
            let w = samples[i].weights;
            zone_w[i] = [(w[0] * 255.0) as u8, (w[1] * 255.0) as u8, (w[2] * 255.0) as u8, (w[3] * 255.0) as u8];
        }
    }
    Terrain { heights, colors, zones, road, kind, zone_w }
}

/// What the land is at a point (Small Magic's `tKind`): bare earth, shore, flowers, grass.
fn land_kind(p: Vec2, h: f32, ny: f32, zs: &ZoneSample, road_d: f32, n: &crate::paint::sky::Perlin) -> [u8; 4] {
    let (x, z) = (p.x, p.y);
    let mut path = smoothstep(ROAD_HALF_WIDTH + 1.4, ROAD_HALF_WIDTH - 0.6, road_d + 0.9 * n.noise(x * 0.45 + 9.0, z * 0.45));
    // the village square, trodden bare in its middle
    path = path.max(0.75 * smoothstep(26.0, 14.0, p.distance(SQUARE) + 3.0 * n.noise(x * 0.3, z * 0.3)));
    // the farmyard before the house
    path = path.max(0.6 * smoothstep(6.5, 2.5, p.distance(HOUSE_DOOR + Vec2::new(0.0, 2.0)) + 1.5 * n.noise(x * 0.5, z * 0.5)));
    for g in GATES {
        path = path.max(0.7 * smoothstep(9.0, 3.6, p.distance(g.pos) + 2.0 * n.noise(x * 0.4, z * 0.4)));
    }
    let path = path.clamp(0.0, 1.0) * smoothstep(WATER_Y + 0.05, WATER_Y + 0.35, h);
    let shore = smoothstep(1.5, 0.45, h + 0.45 * n.noise(x * 0.3, z * 0.3)) * (1.0 - 0.85 * zs.of(ZoneId::Moor));
    // the farm's fields: no tall grass where crops are to grow (short turf only, the soil is laid over it)
    let field = smoothstep(-2.0, 1.5, farm_inside(p));
    // flowers: thick in drifts, most of all on the blossom hills
    let zf = (zs.weights[0] + zs.weights[1] * 0.4 + zs.weights[2] * 0.3 + zs.weights[3] * 0.12 + zs.of(ZoneId::Blossom) * 0.8) * (1.0 - 0.85 * zs.of(ZoneId::Moor)) * (1.0 - 0.6 * zs.of(ZoneId::Coast)) * (1.0 - zs.of(ZoneId::Village) * 0.6);
    let drift = (0.07 + 0.62 * smoothstep(0.12, 0.6, n.noise(x * 0.035 + 50.0, z * 0.035) + 0.5 * n.noise(x * 0.11, z * 0.11 + 9.0))) * (1.0 - path) * (1.0 - shore) * zf.min(1.3) * (1.0 - field);
    let rock = smoothstep(0.84, 0.74, ny);
    let grass = (1.0 - path) * smoothstep(WATER_Y + 0.2, WATER_Y + 0.6, h) * (1.0 - rock) * (1.0 - 0.6 * shore) * (1.0 - field * 0.97);
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
    [b(path), b(shore), b(drift), b(grass)]
}

fn f16_bits(v: f32) -> u16 {
    let x = v.to_bits();
    let sign = ((x >> 16) & 0x8000) as u16;
    let exp = ((x >> 23) & 0xff) as i32 - 127 + 15;
    let mant = x & 0x7f_ffff;
    if exp <= 0 {
        return sign;
    }
    if exp >= 31 {
        return sign | 0x7c00;
    }
    sign | ((exp as u16) << 10) | ((mant >> 13) as u16)
}

/// The pictures of the land for the painted shaders: height (RGBA16F, r), kind (RGBA8), zone weights (RGBA8).
pub fn paint_map_images(t: &Terrain) -> (Image, Image, Image) {
    let n = GRID as u32;
    let size = Extent3d { width: n, height: n, depth_or_array_layers: 1 };
    let mut hdata = Vec::with_capacity(GRID * GRID * 8);
    for h in &t.heights {
        for v in [*h, 0.0, 0.0, 1.0] {
            hdata.extend_from_slice(&f16_bits(v).to_le_bytes());
        }
    }
    let mut kdata = Vec::with_capacity(GRID * GRID * 4);
    for k in &t.kind {
        kdata.extend_from_slice(k);
    }
    let mut zdata = Vec::with_capacity(GRID * GRID * 4);
    for z in &t.zone_w {
        zdata.extend_from_slice(z);
    }
    let mk = |data: Vec<u8>, fmt: TextureFormat| {
        let mut img = Image::new(size, TextureDimension::D2, data, fmt, RenderAssetUsages::RENDER_WORLD);
        img.sampler = ImageSampler::linear();
        img
    };
    (mk(hdata, TextureFormat::Rgba16Float), mk(kdata, TextureFormat::Rgba8Unorm), mk(zdata, TextureFormat::Rgba8Unorm))
}

/// Build one render mesh per chunk.
/// The ground as one mesh per chunk; only the chunks `keep` wants (by their corner) are built at all.
pub fn build_chunk_meshes(t: &Terrain, keep: impl Fn(Vec3) -> bool) -> Vec<(Mesh, Vec3)> {
    let chunks = (GRID - 1) / CHUNK_CELLS;
    let mut out = Vec::new();
    for cz in 0..chunks {
        for cx in 0..chunks {
            let mut positions = Vec::new();
            let mut normals = Vec::new();
            let mut indices: Vec<u32> = Vec::new();
            let x0 = cx * CHUNK_CELLS;
            let z0 = cz * CHUNK_CELLS;
            let origin = Vec3::new(x0 as f32 * CELL - WORLD_HALF, 0.0, z0 as f32 * CELL - WORLD_HALF);
            if !keep(origin) {
                continue;
            }
            let side = CHUNK_CELLS + 1;
            // (a chunk wholly under the deep sea is not drawn: the water covers it)
            let mut highest = f32::MIN;
            for lz in 0..side {
                for lx in 0..side {
                    let ix = x0 + lx;
                    let iz = z0 + lz;
                    let i = iz * GRID + ix;
                    let h = t.heights[i];
                    highest = highest.max(h);
                    positions.push([lx as f32 * CELL, h, lz as f32 * CELL]);
                    let hl = t.heights[iz * GRID + ix.saturating_sub(1)];
                    let hr = t.heights[iz * GRID + (ix + 1).min(GRID - 1)];
                    let hd = t.heights[iz.saturating_sub(1) * GRID + ix];
                    let hu = t.heights[(iz + 1).min(GRID - 1) * GRID + ix];
                    let nrm = Vec3::new(hl - hr, 2.0 * CELL, hd - hu).normalize();
                    normals.push(nrm.to_array());
                }
            }
            if highest < -7.0 {
                continue;
            }
            for lz in 0..CHUNK_CELLS {
                for lx in 0..CHUNK_CELLS {
                    let a = (lz * side + lx) as u32;
                    let b = a + 1;
                    let c = a + side as u32;
                    let d = c + 1;
                    indices.extend_from_slice(&[a, d, b, a, c, d]);
                }
            }
            let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
                .with_inserted_indices(Indices::U32(indices));
            out.push((mesh, origin));
        }
    }
    out
}

/// Painted top-down map texture (north = -z at the top).
pub fn build_map_image(t: &Terrain, size: u32) -> Image {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for py in 0..size {
        for px in 0..size {
            let x = (px as f32 + 0.5) / size as f32 * 2.0 * WORLD_HALF - WORLD_HALF;
            let z = (py as f32 + 0.5) / size as f32 * 2.0 * WORLD_HALF - WORLD_HALF;
            let h = t.height(x, z);
            let (gx, gz) = Terrain::grid_coords(x, z);
            let ix = (gx.round() as usize).min(GRID - 1);
            let iz = (gz.round() as usize).min(GRID - 1);
            let c = t.colors[iz * GRID + ix];
            let mut col = Color::linear_rgb(c[0], c[1], c[2]).to_srgba();
            let nrm = t.normal(x, z);
            let shade = (nrm.dot(Vec3::new(-0.5, 0.8, -0.4).normalize()) * 0.55 + 0.55).clamp(0.55, 1.15);
            col.red *= shade;
            col.green *= shade;
            col.blue *= shade;
            if h < WATER_Y {
                let depth = smoothstep(0.0, -6.0, h);
                let shallow = Srgba::hex("6fc8d0").unwrap();
                let deep = Srgba::hex("235f8c").unwrap();
                col = Srgba::new(lerp(shallow.red, deep.red, depth), lerp(shallow.green, deep.green, depth), lerp(shallow.blue, deep.blue, depth), 1.0);
            }
            let r = t.road_factor(x, z);
            if r > 0.3 && h >= WATER_Y {
                col = Srgba::new(lerp(col.red, 0.86, r * 0.6), lerp(col.green, 0.76, r * 0.6), lerp(col.blue, 0.56, r * 0.6), 1.0);
            }
            if farm_inside(Vec2::new(x, z)) > 0.0 {
                col = Srgba::new(lerp(col.red, 0.72, 0.35), lerp(col.green, 0.56, 0.35), lerp(col.blue, 0.36, 0.35), 1.0);
            }
            data.push((col.red.clamp(0.0, 1.0) * 255.0) as u8);
            data.push((col.green.clamp(0.0, 1.0) * 255.0) as u8);
            data.push((col.blue.clamp(0.0, 1.0) * 255.0) as u8);
            data.push(255);
        }
    }
    let mut img = Image::new(Extent3d { width: size, height: size, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    img.sampler = ImageSampler::linear();
    img
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shaders read the land's pictures (height, kind, zone, shade) with the world's measure written into them.
    #[test]
    fn shaders_know_the_size_of_the_world() {
        let maps = include_str!("../../assets/shaders/paint/maps.wesl");
        assert!(maps.contains(&format!("const MAP_HALF: f32 = {:.1};", WORLD_HALF)), "maps.wesl MAP_HALF must be WORLD_HALF");
        assert!(maps.contains(&format!("const MAP_CELL: f32 = {:.1};", CELL)), "maps.wesl MAP_CELL must be CELL");
        assert!(maps.contains(&format!("const MAP_N: f32 = {:.1};", GRID as f32)), "maps.wesl MAP_N must be GRID");
        let actor = include_str!("../../assets/shaders/paint/actor.wesl");
        assert!(actor.contains(&format!("(w.xz + {:.1}) / {:.1}", WORLD_HALF, WORLD_HALF * 2.0)), "actor.wesl shade lookup must span the world");
        let air = include_str!("../../assets/shaders/paint/air.wesl");
        assert!(air.contains(&format!("step(abs(xz.x), {:.1})", WORLD_HALF)), "air.wesl cloud shadows must span the world");
    }
}

#[cfg(test)]
mod lighthouse {
    #[test]
    fn the_lighthouse_stands_dry_and_can_be_walked_to() {
        let t = super::generate();
        let p = crate::world::layout::LIGHTHOUSE;
        assert!(t.height(p.x, p.y) > 1.5);
        for k in 0..8 {
            let q = p + bevy::math::Vec2::from_angle(k as f32 * 0.785) * 7.0;
            assert!(t.walkable(q.x, q.y) && t.height(q.x, q.y) > 1.0, "{q}");
        }
    }
}
