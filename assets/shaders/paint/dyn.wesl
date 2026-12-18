// What changes from moment to moment and from zone to zone: the wind, whoever walks through the grass, the marks
// that spells leave on the land, and each zone's greens. (Binding 0 of every painted world material.)
//
// After Small Magic by Patch (src/air.js, src/grass.js, MIT licence, version 2.2.1).

import super::air::{a_noise, a_hash};

struct PaintDyn {
    // xy: which way the wind blows, z: how hard, w: unused
    wind: vec4<f32>,
    // x: 1 if grass blades are drawn near the eye, y: how far until the ground is the grass's own colour, z: detail (0 low .. 2 high)
    params: vec4<f32>,
    // a blast going out over the land as a ring: x, z, radius now, strength
    shock: vec4<f32>,
    // up to four who bend the grass away from them: x, z, radius, strength
    push: array<vec4<f32>, 4>,
    // what spells have done to the land: x, z, radius, w = kind * 4 + strength (kind 0 fire, 1 frost, 2 overgrown)
    marks: array<vec4<f32>, 12>,
    // each zone's four greens (meadow, forest, ashen, frost): fresh, yellow, straw, lush
    greens: array<vec4<f32>, 16>,
    earth: vec4<f32>,
    sand: vec4<f32>,
    ash: vec4<f32>,
    frost: vec4<f32>,
}

// (held as a strip of texels, in the order of the struct above: wind 0, params 1, shock 2, push 3.., marks 7..,
// greens 19.., earth 35, sand 36, ash 37, frost 38, the hero 39)
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var t_dyn: texture_2d<f32>;

fn pd_at(i: i32) -> vec4<f32> {
    return textureLoad(t_dyn, vec2<i32>(i, 0), 0);
}

// What has been done to the ground at a place: r burnt, g frozen, b burning now, a overgrown. The Ashen wastes are
// burnt land with embers still alight in drifts; the Frost reach is rimed. (Its edges are ragged: it is read a little
// to one side, differently everywhere.)
fn state_at(xz: vec2<f32>, zw: vec4<f32>) -> vec4<f32> {
    let j = xz + vec2(sin(xz.y * 1.31 + sin(xz.x * 0.53) * 2.0), sin(xz.x * 1.17 + sin(xz.y * 0.61) * 2.0)) * 0.55
        + vec2(sin(xz.y * 4.3), sin(xz.x * 3.9)) * 0.16;
    var st = vec4(0.0);
    st.r = smoothstep(0.3, 0.7, zw.z);
    st.b = smoothstep(0.55, 0.9, zw.z) * smoothstep(0.72, 0.84, a_noise(j * 0.045 + 13.0) * 0.7 + a_noise(j * 0.21) * 0.3);
    st.g = smoothstep(0.3, 0.7, zw.w);
    for (var i = 0; i < 12; i++) {
        let m = pd_at(7 + i32(i));
        if m.z <= 0.0 {
            continue;
        }
        let d = distance(j, m.xy) / m.z;
        if d >= 1.0 {
            continue;
        }
        let a = 1.0 - smoothstep(0.7, 1.0, d + (a_noise(j * 0.9 + m.xy) - 0.5) * 0.25);
        let kind = floor(m.w * 0.25);
        let s = m.w - kind * 4.0;
        if kind < 0.5 {
            // (a spell's scorch is never burnt through as the Ashen wastes are: it is char of a warm umber (below 0.75,
            // see `char_col`), alight at its heart for a moment and with a rim of embers round it while it is fresh)
            st.r = max(st.r, a * min(0.7, s * 1.6));
            let rim = smoothstep(0.45, 0.72, d) * (1.0 - smoothstep(0.8, 0.97, d));
            st.b = max(st.b, a * (smoothstep(0.75, 1.0, s) * (1.0 - smoothstep(0.3, 0.6, d)) + smoothstep(0.35, 0.8, s) * rim * 0.75));
        } else if kind < 1.5 {
            st.g = max(st.g, a * min(1.0, s * 1.6));
        } else {
            st.a = max(st.a, a * min(1.0, s * 1.5));
        }
    }
    return st;
}

// The colour burnt ground is charred to: a warm umber where a spell has scorched it (st.r up to 0.7), the ash-black of
// the Ashen wastes where it is burnt through (st.r 1).
fn char_col(r: f32) -> vec3<f32> {
    return mix(vec3(0.14, 0.075, 0.035), pd_at(37).rgb, smoothstep(0.72, 0.95, r));
}

struct Meadow {
    root: vec3<f32>,
    tip: vec3<f32>,
}

// the land's colour at a place: at the foot of its grass, and at the tips (each zone has its own four greens)
fn meadow_old(xz: vec2<f32>, zw: vec4<f32>) -> Meadow {
    let a = a_noise(xz * 0.03 + 3.0) * 0.65 + a_noise(xz * 0.09 + 31.0) * 0.35;
    let lush = a_noise(xz * 0.07 + 17.0);
    let dry = a_noise(xz * 0.016 + 40.0);
    var tip = vec3(0.0);
    var sum = 0.0;
    for (var z = 0; z < 4; z++) {
        let w = zw[z];
        if w < 0.002 {
            continue;
        }
        var t = mix(pd_at(19 + i32(z * 4)).rgb, pd_at(19 + i32(z * 4 + 1)).rgb, smoothstep(0.3, 0.72, a));
        t = mix(t, pd_at(19 + i32(z * 4 + 2)).rgb, smoothstep(0.6, 0.86, dry) * 0.45);
        t = mix(t, pd_at(19 + i32(z * 4 + 3)).rgb, smoothstep(0.58, 0.9, lush) * 0.6);
        tip += t * w;
        sum += w;
    }
    tip /= max(sum, 1e-3);
    return Meadow(tip * vec3(0.2, 0.42, 0.5), tip);
}

// the land's colour at a place
fn meadow(xz: vec2<f32>, zw: vec4<f32>) -> Meadow {
    return meadow_old(xz, zw);
}

// the zone's straw colour (the odd dry blade)
fn straw(zw: vec4<f32>) -> vec3<f32> {
    return pd_at(19 + i32(2)).rgb * zw.x + pd_at(19 + i32(6)).rgb * zw.y + pd_at(19 + i32(10)).rgb * zw.z + pd_at(19 + i32(14)).rgb * zw.w;
}
