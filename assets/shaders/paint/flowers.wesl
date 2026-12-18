// Flowers: a stem, and a head that faces the eye, standing where the land says flowers grow, in the same tiling as
// the grass. Kinds keep to their own drifts. (position.z: 0 for a stem's corner, 1 for a head's.)
//
// Ported from Small Magic by Patch (src/grass.js, MIT licence, version 2.2.1).

import bevy_pbr::render::mesh_view_bindings::view;
import super::air::{now, eye, sun_dir, sun_col, a_noise, air, lit, lamps, drift};
import super::dyn::{pd_at, state_at};
import super::maps::{height_at, kind_at, zone_at, shade_at};

struct GrassLayer {
    tile: vec4<f32>,
    fade: vec4<f32>,
    size: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(9) var<uniform> layer: GrassLayer;

struct Vertex {
    @location(0) position: vec3<f32>,
    @location(1) seed: vec4<f32>,
}

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) c: vec2<f32>,
    @location(2) @interpolate(flat) kind: vec4<f32>,
    @location(3) col: vec3<f32>,
    @location(4) shade: f32,
}

fn petal(k: f32) -> vec3<f32> {
    // red, blue, white, yellow, pink (linear)
    if k < 0.5 { return vec3(0.807, 0.060, 0.028); }
    if k < 1.5 { return vec3(0.050, 0.159, 0.791); }
    if k < 2.5 { return vec3(1.0, 0.922, 0.776); }
    if k < 3.5 { return vec3(0.930, 0.624, 0.024); }
    return vec3(0.871, 0.323, 0.578);
}

