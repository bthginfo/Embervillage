// The circle a spell draws: one design, used wherever a spell writes itself (in the sky, on the ground, before the
// hands); and its variants (a ring of runes, the figure alone, a clock face, ripples, a sun, a crescent moon, claw
// marks), so that a spell's circle says which spell it is. From the rim inward: a broad ring and a fine one with the marks of a dial between them; a band of runes;
// a broken ring; a figure of so many corners with a star drawn through it and a roundel holding a rune at each
// corner; a rosette of arcs through the middle; a second, smaller band of runes; a small figure; and a bright heart.
// Its parts turn against one another. It is not there all at once: it is written, from the rim inward, each part
// drawn round by a bright point.
//
// Ported from Small Magic by Patch (src/sigil.js, MIT licence, version 2.2.1).

import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::mesh_functions::get_world_from_local;

@group(constants::MATERIAL_BIND_GROUP) @binding(1) var t_runes: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var s_runes: sampler;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    // the corner, already in the world
    @location(0) position: vec3<f32>,
    // -1..1 across the circle
    @location(2) corner: vec2<f32>,
    // colour (bright), sides of its figure
    @location(8) a: vec4<f32>,
    // how far its parts have turned, how far it is written (0..1), how strong (0..1), 1 if it lies on the ground
    @location(9) b: vec4<f32>,
}

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) c: vec2<f32>,
    @location(1) @interpolate(flat) a: vec4<f32>,
    @location(2) @interpolate(flat) b: vec4<f32>,
    @location(3) w: vec3<f32>,
}

@vertex
fn vertex(v: Vertex) -> Out {
    var out: Out;
    var w = (get_world_from_local(v.instance_index) * vec4(v.position, 1.0)).xyz;
    // (one on the ground is drawn a little toward the eye, so that the grass does not hide it)
    if v.b.w > 0.5 {
        w += normalize(view.world_position - w) * 0.55;
    }
    out.clip = view.clip_from_world * vec4(w, 1.0);
    out.w = w;
    out.c = v.corner;
    out.a = v.a;
    out.b = v.b;
    return out;
}

fn glyph(id: f32, uv: vec2<f32>) -> f32 {
    if uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0 {
        return 0.0;
    }
    let g = floor(id) % 32.0;
    let cell = vec2(g % 8.0, floor(g / 8.0));
    return textureSampleLevel(t_runes, s_runes, (cell + vec2(uv.x, 1.0 - uv.y)) / vec2(8.0, 4.0), 0.0).r;
}

// a stroke of half-width w, d away: never thinner than can be drawn, and fainter for it instead
fn line(d: f32, w: f32, px: f32) -> f32 {
    let ww = max(w, px * 0.75);
    return (1.0 - smoothstep(ww - px * 0.75, ww + px * 0.75, d)) * min(1.0, w / ww);
}

