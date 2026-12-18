// Leaves are touches of a brush ("dabs"): small marks that face the eye. One touch lays down several leaves at
// once. A crown is hundreds of touches about its boughs, and each knows which way out of the crown it faces: that,
// and not the flat mark's own facing, is what it is lit by, so a tree is shaded as the round thing it is.
//
// Ported from Small Magic by Patch (src/paint.js, MIT licence, version 2.2.1).

import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::mesh_functions::get_world_from_local;
import super::air::{now, eye, sun_dir, sun_col, a_noise, air, lit, lamps, drift};
import super::dyn::pd_at;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    // the middle of the touch
    @location(0) position: vec3<f32>,
    // which way out of its crown it faces
    @location(1) normal: vec3<f32>,
    // its corner, -1..1
    @location(2) corner: vec2<f32>,
    // its colour; a: 0 deep inside the crown to 1 at its surface
    @location(5) color: vec4<f32>,
    // turn, seed, kind (0 leaves, 1 needles, 2 a soft mass), sway
    @location(8) dab: vec4<f32>,
    // half its width and height
    @location(9) size: vec2<f32>,
}

struct Dab {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) c: vec2<f32>,
    @location(2) @interpolate(flat) dab: vec4<f32>,
    @location(3) @interpolate(flat) n: vec3<f32>,
    @location(4) @interpolate(flat) col: vec4<f32>,
}

@vertex
fn vertex(v: Vertex) -> Dab {
    var out: Dab;
    let m = get_world_from_local(v.instance_index);
    let scale = length(m[0].xyz);
    var at = (m * vec4(v.position, 1.0)).xyz;
    let seed = fract(v.dab.y);
    let t = now();
    let wind = pd_at(0);
    // the bough it is on moves in the wind, and it stirs on the bough
    let gust = a_noise(at.xz * 0.05 - wind.xy * t * 0.85);
    let sway = v.dab.w;
    let push = wind.xy * wind.z * sway * (0.05 + 0.28 * gust * gust) * (0.6 + 0.4 * sin(t * 1.3 + at.y * 0.7 + seed * 6.0));
    at = vec3(at.x + push.x, at.y + sway * 0.03 * sin(t * 2.1 + seed * 40.0) * wind.z, at.z + push.y);
    var mv = view.view_from_world * vec4(at, 1.0);
    let a = v.dab.x + sway * 0.16 * sin(t * 1.7 + seed * 30.0) * wind.z;
    // (a touch right in front of the eye is drawn smaller, then not at all: the eye is never inside a crown. Above the
    // eye, as when the camera stands under a crown, farther out: seen from below the near touches were dark cut-outs
    // hanging over the top of the screen)
    let above = smoothstep(0.0, 1.5, at.y - eye().y);
    let near_k = smoothstep(mix(1.6, 3.2, above), mix(4.6, 7.5, above), distance(at, eye()));
    // (and one between the eye and the hero is drawn away, in a tube along the line of sight widening toward the eye:
    // a crown no longer hides the hero, so the camera need not be pulled in before it)
    let hero = pd_at(39);
    var clear = 1.0;
    if hero.w > 0.5 {
        let e = eye();
        let line = hero.xyz - e;
        let len2 = max(dot(line, line), 0.01);
        let f = clamp(dot(at - e, line) / len2, 0.0, 1.0);
        let off = length(at - (e + line * f));
        let width = mix(2.6, 1.3, f);
        clear = mix(1.0, smoothstep(width * 0.55, width, off), smoothstep(0.0, 0.06, f) * (1.0 - smoothstep(0.9, 1.0, f)));
    }
    let o = v.corner * v.size * scale * near_k * clear;
    mv = vec4(mv.x + cos(a) * o.x - sin(a) * o.y, mv.y + sin(a) * o.x + cos(a) * o.y, mv.zw);
    out.clip = view.clip_from_view * mv;
    out.world = at;
    out.c = v.corner;
    out.dab = v.dab;
    out.n = normalize((m * vec4(v.normal, 0.0)).xyz);
    out.col = v.color;
    return out;
}