@vertex
fn vertex(v: Vertex) -> Out {
    var out: Out;
    let seed = v.seed;
    let cam = eye();
    let tile = layer.tile.x;
    let cell = seed.xy * tile;
    let gw = cell + floor((cam.xz - cell) / tile + 0.5) * tile;
    let dist = distance(gw, cam.xz);
    let kind = kind_at(gw);
    let zw = zone_at(gw);
    let st = state_at(gw, zw);
    let gy = height_at(gw);
    let keep = 1.0 - smoothstep(layer.fade.x, layer.fade.y, dist + (seed.z - 0.5) * layer.fade.z);
    let t_now = now();
    let ang = seed.z * 18.85;
    let face = vec2(cos(ang), sin(ang));
    var gust = a_noise(gw * 0.055 - pd_at(0).xy * t_now * 0.85);
    gust *= gust;
    var lean = face * (0.1 + 0.16 * seed.w) + pd_at(0).xy * pd_at(0).z * (0.22 + 0.95 * gust);
    for (var i = 0; i < 4; i++) {
        let p = pd_at(3 + i32(i));
        let dv = gw - p.xy;
        let dl = length(dv);
        lean += (dv / max(dl, 0.05)) * (1.0 - smoothstep(0.0, p.z, dl)) * p.w;
    }
    let ll = min(length(lean), 1.5);

    // which flower grows here, and whether one does: kinds keep to their own drifts
    let zone = a_noise(gw * 0.045 + 70.0);
    let pick = fract(seed.z * 7.13 + seed.w * 3.7);
    var fk = 4.0;
    if zone < 0.34 { fk = select(3.0, 0.0, pick < 0.7); }
    else if zone < 0.52 { fk = select(2.0, 1.0, pick < 0.75); }
    else if zone < 0.7 { fk = select(4.0, 2.0, pick < 0.65); }
    else { fk = select(1.0, 3.0, pick < 0.6); }
    let there = step(seed.w, min(1.0, kind.b * 1.15)) * smoothstep(0.35, 0.6, kind.a) * keep
        * (1.0 - smoothstep(0.1, 0.5, st.r + st.b)) * (1.0 - 0.7 * st.g);
    var tall = 0.38;
    if fk < 0.5 { tall = 0.46; } else if fk < 1.5 { tall = 0.42; } else if fk < 2.5 { tall = 0.34; } else if fk < 3.5 { tall = 0.3; }
    tall *= (0.75 + 0.5 * seed.z) * there * layer.size.y;
    let top = vec3(gw.x + lean.x * 0.42 * tall, gy + tall * (1.0 - 0.12 * ll * ll), gw.y + lean.y * 0.42 * tall);

    if v.position.z < 0.5 {
        // the stem
        let to_eye = normalize(cam.xz - gw + 1e-4);
        let sq = vec2(-to_eye.y, to_eye.x);
        let t = v.position.y;
        let xz = gw + lean * 0.42 * tall * t * t + sq * v.position.x * 0.008 * step(0.001, tall);
        let p = vec3(xz.x, gy - 0.02 + tall * (1.0 - 0.12 * ll * ll) * t, xz.y);
        out.clip = view.clip_from_world * vec4(p, 1.0);
        out.world = p;
        out.c = vec2(0.0, t);
        out.kind = vec4(-1.0, 0.0, 0.0, 0.0);
        out.col = pd_at(19 + i32(3)).rgb * (0.55 + 0.5 * t);
    } else {
        // the head: a square laid out toward the eye, after the stem has been put where it stands
        var size = 0.07;
        if fk < 0.5 { size = 0.085; } else if fk < 1.5 { size = 0.06; } else if fk < 2.5 { size = 0.055; } else if fk < 3.5 { size = 0.045; }
        size *= (0.8 + 0.4 * seed.w) * step(0.001, tall) * layer.size.x;
        var mv = view.view_from_world * vec4(top, 1.0);
        mv = vec4(mv.xy + v.position.xy * size, mv.zw);
        out.clip = view.clip_from_view * mv;
        out.world = top;
        out.c = v.position.xy;
        var petals = 1.0;
        if fk < 0.5 { petals = 4.0; } else if fk < 1.5 { petals = 8.0; } else if fk < 2.5 { petals = 13.0; } else if fk < 3.5 { petals = 5.0; }
        out.kind = vec4(petals, seed.z, size, 0.0);
        out.col = petal(fk) * (0.82 + 0.36 * seed.w);
    }
    out.shade = shade_at(gw) * drift(gw);
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let sh = in.shade;
    if in.kind.x < 0.0 {
        let t = in.c.y;
        return vec4(air(lit(in.col, sh * (0.5 + 0.5 * t), 0.4 + 0.6 * t), in.world), 1.0);
    }
    // the shape of a head, by how many petals it has. r: 0 at its middle, 1 at its edge. eye: 1 in its heart.
    let n = in.kind.x;
    let rad = length(in.c);
    let ang = atan2(in.c.y, in.c.x);
    var r = 2.0;
    var eye_k = 0.0;
    var tone = 0.0;
    if n < 1.5 {
        // a tuft: several small florets
        for (var i = 0; i < 6; i++) {
            let fi = f32(i);
            let h = fract(sin(vec2(fi * 12.9898 + in.kind.y * 91.7, fi * 78.233 + in.kind.y * 47.3)) * 43758.5453);
            let rr = length(in.c - (h - 0.5) * 1.1) / 0.42;
            if rr < r {
                r = rr;
                tone = h.x * 2.0 - 1.0;
            }
        }
    } else {
        let turn = ang / 6.2832 * n + in.kind.y;
        let k = abs(fract(turn) - 0.5) * 2.0;
        let big = n > 9.5;
        let len = select(0.72 + 0.26 * sqrt(max(1.0 - k * k, 0.0)), 0.78 + 0.2 * fract(sin(floor(turn) * 91.3 + in.kind.y * 7.0) * 437.5), big);
        let wide = select(2.0, 0.7 * sin(3.1416 * clamp(rad / len, 0.0, 1.0)) + 0.1, big);
        r = max(rad / len, k / wide);
        tone = k * 2.0 - 1.0;
        eye_k = step(rad, select(0.2, 0.3, big));
        if eye_k > 0.5 {
            r = rad;
        }
    }
    let aa = fwidth(r) + 1e-4;
    let a = 1.0 - smoothstep(1.0 - aa, 1.0 + aa, r);
    if a < 0.5 {
        discard;
    }
    var alb = in.col * (1.0 + 0.16 * tone);
    var heart = vec3(0.02, 0.015, 0.03);
    if n > 9.5 { heart = vec3(0.9, 0.5, 0.03); } else if n > 6.5 { heart = vec3(0.03, 0.03, 0.2); } else if n > 4.5 { heart = vec3(0.75, 0.38, 0.02); }
    alb = mix(alb, heart, eye_k);
    let v = normalize(eye() - in.world);
    let c = lit(alb, sh, 1.0) + alb * sun_col() * 0.5 * pow(max(dot(-v, sun_dir()), 0.0), 2.0) * sh + alb * lamps(in.world, in.clip.xy);
    return vec4(air(c, in.world), 1.0);
}