fn sigil(c: vec2<f32>, sides: f32, turn: f32, written: f32, px: f32) -> f32 {
    let r = length(c);
    if r > 1.0 || written <= 0.0 {
        return 0.0;
    }
    let a = atan2(c.y, c.x);
    let seg = 6.2832 / sides;
    var i = 0.0;
    // the rim, and the marks of a dial in it (every eighth one longer)
    i += line(abs(r - 0.972), 0.02, px) + line(abs(r - 0.9), 0.006, px);
    let ta = (a + turn * 0.3) / 6.2832 * 96.0;
    i += line(abs(fract(ta) - 0.5) / 96.0 * 6.2832 * r, 0.004, px) * step(0.908, r) * step(r, 0.927 + 0.022 * step(floor(ta) % 8.0, 0.5));
    // a band of runes
    let k1 = (a + turn) / 6.2832 * 22.0;
    i += glyph(floor(k1) * 5.0 + 3.0, vec2(fract(k1) * 1.16 - 0.08, (r - 0.757) / 0.13));
    i += line(abs(r - 0.742), 0.006, px);
    // a broken ring
    i += line(abs(r - 0.705), 0.005, px) * step(0.36, fract((a - turn * 0.6) / 6.2832 * 30.0));
    // the figure, turning the other way: al is the angle from the nearest corner, am from the middle of the nearest side
    let a2 = a - turn * 0.7;
    let f = floor(a2 / seg + 0.5);
    let al = a2 - f * seg;
    var am = a2 + seg * 0.5;
    am -= floor(am / seg + 0.5) * seg;
    let dr = length(r * vec2(cos(al), sin(al)) - vec2(0.66, 0.0));
    let clear = smoothstep(0.088, 0.1, dr) * step(r, 0.672);
    i += line(abs(r * cos(am) - 0.66 * cos(seg * 0.5)), 0.006, px) * clear;
    // the star through it, and the rosette
    var star = 9.0;
    var rose = 9.0;
    for (var j = -1; j <= 1; j++) {
        let aj = al + f32(j) * seg;
        let p = r * vec2(cos(aj), sin(aj));
        if sides > 3.5 {
            star = min(star, abs(p.x - 0.66 * cos(seg)) + step(seg, abs(aj)) * 9.0);
        }
        rose = min(rose, abs(length(p - vec2(0.33, 0.0)) - 0.33));
    }
    if sides < 3.5 {
        star = abs(r * cos(al) - 0.66 * cos(seg * 0.5));
    }
    i += line(star, 0.005, px) * clear * 0.9 + line(rose, 0.004, px) * clear * step(0.37, r) * 0.55;
    // a roundel at each corner, with its rune
    let q = r * vec2(cos(al), sin(al)) - vec2(0.66, 0.0);
    i += line(abs(dr - 0.088), 0.006, px) + glyph(f * 7.0 + 11.0, vec2(q.y, q.x) / 0.125 + 0.5) * step(dr, 0.08);
    // within: two rings, a smaller band of runes going the other way, a small figure, and the heart
    i += line(abs(r - 0.36), 0.007, px) + line(abs(r - 0.335), 0.004, px) + line(abs(r - 0.225), 0.005, px);
    let k2 = (a - turn * 1.3) / 6.2832 * 12.0;
    i += glyph(floor(k2) * 3.0 + 17.0, vec2(fract(k2) * 1.2 - 0.1, (r - 0.238) / 0.088));
    var a3 = a + turn * 1.1 + seg * 0.5;
    a3 -= floor(a3 / seg + 0.5) * seg;
    i += line(abs(r * cos(a3) - 0.2 * cos(seg * 0.5)), 0.005, px) * step(r, 0.205);
    i += (1.0 - smoothstep(0.035, 0.05, r)) * 1.5 + line(abs(r - 0.085), 0.004, px);
    return i * reveal(r, a, written);
}

// How much of a circle is written at a place in it: the rim first, then the runes and the figure, then what is within;
// each part drawn round by a bright point.
fn reveal(r: f32, a: f32, written: f32) -> f32 {
    var zone = 3.0;
    if r > 0.89 { zone = 0.0; } else if r > 0.69 { zone = 1.0; } else if r > 0.345 { zone = 2.0; }
    let pz = clamp(written * 4.6 - zone, 0.0, 1.0);
    let af = fract(a / 6.2832 + 0.27 * zone + 0.5);
    return step(af, pz) + (1.0 - step(1.0, pz)) * step(0.001, pz) * exp(-(af - pz) * (af - pz) * 1600.0) * 2.5;
}

fn turned(p: vec2<f32>, a: f32) -> vec2<f32> {
    let cs = cos(a);
    let sn = sin(a);
    return vec2(cs * p.x - sn * p.y, sn * p.x + cs * p.y);
}

// how far p is from the stroke a-b
fn seg_d(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let ab = b - a;
    let t = clamp(dot(p - a, ab) / max(dot(ab, ab), 1e-6), 0.0, 1.0);
    return length(p - a - ab * t);
}

// The other circles (see `magic::seal::style`): each the same hand, drawn differently.

