// Lightning, and the streams of a poured spell: strands with a width, white-hot down their middle, their colour round
// that, drawn toward the eye. The paths are worked out each frame on the CPU; this only paints them.
//
// After Small Magic by Patch (src/stroke.js, src/beam.js, MIT licence, version 2.2.1).

import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::mesh_functions::get_world_from_local;
import super::air::{now, a_noise};

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    // x: -1..1 across the strand, y: how far along it (0..1)
    @location(2) uv: vec2<f32>,
    // colour (bright) and how strong
    @location(8) col: vec4<f32>,
    // x: 0 a stroke of lightning, 1 a stream, 2 the sweep of a blade, 3 the line a bolt draws in flight; y: its
    // length; z: seed; w: (a blade) how far the sweep has come along it
    @location(9) k: vec4<f32>,
}

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) col: vec4<f32>,
    @location(2) @interpolate(flat) k: vec4<f32>,
}

@vertex
fn vertex(v: Vertex) -> Out {
    var out: Out;
    out.clip = view.clip_from_world * (get_world_from_local(v.instance_index) * vec4(v.position, 1.0));
    out.uv = v.uv;
    out.col = v.col;
    out.k = v.k;
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let u = in.uv.x;
    var c = vec3(0.0);
    if in.k.x < 0.5 {
        // a stroke: a white-hot core and a glow of its colour round it
        let core = exp(-u * u * 26.0);
        let glow = exp(-u * u * 3.0) * 0.55;
        c = mix(in.col.rgb, vec3(4.0, 4.0, 4.2), core * 0.8) * (core * 1.4 + glow) * in.col.a;
    } else if in.k.x > 2.5 {
        // the line a bolt draws behind it in flight: white-hot where it is now, its colour fading back along the way it came
        let v = in.uv.y;
        let core = exp(-u * u * 14.0);
        let glow = exp(-u * u * 2.5) * 0.45;
        c = mix(in.col.rgb, vec3(3.2, 3.1, 2.9), core * 0.65) * (core + glow) * pow(v, 1.6) * in.col.a;
    } else if in.k.x > 1.5 {
        // the sweep of a blade: a crescent of light laid along the way it went, drawn on as the blade goes and fading
        // behind it; its outer edge (u = 1) a hard bright line, its inner side soft
        let v = in.uv.y;
        let behind = in.k.w - v;
        if behind < 0.0 {
            discard;
        }
        let across = (u + 1.0) * 0.5;
        let edge = smoothstep(0.6, 0.93, across) * (1.0 - smoothstep(0.96, 1.0, across));
        let body = across * across * 0.85;
        let grain = 0.7 + 0.3 * a_noise(vec2(v * 36.0 + in.k.z, across * 4.0));
        let tip = exp(-behind * behind * 260.0) * 1.8;
        c = (in.col.rgb * body * grain + mix(in.col.rgb, vec3(3.4, 3.3, 3.0), 0.55) * (edge * 2.0 + tip * across)) * exp(-behind * 1.3) * in.col.a;
    } else {
        // a stream: brighter streams running along inside it, away from the hands, that wind about one another
        let v = in.uv.y * in.k.y;
        let t = now();
        let wind = (a_noise(vec2(v * 0.45 - t * 2.2, 3.0 + in.k.z)) - 0.5) * 2.4;
        let s1 = a_noise(vec2(u * 3.2 + wind, v * 0.6 - t * 8.0));
        let s2 = a_noise(vec2(u * 7.5 - wind, v * 1.5 - t * 13.0));
        let core = pow(max(1.0 - u * u, 0.0), 1.5);
        let body = core * (0.22 + 1.2 * s1 * s1 + 0.6 * s2 * s2 * core);
        let ends = smoothstep(0.0, 0.04, in.uv.y) * (1.0 - smoothstep(0.85, 1.0, in.uv.y));
        c = mix(in.col.rgb, vec3(3.0, 3.0, 3.2), smoothstep(0.45, 0.85, s1) * 0.5) * body * ends * in.col.a;
    }
    if max(c.r, max(c.g, c.b)) < 0.002 {
        discard;
    }
    return vec4(c, 0.0);
}
