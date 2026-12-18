// The sky: deep blue overhead going pale to the horizon, warm about the sun, and heaped clouds with level bottoms,
// bigger and closer together toward the horizon, painted in three tones: lit where they face the sun, rose in
// their bodies, blue underneath.
//
// Ported from Small Magic by Patch (src/meadow/world.js, MIT licence, version 2.2.1).

import bevy_pbr::render::forward_io::VertexOutput;
import super::air::{now, eye, sun_dir};

struct Sky {
    zenith: vec4<f32>,
    horizon: vec4<f32>,
    cloud: vec4<f32>,
    cloud_mid: vec4<f32>,
    cloud_shade: vec4<f32>,
    // x: how much cloud (0.6 is Small Magic's), y: octaves, z: sun glow, w: darkness of the ground below the horizon
    params: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> sky: Sky;

fn h2(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

fn n2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    var f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(h2(i), h2(i + vec2(1.0, 0.0)), f.x), mix(h2(i + vec2(0.0, 1.0)), h2(i + vec2(1.0, 1.0)), f.x), f.y);
}

fn fbm(p0: vec2<f32>) -> f32 {
    var s = 0.0;
    var a = 0.5;
    var p = p0;
    let oct = i32(sky.params.y);
    for (var i = 0; i < 5; i++) {
        if i >= oct {
            break;
        }
        s += a * n2(p);
        p = p * 2.03 + 7.1;
        a *= 0.5;
    }
    return s;
}

// how much cloud there is one way
fn cloud(d: vec3<f32>) -> f32 {
    let p = d.xz / (d.y + 0.2) * 1.35 + vec2(now() * 0.006, 0.0);
    let m = fbm(p * 0.9 + 3.0) + 0.22 * fbm(p * 3.3);
    return smoothstep(sky.params.x, sky.params.x + 0.16, m) * smoothstep(0.0, 0.07, d.y);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let d = normalize(in.world_position.xyz - eye());
    let sun = sun_dir();
    let up = clamp(d.y, 0.0, 1.0);
    let to_sun = max(dot(d, sun), 0.0);
    var col = mix(sky.horizon.rgb, sky.zenith.rgb, pow(up, 0.55));
    col = mix(col, vec3(1.0, 0.93, 0.8), pow(to_sun, 6.0) * 0.5 * sky.params.z);
    col += vec3(1.0, 0.9, 0.7) * (pow(to_sun, 900.0) * 30.0 + pow(to_sun, 60.0) * 0.5) * sky.params.z;
    // the stars of the void (by day as well: in the astral expanse there is no day), and its veils of nebula
    if sky.zenith.a > 0.0 {
        let az = atan2(d.z, d.x);
        let g = vec2(az * 160.0, d.y * 160.0);
        let cell = floor(g);
        let r = h2(cell);
        let tw = 0.6 + 0.4 * sin(now() * (1.5 + r * 3.0) + r * 40.0);
        let star = step(0.992, r) * (1.0 - smoothstep(0.05, 0.35, length(fract(g) - 0.5))) * tw;
        let big = step(0.9993, h2(cell + 17.0)) * (1.0 - smoothstep(0.0, 0.5, length(fract(g) - 0.5)));
        let neb = fbm(vec2(az * 2.2, d.y * 3.0) + 11.0);
        var nc = mix(vec3(0.35, 0.12, 0.6), vec3(0.1, 0.35, 0.7), smoothstep(0.3, 0.7, fbm(vec2(az * 1.3, d.y * 2.0) + 3.0)));
        let k = sky.zenith.a * smoothstep(-0.05, 0.1, d.y);
        col += (vec3(1.0, 0.95, 1.1) * (star * 1.6 + big * 3.0) + nc * smoothstep(0.42, 0.8, neb) * 0.6) * k;
    }
    let c = cloud(d);
    if c > 0.0 {
        let to_s = normalize(sun - d * dot(sun, d));
        let c2 = cloud(normalize(d + to_s * 0.045));
        let c3 = cloud(normalize(d - vec3(0.0, 0.05, 0.0)));
        let light = clamp((c - c2) * 2.2 + 0.55, 0.0, 1.0);
        let under = clamp((c3 - c) * 1.5 + 0.2, 0.0, 1.0);
        var cc = mix(sky.cloud_shade.rgb, sky.cloud_mid.rgb, smoothstep(0.15, 0.5, light));
        cc = mix(cc, sky.cloud.rgb, smoothstep(0.5, 0.85, light));
        cc = mix(cc, sky.cloud_shade.rgb * 0.9, under * 0.5);
        col = mix(col, cc, c * 0.96);
    }
    // (below the horizon: the sea's haze)
    col = mix(col, sky.horizon.rgb * sky.params.w, smoothstep(0.0, -0.12, d.y));
    return vec4(col, 1.0);
}