// a ring of runes, a ring of dots going the other way, a broken ring, and little else
fn runes_seal(c: vec2<f32>, turn: f32, written: f32, px: f32) -> f32 {
    let r = length(c);
    if r > 1.0 || written <= 0.0 {
        return 0.0;
    }
    let a = atan2(c.y, c.x);
    var i = line(abs(r - 0.965), 0.016, px) + line(abs(r - 0.93), 0.004, px) + line(abs(r - 0.72), 0.005, px);
    let k1 = (a + turn) / 6.2832 * 16.0;
    i += glyph(floor(k1) * 5.0 + 1.0, vec2(fract(k1) * 1.1 - 0.05, (r - 0.745) / 0.17)) * 1.2;
    let k2 = (a - turn * 0.8) / 6.2832 * 24.0;
    i += 1.0 - smoothstep(0.012, 0.02 + px, length(vec2((fract(k2) - 0.5) * 6.2832 / 24.0 * r, r - 0.6)));
    i += line(abs(r - 0.48), 0.005, px) * step(0.45, fract((a + turn * 0.5) / 6.2832 * 6.0));
    i += (1.0 - smoothstep(0.03, 0.045, r)) * 1.2;
    return i * reveal(r, a, written);
}

// the figure alone: its star from corner to corner but one, a roundel and a rune at each corner, a double rim, and
// within the same figure small, turning the other way
fn star_seal(c: vec2<f32>, sides: f32, turn: f32, written: f32, px: f32) -> f32 {
    let r = length(c);
    if r > 1.0 || written <= 0.0 {
        return 0.0;
    }
    let a = atan2(c.y, c.x);
    let sg = 6.2832 / sides;
    var i = line(abs(r - 0.97), 0.012, px) + line(abs(r - 0.92), 0.006, px);
    let a2 = a - turn * 0.5;
    let f = floor(a2 / sg + 0.5);
    let al = a2 - f * sg;
    let p = r * vec2(cos(al), sin(al));
    let big = 0.84;
    var d = 9.0;
    for (var j = -2; j <= 1; j++) {
        let c0 = big * vec2(cos(f32(j) * sg), sin(f32(j) * sg));
        let c1 = big * vec2(cos(f32(j + 1) * sg), sin(f32(j + 1) * sg));
        let c2 = big * vec2(cos(f32(j + 2) * sg), sin(f32(j + 2) * sg));
        d = min(d, seg_d(p, c0, select(c2, c1, sides < 4.5)));
    }
    i += line(d, 0.008, px);
    let q = p - vec2(big, 0.0);
    let dr = length(q);
    i += line(abs(dr - 0.075), 0.006, px) + glyph(f * 7.0 + 11.0, vec2(q.y, q.x) / 0.11 + 0.5) * step(dr, 0.068);
    i += line(abs(r - 0.4), 0.006, px);
    let a3 = a + turn * 0.9;
    let f3 = floor(a3 / sg + 0.5);
    let al3 = a3 - f3 * sg;
    let p3 = r * vec2(cos(al3), sin(al3));
    let small = 0.32;
    i += line(min(seg_d(p3, small * vec2(cos(-sg), sin(-sg)), vec2(small, 0.0)), seg_d(p3, vec2(small, 0.0), small * vec2(cos(sg), sin(sg)))), 0.005, px);
    i += (1.0 - smoothstep(0.04, 0.055, r)) * 1.4;
    return i * reveal(r, a, written);
}

