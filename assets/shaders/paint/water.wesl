// Water: the bed seen through it where it is shallow, the sky in it where it is looked across, long soft ripples
// drawn out along the way it goes, painted streaks of light, glints where the sun is, and a pale line where it
// meets the land. Where frost has taken it, it is ice: cracked, and seen into.
//
// Ported from Small Magic by Patch (src/meadow/world.js, MIT licence, version 2.2.1).

import bevy_pbr::render::forward_io::VertexOutput;
import super::air::{now, eye, sun_dir, sun_col, a_noise, a_hash, air, lit, lamps};
import super::dyn::{pd_at, state_at};
import super::maps::{height_at, zone_at, in_map};

struct Water {
    deep: vec4<f32>,
    shallow: vec4<f32>,
    sky_low: vec4<f32>,
    sky_high: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(9) var<uniform> water: Water;

// cracks in ice: long and nearly straight, running a few ways, each there for a stretch and then not
fn cracks(p0: vec2<f32>) -> f32 {
    var m = 0.0;
    let p = p0 + (vec2(a_noise(p0 * 0.3), a_noise(p0 * 0.3 + 19.0)) - 0.5) * 1.8 + (vec2(a_noise(p0 * 1.9 + 7.0), a_noise(p0 * 1.9 + 43.0)) - 0.5) * 0.22;
    for (var k = 0; k < 3; k++) {
        let fk = f32(k);
        let an = fk * 1.07 + 0.4 + 0.3 * sin(fk * 5.0);
        let fr = 0.36 + 0.13 * fk;
        let d = vec2(cos(an), sin(an));
        let f = dot(p, d) * fr + fk * 3.7;
        let id = floor(f);
        let h = a_hash(vec2(id, fk * 7.0));
        let h2 = a_hash(vec2(id + 31.0, fk * 3.0));
        let there = smoothstep(0.5, 0.56, a_noise(vec2(id * 5.3 + fk * 11.0, dot(p, vec2(-d.y, d.x)) * 0.13 + h * 30.0)));
        m = max(m, (1.0 - smoothstep(0.0, 0.007 + 0.045 * h * h * h, abs(fract(f) - (0.25 + 0.5 * h2)) / fr)) * there);
    }
    return m;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let w = in.world_position.xyz;
    let xz = w.xz;
    let inside = in_map(xz);
    let ground = mix(-12.0, height_at(xz), inside);
    let depth = w.y - ground;
    if depth < -0.02 {
        discard;
    }
    let zw = zone_at(xz) * inside;
    let st = state_at(xz, zw) * inside;
    let v = normalize(eye() - w);
    let t = now();
    // ripples: long soft ones, drawn out along the way the water goes
    let f = xz * vec2(0.55, 1.6) + vec2(t * 0.35, 0.0);
    let r1 = a_noise(f);
    let r2 = a_noise(f * 2.3 + 9.0 - vec2(t * 0.2, 0.0));
    let n = normalize(vec3((r1 - 0.5) * 0.22, 1.0, (r2 - 0.5) * 0.22));
    let fres = pow(1.0 - max(dot(v, n), 0.0), 3.0);
    var bed = mix(water.shallow.rgb, water.deep.rgb, smoothstep(0.0, 1.6, depth));
    // (the moor's water is dark with peat: the forest weight of the land there, where the ground is low)
    let moor = 0.0;
    let rv = reflect(-v, n);
    let refl = mix(water.sky_low.rgb, water.sky_high.rgb, clamp(rv.y * 1.4, 0.0, 1.0));
    var col = mix(lit(bed, 0.75, 1.0), refl * (1.05 - 0.55 * moor), clamp(0.12 + fres * 0.85, 0.0, 1.0));
    // painted streaks of light on it, and where the sun is, glints
    col += vec3(1.0) * smoothstep(0.6, 0.74, r1 * 0.6 + r2 * 0.4) * 0.07;
    col += sun_col() * smoothstep(0.93, 0.97, a_noise(xz * vec2(3.0, 9.0) + vec2(t * 1.1, t * 0.3))) * pow(max(dot(rv, sun_dir()), 0.0), 6.0) * 5.0;
    // a pale line where it meets the land
    let foam = 1.0 - smoothstep(0.02, 0.12, depth + (a_noise(xz * 4.0 + t * 0.25) - 0.5) * 0.08);
    col = mix(col, vec3(1.25), foam * 0.75);
    // frozen: pale ice, cracked, with a little of the sky in it and no ripple
    let ice = smoothstep(0.3, 0.55, st.g) * (1.0 - smoothstep(0.7, 2.2, depth + (a_noise(xz * 0.3) - 0.5) * 0.8));
    if ice > 0.0 {
        let into = v.xz / max(v.y, 0.3);
        let body = a_noise(xz * 0.5 + 3.0) * 0.6 + a_noise(xz * 1.7) * 0.4;
        var ic = mix(vec3(0.22, 0.54, 0.8), vec3(0.62, 0.86, 0.97), body) * mix(1.08, 0.86, smoothstep(0.0, 0.6, depth));
        let c0 = cracks(xz);
        let c1 = cracks(xz - into * 0.1 + 31.0);
        let c2 = cracks(xz * 0.8 - into * 0.26 + 77.0);
        ic += vec3(0.2, 0.5, 0.8) * c2 * 0.4 + vec3(0.5, 0.82, 1.0) * c1 * 0.55;
        var iced = lit(ic, 0.85, 1.0);
        iced = mix(iced, mix(water.sky_low.rgb, water.sky_high.rgb, clamp(v.y * 1.4, 0.0, 1.0)) * 1.05, clamp(0.03 + pow(1.0 - max(v.y, 0.0), 3.0) * 0.3, 0.0, 0.35));
        iced = mix(iced, lit(vec3(0.93, 0.98, 1.0), 1.0, 1.0), c0 * 0.92);
        let drift = smoothstep(0.4, 0.68, a_noise(xz * 0.45 + 13.0) * 0.65 + a_noise(xz * 1.9 + 5.0) * 0.35);
        iced = mix(iced, lit(vec3(0.84, 0.93, 1.0), 0.92, 1.0), 0.1 + drift * 0.78);
        iced += sun_col() * pow(max(dot(reflect(-v, vec3(0.0, 1.0, 0.0)), sun_dir()), 0.0), 50.0) * 2.2 * (1.0 - drift);
        iced = mix(lit(vec3(0.96, 0.98, 1.0), 0.95, 1.0), iced, smoothstep(0.5, 0.96, st.g));
        col = mix(col, iced, ice);
    }
    col += mix(bed, vec3(1.0), 0.3) * lamps(w, in.position.xy);

    return vec4(air(col, w), 1.0);
}
