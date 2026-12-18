// What every painted thing in Embervillage shares: the sun, the sky's light, the air between, and the lamps.
//
// Ported from Small Magic by Patch (src/air.js, MIT licence, version 2.2.1). The look is a painter's: the sun is
// warm and the sky's light is blue, so whatever the sun does not reach goes cool, never grey; and the air is thick
// and blue, so that each thing further off is paler and bluer than the one before it, and the land falls into
// layers. The sun, the sky light and the air are read from Bevy's own directional light, ambient light and fog,
// so the zone atmosphere drives every painted material at once.

import bevy_pbr::render::mesh_view_bindings::{view, lights, fog, globals, clustered_lights};
import bevy_pbr::render::clustered_forward::{view_fragment_cluster_index, unpack_clusterable_object_index_ranges, get_clusterable_object_id};

fn now() -> f32 {
    return globals.time;
}

fn eye() -> vec3<f32> {
    return view.world_position;
}

fn sun_dir() -> vec3<f32> {
    return lights.directional_lights[0].direction_to_light;
}

fn sun_col() -> vec3<f32> {
    return lights.directional_lights[0].color.rgb * view.exposure;
}

fn sky_col() -> vec3<f32> {
    return lights.ambient_color.rgb * view.exposure;
}

// ---- hashing and smooth noise (integer hashes: stable on mobile GPUs far from the origin)
fn hash_u(x: u32) -> u32 {
    let v = x * 747796405u + 2891336453u;
    let w = ((v >> ((v >> 28u) + 4u)) ^ v) * 277803737u;
    return (w >> 22u) ^ w;
}

fn a_hash(p: vec2<f32>) -> f32 {
    let i = vec2<i32>(floor(p));
    let h = hash_u(bitcast<u32>(i.x) ^ hash_u(bitcast<u32>(i.y) + 0x9E3779B9u));
    return f32(h >> 8u) * (1.0 / 16777216.0);
}

fn a_hash3(p: vec3<f32>) -> f32 {
    let i = vec3<i32>(floor(p));
    let h = hash_u(bitcast<u32>(i.x) ^ hash_u(bitcast<u32>(i.y) ^ hash_u(bitcast<u32>(i.z) + 0x7F4A7C15u)));
    return f32(h >> 8u) * (1.0 / 16777216.0);
}

fn a_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    var f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(a_hash(i), a_hash(i + vec2(1.0, 0.0)), f.x),
        mix(a_hash(i + vec2(0.0, 1.0)), a_hash(i + vec2(1.0, 1.0)), f.x),
        f.y
    );
}

fn a_noise3(p: vec3<f32>) -> f32 {
    let i = floor(p);
    var f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    let a = mix(mix(a_hash3(i), a_hash3(i + vec3(1.0, 0.0, 0.0)), f.x), mix(a_hash3(i + vec3(0.0, 1.0, 0.0)), a_hash3(i + vec3(1.0, 1.0, 0.0)), f.x), f.y);
    let b = mix(mix(a_hash3(i + vec3(0.0, 0.0, 1.0)), a_hash3(i + vec3(1.0, 0.0, 1.0)), f.x), mix(a_hash3(i + vec3(0.0, 1.0, 1.0)), a_hash3(i + vec3(1.0, 1.0, 1.0)), f.x), f.y);
    return mix(a, b, f.z);
}

// the cell a point is in, for cracks in bark and the facets of rock: how far to the nearest wall, three numbers that
// are the cell's own, and where its middle is
fn c_hash3(p: vec3<f32>) -> vec3<f32> {
    let i = vec3<i32>(floor(p));
    let a = hash_u(bitcast<u32>(i.x) ^ hash_u(bitcast<u32>(i.y) ^ hash_u(bitcast<u32>(i.z) + 0x51ED27u)));
    let b = hash_u(a + 0x68E31DA4u);
    let c = hash_u(b + 0xB5297A4Du);
    return vec3(f32(a >> 8u), f32(b >> 8u), f32(c >> 8u)) * (1.0 / 16777216.0);
}

struct Cell {
    edge: f32,
    id: vec3<f32>,
    centre: vec3<f32>,
}

