// What a spell is seen by, in the air: flames, sparks, smoke and mist, motes of light, torn leaves, streaks of wind,
// glows and runes adrift. Each is one small mark that faces the eye; all the marks of a pool are one mesh, written
// again each frame. Kinds:
//   0 a flame: a tongue of fire, never the same shape twice, white at its heart and red where it dies;
//   1 a spark, an ember: a bright point, drawn out a little along the way it flies;
//   2 a puff: smoke, steam or cold mist, with a ragged edge that eats inward as it thins;
//   3 a mote: a small four-pointed star of light;
//   4 a leaf, a petal, a blade of grass torn loose, turning as it falls;
//   5 a streak: a line of moving air;
//   6 a glow: light with no edge;
//   7 a rune, adrift;
//   8 a shard: a sliver of ice, bone or starlight, sharp at both ends, drawn out along the way it flies;
// and lying flat on the ground, drawn a little toward the eye so that the grass does not hide them:
//   9 a ring going out over the ground (a shockwave, a ripple), thinning as it goes;
//  10 a pool of light on the ground;
//  11 a stain on the ground (a puddle of plague, of blood, of melt);
//  12 a crack in the ground, glowing, running out from one end along the way it was given.
// Light (0, 1, 3, 5, 6, 7, 8, 9, 10, 12) is added to what is behind it; smoke, leaves and stains (2, 4, 11) cover it.
//
// Ported from Small Magic by Patch (src/fx.js, src/flames.js, MIT licence, version 2.2.1).

import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::mesh_functions::get_world_from_local;
import super::air::{now, eye, sun_col, sky_col, a_noise, lamps};

struct FxU {
    // x: 0 the pool of light, 1 the pool of smoke and leaves
    mode: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> fxu: FxU;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var t_runes: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var s_runes: sampler;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    // the middle of the mark
    @location(0) position: vec3<f32>,
    // its corner, -1..1
    @location(2) corner: vec2<f32>,
    // size, how far through its life (0..1), seed, kind
    @location(8) a: vec4<f32>,
    // colour (may be brighter than white) and alpha
    @location(9) col: vec4<f32>,
    // velocity, and its turn (a streak: how long)
    @location(10) vel: vec4<f32>,
}

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) c: vec2<f32>,
    @location(1) @interpolate(flat) b: vec4<f32>,
    @location(2) @interpolate(flat) col: vec4<f32>,
    @location(3) world: vec3<f32>,
}