// a clock face: the minutes and the hours, a rune for each hour, and the hands going round (backwards, if the spell
// turns time back; not at all, if it holds it)
fn clock_seal(c: vec2<f32>, turn: f32, written: f32, px: f32) -> f32 {
    let r = length(c);
    if r > 1.0 || written <= 0.0 {
        return 0.0;
    }
    let a = atan2(c.y, c.x);
    var i = line(abs(r - 0.965), 0.014, px) + line(abs(r - 0.9), 0.005, px);
    let m = a / 6.2832 * 60.0;
    let mi = floor(m + 0.5);
    let hour = step(fract(mi / 5.0 + 0.01), 0.05);
    let along = abs(m - mi) / 60.0 * 6.2832 * r;
    i += line(along, mix(0.003, 0.008, hour), px) * step(mix(0.865, 0.81, hour), r) * step(r, 0.9);
    let k = a / 6.2832 * 12.0 + 0.5;
    i += glyph(floor(k) * 3.0 + 2.0, vec2(fract(k) * 1.3 - 0.15, (r - 0.64) / 0.14));
    i += line(abs(r - 0.6), 0.004, px) + line(abs(r - 0.25), 0.004, px);
    let h1 = vec2(cos(turn * 0.3), sin(turn * 0.3));
    let h2 = vec2(cos(turn * 2.0), sin(turn * 2.0));
    let h3 = vec2(cos(-turn * 4.0), sin(-turn * 4.0));
    i += line(seg_d(c, vec2(0.0), h1 * 0.36), 0.018, px) + line(seg_d(c, vec2(0.0), h2 * 0.55), 0.009, px) + line(seg_d(c, -h3 * 0.1, h3 * 0.5), 0.003, px) * 0.8;
    i += line(abs(r - 0.06), 0.012, px) + (1.0 - smoothstep(0.025, 0.035, r));
    return i * reveal(r, a, written);
}

// rings within rings, wavering against one another, and short strokes going out between them: the rings of a tree,
// the ripples on water
fn ripple_seal(c: vec2<f32>, sides: f32, turn: f32, written: f32, px: f32) -> f32 {
    let r = length(c);
    if r > 1.0 || written <= 0.0 {
        return 0.0;
    }
    let a = atan2(c.y, c.x);
    var i = line(abs(r - 0.965), 0.008, px);
    for (var k = 0; k < 5; k++) {
        let fk = f32(k);
        let rk = 0.2 + fk * 0.165;
        let w = 0.02 * sin(a * sides + turn * (1.0 + fk * 0.6) * (1.0 - 2.0 * f32(k % 2)) + fk * 1.3);
        i += line(abs(r - rk - w), 0.007 - fk * 0.0006, px);
    }
    let n = sides * 2.0;
    let ks = (a + turn * 0.2) / 6.2832 * n;
    let sd = abs(fract(ks) - 0.5) / n * 6.2832 * r;
    i += line(sd, 0.004, px) * step(0.5, fract(r * 2.9 + floor(ks) * 0.37)) * step(0.2, r) * step(r, 0.92) * 0.7;
    i += 1.0 - smoothstep(0.04, 0.06, r);
    return i * reveal(r, a, written);
}

// a sun: rays about a ring, a band of runes within it, and a bright heart
fn sun_seal(c: vec2<f32>, sides: f32, turn: f32, written: f32, px: f32) -> f32 {
    let r = length(c);
    if r > 1.0 || written <= 0.0 {
        return 0.0;
    }
    let a = atan2(c.y, c.x);
    let n = sides * 2.0;
    let tri = abs(fract((a + turn * 0.4) / 6.2832 * n) - 0.5) * 2.0;
    var i = line(abs(r - (0.97 - 0.36 * tri)) * 0.6, 0.006, px) * step(0.6, r);
    let mid = abs(fract((a - turn * 0.25) / 6.2832 * n + 0.5) - 0.5) / n * 6.2832 * r;
    i += line(mid, 0.004, px) * step(0.64, r) * step(r, 0.86) * 0.8;
    i += line(abs(r - 0.6), 0.01, px) + line(abs(r - 0.56), 0.004, px);
    let k = (a + turn) / 6.2832 * 14.0;
    i += glyph(floor(k) * 5.0 + 7.0, vec2(fract(k) * 1.15 - 0.07, (r - 0.39) / 0.14));
    i += line(abs(r - 0.36), 0.005, px) + line(abs(r - 0.21), 0.007, px) + (1.0 - smoothstep(0.1, 0.2, r)) * 0.6;
    return i * reveal(r, a, written);
}

