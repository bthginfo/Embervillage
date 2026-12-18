// The ranges past the sea, one behind another, to the mountain: painted in planes, spurs that catch the sun on one
// side and are blue on the other, woods on the nearer ones in drifts along the crest and down the folds, and snow on
// the mountain lying further down in the gullies.
//
// Ported from Small Magic by Patch (src/meadow/world.js, MIT licence, version 2.2.1).

import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::mesh_functions::get_world_from_local;
import super::air::{a_noise, air, sun_col, sky_col};

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(5) color: vec4<f32>,
    // x: angle round, y: 0 top / 1 foot, z: height of its top, w: wood (+10 for the mountain)
    @location(8) dat: vec4<f32>,
}

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) col: vec3<f32>,
    @location(2) dat: vec4<f32>,
}

@vertex
fn vertex(v: Vertex) -> Out {
    var out: Out;
    let w = (get_world_from_local(v.instance_index) * vec4(v.position, 1.0)).xyz;
    out.clip = view.clip_from_world * vec4(w, 1.0);
    out.world = w;
    out.col = v.color.rgb;
    out.dat = v.dat;
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let a = in.dat.x;
    let top = in.dat.z;
    let down = clamp((top - in.world.y) / max(top, 1.0), 0.0, 1.0);
    let wood = in.dat.w % 10.0;
    let peak = step(5.0, in.dat.w);
    let spur = a_noise(vec2(a * 46.0 + down * 5.0, down * 3.0 + top * 0.01));
    let plane = smoothstep(0.42, 0.56, spur);
    var col = in.col * mix(0.62, 1.2, plane);
    col = mix(col, in.col * 0.5, wood * smoothstep(0.4, 0.6, a_noise(vec2(a * 120.0, down * 14.0))) * 0.6);
    let snow = peak * (1.0 - smoothstep(0.2, 0.34, down + (spur - 0.5) * 0.22)) * step(520.0, top);
    col = mix(col, mix(vec3(0.62, 0.74, 1.0), vec3(1.25, 1.2, 1.15), plane), snow);
    return vec4(air(col * (sun_col() * 0.75 + sky_col() * 0.6), in.world), 1.0);
}