@vertex
fn vertex(v: Vertex) -> Out {
    var out: Out;
    let kind = v.a.w;
    let c = v.corner;
    var world = (get_world_from_local(v.instance_index) * vec4(v.position, 1.0)).xyz;
    let mid = world;
    var mv = view.view_from_world * vec4(world, 1.0);
    let dist = length(eye() - mid);
    // (a thin mark is never thinner on the screen than it is at 12 m: further off, a spark, a mote, a shard or a line
    // of air is drawn wider, by as much as it is further, so that on a small screen it does not vanish; the big ones
    // are left as they are)
    let thin = (1.0 - smoothstep(0.12, 0.3, v.a.x)) * select(0.0, 1.0, kind > 0.5 && kind < 8.5 && (kind < 1.5 || abs(kind - 3.0) < 0.5 || abs(kind - 5.0) < 0.5 || kind > 7.5));
    let wide = mix(1.0, clamp(dist / 12.0, 1.0, 3.5), thin);
    let size = v.a.x * select(1.0, wide, kind < 4.5 || kind > 5.5);
    if kind > 8.5 {
        // on the ground: level, its size its radius
        let toward = normalize(eye() - mid) * 0.45;
        if kind > 11.5 {
            let al = normalize(vec3(v.vel.x, 0.0, v.vel.z) + vec3(1e-5, 0.0, 0.0));
            let sd = vec3(-al.z, 0.0, al.x);
            world = mid + toward + (al * c.y * max(1.0, v.vel.w) + sd * c.x) * size;
        } else {
            let a = v.vel.w;
            let o = vec2(cos(a) * c.x - sin(a) * c.y, sin(a) * c.x + cos(a) * c.y) * size;
            world = mid + toward + vec3(o.x, 0.0, o.y);
        }
        mv = view.view_from_world * vec4(world, 1.0);
    } else if kind > 7.5 {
        // a shard: drawn out along the way it is going, more than a spark
        var dir = (view.view_from_world * vec4(v.vel.xyz, 0.0)).xy;
        let sp = length(dir);
        dir = select(vec2(0.0, 1.0), dir / sp, sp > 1e-4);
        let stretch = 2.2 + min(sp * 0.05, 2.5);
        let o = (dir * c.y * stretch + vec2(-dir.y, dir.x) * c.x * 0.8) * size;
        mv = vec4(mv.xy + o, mv.zw);
    } else if kind > 4.5 && kind < 5.5 {
        // a line of air lies along the way it goes, in the world
        let al = normalize(v.vel.xyz + vec3(0.0, 1e-4, 0.0));
        let sd = normalize(cross(al, eye() - mid) + vec3(1e-5, 0.0, 0.0));
        world = mid + (al * c.y * max(10.0, v.vel.w) + sd * c.x * 8.0 * wide) * size;
        mv = view.view_from_world * vec4(world, 1.0);
    } else if kind > 0.5 && kind < 1.5 {
        // drawn out along the way it is going
        var dir = (view.view_from_world * vec4(v.vel.xyz, 0.0)).xy;
        let sp = length(dir);
        dir = select(vec2(0.0, 1.0), dir / sp, sp > 1e-4);
        let stretch = 1.0 + min(sp * 0.07, 3.0);
        let o = (dir * c.y * stretch + vec2(-dir.y, dir.x) * c.x) * size;
        mv = vec4(mv.xy + o, mv.zw);
    } else {
        let a = v.vel.w;
        let k = select(vec2(1.0), vec2(0.7, 1.25), kind < 0.5);
        let o = vec2(cos(a) * c.x - sin(a) * c.y, sin(a) * c.x + cos(a) * c.y) * size * k;
        mv = vec4(mv.xy + o, mv.zw);
    }
    out.clip = view.clip_from_view * mv;
    out.c = c;
    // (for those on the ground, their size in metres instead of their turn)
    out.b = vec4(v.a.y, v.a.z, kind, select(v.vel.w, size, kind > 8.5));
    out.col = v.col;
    // (one that faces the eye fades as it comes up to the lens, so that a tongue of fire or a puff of smoke right in
    // front of the camera is not a wall of colour over half the screen)
    if kind < 8.5 {
        let big = select(0.0, 1.0, kind < 0.5 || abs(kind - 2.0) < 0.5) * smoothstep(0.5, 1.2, v.a.x / max(dist, 0.05));
        out.col.a *= smoothstep(0.35, 1.4, dist) * (1.0 - big);
    }
    out.world = mid;
    return out;
}

// The colour of fire by how hot: deep red where it dies, orange, yellow, near white at its heart.
fn fire_col(hot: f32) -> vec3<f32> {
    var c = mix(vec3(0.6, 0.03, 0.0), vec3(1.0, 0.24, 0.02), smoothstep(0.0, 0.32, hot));
    c = mix(c, vec3(1.0, 0.6, 0.1), smoothstep(0.28, 0.62, hot));
    c = mix(c, vec3(1.0, 0.92, 0.6), smoothstep(0.62, 0.98, hot));
    // (its heart is brighter than a screen can show: it glows)
    return c * (1.0 + 1.6 * hot * hot);
}