fn cells3(p: vec3<f32>) -> Cell {
    let n = floor(p);
    let f = fract(p);
    var mg = vec3(0.0);
    var mr = vec3(0.0);
    var md = 8.0;
    for (var k = -1; k <= 1; k++) {
        for (var j = -1; j <= 1; j++) {
            for (var i = -1; i <= 1; i++) {
                let g = vec3(f32(i), f32(j), f32(k));
                let r = g + c_hash3(n + g) - f;
                let d = dot(r, r);
                if d < md {
                    md = d;
                    mr = r;
                    mg = g;
                }
            }
        }
    }
    md = 8.0;
    for (var k = -1; k <= 1; k++) {
        for (var j = -1; j <= 1; j++) {
            for (var i = -1; i <= 1; i++) {
                let g = mg + vec3(f32(i), f32(j), f32(k));
                let r = g + c_hash3(n + g) - f;
                let dr = r - mr;
                if dot(dr, dr) > 1e-5 {
                    md = min(md, dot(0.5 * (mr + r), normalize(dr)));
                }
            }
        }
    }
    return Cell(md, c_hash3(n + mg + 17.0), mr);
}

// the same in a plane (cheaper: for cliffs and the ground)
fn cells2(p: vec2<f32>) -> Cell {
    let n = floor(p);
    let f = fract(p);
    var mg = vec2(0.0);
    var mr = vec2(0.0);
    var md = 8.0;
    for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
            let g = vec2(f32(i), f32(j));
            let r = g + c_hash3(vec3(n + g, 3.0)).xy - f;
            let d = dot(r, r);
            if d < md {
                md = d;
                mr = r;
                mg = g;
            }
        }
    }
    md = 8.0;
    for (var j = -2; j <= 2; j++) {
        for (var i = -2; i <= 2; i++) {
            let g = mg + vec2(f32(i), f32(j));
            let r = g + c_hash3(vec3(n + g, 3.0)).xy - f;
            let dr = r - mr;
            if dot(dr, dr) > 1e-5 {
                md = min(md, dot(0.5 * (mr + r), normalize(dr)));
            }
        }
    }
    return Cell(md, c_hash3(vec3(n + mg, 20.0)), vec3(mr, 0.0));
}

// the shadows of the clouds, going slowly over the land with the wind: how much of the sun still comes through at a
// place (1 in the open, less under a cloud). Broad soft shapes, so that the land lies in bands of light and shade and
// a far hill can stand lit behind a dark one. (Not under the earth: the dungeons lie outside the map.)
fn drift(xz: vec2<f32>) -> f32 {
    let p = xz + now() * vec2(2.6, 1.5);
    let n = a_noise(p * 0.0085) * 0.68 + a_noise(p * 0.023 + 31.0) * 0.32;
    let open = step(abs(xz.x), 1216.0) * step(abs(xz.y), 1216.0);
    return 1.0 - 0.46 * smoothstep(0.5, 0.68, n) * open;
}

// the air between the eye and a place
fn air(col: vec3<f32>, world: vec3<f32>) -> vec3<f32> {
    let v = world - view.world_position;
    let d = length(v);
    let f = (1.0 - exp(-d * fog.be.x)) * 0.97;
    let haze = mix(fog.base_color.rgb, fog.directional_light_color.rgb, pow(max(dot(v / max(d, 1e-3), sun_dir()), 0.0), 3.0) * 0.6);
    return mix(col, haze, f);
}

// a thing's colour under so much sun (0 to 1) and so much open sky (0 to 1)
fn lit(albedo: vec3<f32>, sun: f32, sky: f32) -> vec3<f32> {
    return albedo * (sun_col() * sun + sky_col() * (0.42 + 0.58 * sky));
}

// the light of whatever is burning or aglow nearby (Bevy's point lights, clustered), at a place
const LAMP_K: f32 = 0.00012;
fn lamps(world: vec3<f32>, frag: vec2<f32>) -> vec3<f32> {
    let vz = dot(vec4(view.view_from_world[0].z, view.view_from_world[1].z, view.view_from_world[2].z, view.view_from_world[3].z), vec4(world, 1.0));
    let ci = view_fragment_cluster_index(frag, vz, false);
    let r = unpack_clusterable_object_index_ranges(ci);
    var s = vec3(0.0);
    for (var i = r.first_point_light_index_offset; i < r.first_spot_light_index_offset; i++) {
        let l = clustered_lights.data[get_clusterable_object_id(i)];
        let range = inverseSqrt(max(l.color_inverse_square_range.w, 1e-8));
        let d = distance(world, l.position_radius.xyz) / range;
        s += l.color_inverse_square_range.rgb * LAMP_K * (1.0 - smoothstep(0.5, 1.0, d)) / (1.0 + 16.0 * d * d);
    }
    return min(s, vec3(6.0));
}