@fragment
fn fragment(in: Dab) -> @location(0) vec4<f32> {
    // The shape of a touch. r: 0 at the middle of the nearest mark in it, 1 at that mark's edge. tone: how much paint
    // was on the brush for that mark, -1 to 1.
    let p = in.c;
    let seed = fract(in.dab.y);
    let k = in.dab.z;
    var r = 2.0;
    var tone = 0.0;
    if k < 0.5 {
        // leaves: four to seven of them, each pointed at both ends and a little bent
        for (var i = 0; i < 7; i++) {
            let fi = f32(i);
            if fi > 3.5 + seed * 3.5 {
                break;
            }
            let h = fract(sin(vec3(fi * 12.9898 + seed * 91.7, fi * 78.233 + seed * 47.3, fi * 37.719 + seed * 13.1)) * 43758.5453);
            var q = p - (h.xy - 0.5) * 1.05;
            let an = (h.z - 0.5) * 1.9;
            let ca = cos(an);
            let sa = sin(an);
            q = vec2(ca * q.x - sa * q.y, sa * q.x + ca * q.y);
            let s = 0.3 + 0.16 * h.x;
            let y = q.y / s;
            var rr = 2.0;
            if abs(y) < 1.0 {
                rr = abs(q.x + 0.1 * s * sin(y * 2.5 + h.y * 9.0)) / (s * 0.5 * pow(1.0 - y * y, 0.7) + 0.004);
            }
            if rr < r {
                r = rr;
                tone = h.z * 2.0 - 1.0;
            }
        }
    } else if k < 1.5 {
        // a spray of needles: they fan from the twig, which runs up the middle
        for (var i = 0; i < 9; i++) {
            let fi = f32(i);
            let side = (fi % 2.0) * 2.0 - 1.0;
            let along = -0.85 + fi * 0.2;
            let h = fract(sin(vec2(fi * 12.9898 + seed * 91.7, fi * 78.233 + seed * 47.3)) * 43758.5453);
            let dir = normalize(vec2(side * (0.75 + 0.3 * h.x), -0.55 - 0.3 * h.y));
            let q = p - vec2(0.0, along);
            let al = dot(q, dir);
            let len = 0.62 + 0.25 * h.x;
            var rr = 2.0;
            if al > 0.0 && al < len {
                rr = abs(dot(q, vec2(-dir.y, dir.x))) / (0.085 * (1.0 - al / len) + 0.02);
            }
            if rr < r {
                r = rr;
                tone = h.y * 2.0 - 1.0;
            }
        }
        r = min(r, abs(p.x) / 0.05 + step(0.9, abs(p.y)) * 2.0);
    } else {
        // a soft ragged mass
        let ang = atan2(p.y, p.x);
        r = length(p) * (1.0 + 0.14 * sin(ang * 3.0 + seed * 40.0) + 0.08 * sin(ang * 5.0 + seed * 91.0));
    }
    if r > 1.0 {
        discard;
    }
    let n = in.n;
    let inner = in.col.a;
    let v = normalize(eye() - in.world);
    // lit as the round crown it is part of; deep inside is darker
    let sl = smoothstep(-0.45, 0.7, dot(n, sun_dir())) * (0.35 + 0.65 * inner) * drift(in.world.xz);
    let alb = in.col.rgb * (1.0 + 0.2 * tone);
    var c = lit(alb, sl, (0.3 + 0.7 * (n.y * 0.5 + 0.5)) * inner);
    // against the sun, the leaves at a crown's edge are lit through
    c += alb * sun_col() * vec3(1.0, 0.92, 0.3) * pow(max(dot(-v, sun_dir()), 0.0), 3.0) * inner * inner * 0.9;
    c += alb * lamps(in.world, in.clip.xy);
    return vec4(air(c, in.world), 1.0);
}