// a crescent moon among five small stars, within a dotted rim
fn moon_seal(c: vec2<f32>, turn: f32, written: f32, px: f32) -> f32 {
    let r = length(c);
    if r > 1.0 || written <= 0.0 {
        return 0.0;
    }
    let a = atan2(c.y, c.x);
    var i = line(abs(r - 0.96), 0.008, px) + line(abs(r - 0.9), 0.004, px) * step(0.35, fract(a / 6.2832 * 40.0 + turn * 0.1));
    let ct = turned(c, turn * 0.3);
    let cres = max(length(ct) - 0.62, -(length(ct - vec2(0.27, 0.1)) - 0.52));
    i += line(abs(cres), 0.009, px) + (1.0 - smoothstep(-0.03, 0.0, cres)) * 0.22;
    for (var k = 0; k < 5; k++) {
        let ak = f32(k) * 1.2566 + turn * 0.2;
        let q = c - vec2(cos(ak), sin(ak)) * 0.78;
        i += max(max(0.0, 1.0 - abs(q.x) / 0.01 - abs(q.y) / 0.085), max(0.0, 1.0 - abs(q.y) / 0.01 - abs(q.x) / 0.085)) * 1.3;
    }
    return i * reveal(r, a, written);
}

// three claw marks torn across the circle, broad in their middles, within a broken rim
fn claw_seal(c: vec2<f32>, turn: f32, written: f32, px: f32) -> f32 {
    let r = length(c);
    if r > 1.0 || written <= 0.0 {
        return 0.0;
    }
    let a = atan2(c.y, c.x);
    var i = line(abs(r - 0.96), 0.012, px) + line(abs(r - 0.88), 0.004, px) * step(0.5, fract(a / 6.2832 * 18.0 - turn * 0.3));
    let ct = turned(c, turn * 0.15);
    let along = dot(ct, vec2(0.57, 0.82));
    for (var k = 0; k < 3; k++) {
        let d = abs(length(ct - vec2(1.9, -1.3)) - (2.3 + (f32(k) - 1.0) * 0.3));
        i += line(d, 0.034 * max(1.0 - along * along * 1.3, 0.05), px) * step(abs(along), 0.8);
    }
    return i * reveal(r, a, written);
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    // (a seal seen edge on is not drawn: its lines would smear across the whole of it, a pale plate in the air)
    let cr = cross(dpdx(in.w), dpdy(in.w));
    let len = length(cr);
    let facing = select(1.0, abs(dot(cr / max(len, 1e-12), normalize(view.world_position - in.w))), len > 1e-10);
    let side_on = smoothstep(0.12, 0.35, facing);
    let px = min(max(fwidth(in.c.x), fwidth(in.c.y)), 0.12);
    // (which circle it is, and its figure's corners: see `magic::seal::style`)
    let style = floor(in.a.w / 100.0 + 0.001);
    let sides = in.a.w - style * 100.0;
    var sg = 0.0;
    switch i32(style) {
        case 1: { sg = runes_seal(in.c, in.b.x, in.b.y, px); }
        case 2: { sg = star_seal(in.c, sides, in.b.x, in.b.y, px); }
        case 3: { sg = clock_seal(in.c, in.b.x, in.b.y, px); }
        case 4: { sg = ripple_seal(in.c, sides, in.b.x, in.b.y, px); }
        case 5: { sg = sun_seal(in.c, sides, in.b.x, in.b.y, px); }
        case 6: { sg = moon_seal(in.c, in.b.x, in.b.y, px); }
        case 7: { sg = claw_seal(in.c, in.b.x, in.b.y, px); }
        default: { sg = sigil(in.c, sides, in.b.x, in.b.y, px); }
    }
    let s = min(sg, 1.6) * in.b.z * side_on;
    // (a soft light under the figure, so that it lights what it lies on)
    let r = length(in.c);
    let under = (1.0 - smoothstep(0.0, 1.0, r)) * 0.08 * in.b.z * min(in.b.y * 2.0, 1.0) * side_on;
    let col = in.a.rgb * (s + under);
    if max(col.r, max(col.g, col.b)) < 0.002 {
        discard;
    }
    return vec4(col, 0.0);
}