fn rune(id: f32, uv: vec2<f32>) -> f32 {
    let g = floor(id) % 32.0;
    let cell = vec2(g % 8.0, floor(g / 8.0));
    return textureSampleLevel(t_runes, s_runes, (cell + clamp(uv, vec2(0.0), vec2(1.0))) / vec2(8.0, 4.0), 0.0).r;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let life = in.b.x;
    let seed = in.b.y;
    let kind = in.b.z;
    let c = in.c;
    let r = length(c);
    var a = 0.0;
    var col = vec3(0.0);
    if fxu.mode.x < 0.5 {
        if kind > 7.5 {
            if kind < 8.5 {
                // a shard: a long diamond, brightest down its middle
                let body = 1.0 - abs(c.x) - abs(c.y);
                a = smoothstep(0.0, 0.08, body) * (1.0 - life * life) * in.col.a;
                col = in.col.rgb * (1.3 + 2.6 * smoothstep(0.5, 0.85, 1.0 - abs(c.x) * 2.2 - abs(c.y)));
            } else if kind < 9.5 {
                // a ring going out: ragged a little, thinner and fainter as it goes
                // (its band is so many centimetres across, however far it has gone; a fainter wake behind its front)
                let n = a_noise(vec2(atan2(c.y, c.x) * 2.0 + seed * 20.0, life * 3.0 + seed * 9.0));
                let band = clamp((0.12 + 0.3 * (1.0 - life)) / max(in.b.w, 0.1), 0.015, 0.2);
                let d = r + (n - 0.5) * min(0.08, band) - 0.86;
                a = (1.0 - smoothstep(0.0, band, abs(d))) * pow(1.0 - life, 1.3) * smoothstep(0.0, 0.05, life) * in.col.a;
                a += (1.0 - smoothstep(0.0, band * 5.0, -d)) * step(d, 0.0) * 0.18 * (1.0 - life) * in.col.a;
                col = in.col.rgb * 2.0;
            } else if kind < 10.5 {
                // a pool of light, its edge uneven
                let n = a_noise(c * 1.6 + seed * 13.0);
                a = pow(max(1.0 - r - (n - 0.5) * 0.35, 0.0), 1.6) * sin(3.1416 * clamp(life, 0.0, 1.0)) * in.col.a;
                col = in.col.rgb;
            } else {
                // a crack: a jagged line, running out from its start over the first third of its life, then going out
                let n = a_noise(vec2(c.y * 3.0 + seed * 30.0, seed * 7.0)) * 0.7 + a_noise(vec2(c.y * 9.0 - seed * 11.0, 3.0)) * 0.3;
                let mid = (n - 0.5) * 1.1 * (1.0 - c.y * c.y);
                let run = step(c.y * 0.5 + 0.5, life * 3.5);
                let w = abs(c.x - mid * 0.6);
                a = ((1.0 - smoothstep(0.1, 0.3, w)) + (1.0 - smoothstep(0.25, 0.95, w)) * 0.3) * (1.0 - smoothstep(0.75, 1.0, abs(c.y))) * run * (1.0 - smoothstep(0.55, 1.0, life)) * in.col.a;
                col = in.col.rgb * (1.3 + 1.9 * (1.0 - smoothstep(0.04, 0.14, w)));
            }
        } else if kind < 0.5 {
            // a body of fire: hottest in its middle, narrower above, its edge eaten ragged, and eaten away as it dies
            let n = a_noise(c * 2.1 + seed * 31.0 + vec2(0.0, -life * 2.2)) * 0.6 + a_noise(c * 4.6 - seed * 13.0 + vec2(0.0, -life * 3.6)) * 0.4;
            let d = 1.0 - length(c * vec2(1.0 + 0.6 * max(c.y, 0.0), 1.0)) - (n - 0.3) * (0.55 + 0.8 * life) - life * 0.5;
            a = smoothstep(0.0, 0.1, d) * smoothstep(0.0, 0.08, life) * in.col.a;
            col = fire_col(clamp(d * 1.1 * (1.0 - 0.5 * life), 0.0, 1.0)) * in.col.rgb;
        } else if kind < 1.5 {
            a = pow(max(1.0 - r, 0.0), 2.0) * (1.0 - life * life) * in.col.a;
            col = in.col.rgb * 3.5;
        } else if kind < 3.5 {
            let star = pow(max(1.0 - r, 0.0), 3.0) + 0.7 * pow(max(max(1.0 - abs(c.x) * 7.0 - abs(c.y), 0.0), max(1.0 - abs(c.y) * 7.0 - abs(c.x), 0.0)), 2.0);
            a = star * sin(3.1416 * life) * in.col.a;
            col = in.col.rgb * 2.6;
        } else if kind > 6.5 {
            a = rune(floor(seed * 32.0), vec2(c.x * 0.5 + 0.5, 0.5 - c.y * 0.5)) * sin(3.1416 * clamp(life, 0.0, 1.0)) * in.col.a;
            col = in.col.rgb * 2.6;
        } else if kind > 5.5 {
            a = pow(max(1.0 - r, 0.0), 2.2) * sin(3.1416 * clamp(life, 0.0, 1.0)) * in.col.a;
            col = in.col.rgb;
        } else {
            // a line of moving air: it wavers as it goes, and is thin at both ends
            let mid = 0.62 * sin(c.y * 2.6 + seed * 40.0 + life * 5.0) * (1.0 - c.y * c.y);
            a = (1.0 - smoothstep(0.05, 0.2, abs(c.x - mid))) * pow(max(1.0 - abs(c.y), 0.0), 1.5) * sin(3.1416 * clamp(life, 0.0, 1.0)) * in.col.a;
            col = in.col.rgb * 2.0;
        }
        if a < 0.003 {
            discard;
        }
        // (a flame is partly a thing in front of what is behind it, or against a bright sky it would have no colour)
        return vec4(col * a, select(0.0, min(a * 0.75, 1.0), kind < 0.5));
    }
    if kind > 10.5 {
        // a stain on the ground: its edge ragged, soaking in as it goes
        let n = a_noise(c * 2.2 + seed * 17.0) * 0.65 + a_noise(c * 5.0 - seed * 7.0) * 0.35;
        a = (1.0 - smoothstep(0.45 - 0.25 * life, 1.0, r + (n - 0.5) * 0.55)) * smoothstep(0.0, 0.06, life) * (1.0 - smoothstep(0.55, 1.0, life)) * in.col.a;
        col = in.col.rgb * (sun_col() * 0.55 + sky_col() * 0.5);
    } else if kind < 3.0 {
        // a puff: its edge is ragged, and is eaten inward as it thins
        let n = a_noise(c * 1.7 + seed * 17.0 + vec2(0.0, -life * 0.7)) * 0.6 + a_noise(c * 4.0 + seed * 5.0) * 0.4;
        a = (1.0 - smoothstep(0.3 - 0.25 * life, 1.0, r + (n - 0.5) * (0.6 + 0.6 * life))) * smoothstep(0.0, 0.1, life) * (1.0 - smoothstep(0.4, 1.0, life)) * in.col.a;
        // lit from above by the sun, blue underneath; and by whatever burns near it, from below
        col = in.col.rgb * (sun_col() * (0.35 + 0.5 * smoothstep(-0.6, 0.8, c.y + (n - 0.5))) + sky_col() * 0.7)
            + lamps(in.world, in.clip.xy) * 0.2 * (1.0 - smoothstep(-0.9, 0.8, c.y));
    } else {
        // a leaf: pointed at both ends, seen now flat and now edge-on as it turns
        let flip = 0.25 + 0.75 * abs(sin(life * 9.0 + seed * 20.0));
        a = step(abs(c.x) / flip, 0.62 * pow(max(1.0 - c.y * c.y, 0.0), 0.7)) * (1.0 - smoothstep(0.8, 1.0, life)) * in.col.a;
        col = in.col.rgb * (sun_col() * (0.5 + 0.5 * flip) + sky_col() * 0.6);
    }
    if a < 0.01 {
        discard;
    }
    return vec4(col * a, a);
}
