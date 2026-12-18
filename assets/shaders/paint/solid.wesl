// Solid things (trunks, rocks, standing stones, the bridge and the tower) are painted the way a brush would do them:
// a few broad planes of colour with dark lines drawn between (cracks in bark, the joints of rock), each plane a
// little lighter on the edge it turns to the sun and darker on the other. There is no grain or speckle anywhere.
//
// Ported from Small Magic by Patch (src/paint.js, MIT licence, version 2.2.1).

import bevy_pbr::render::forward_io::VertexOutput;
import super::air::{eye, sun_dir, sun_col, sky_col, a_noise, a_noise3, cells3, air, lit, lamps, drift};

struct Solid {
    // x: 0 bark, 1 rock, 2 plain painted; y: how many planes to a metre; z: its own seed; w: how much moss
    kind: vec4<f32>,
    // rgb: the green of its moss; a: detail (0 cheap .. 1 full)
    moss: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> solid: Solid;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let w = in.world_position.xyz;
    var tint = vec3(0.6);
@if(VERTEX_COLORS)
    tint = in.color.rgb;
    // (what glows of itself: embers, crystals, lava)
    if max(tint.r, max(tint.g, tint.b)) > 1.05 {
        return vec4(air(tint, w), 1.0);
    }
    var n = normalize(in.world_normal);
    let kind = solid.kind;
    let is_rock = step(0.5, kind.x) * step(kind.x, 1.5);
    let plain = step(1.5, kind.x);
    // (rock: its planes are flat, whatever its mesh says)
    if is_rock > 0.5 {
        let f = normalize(cross(dpdx(w), dpdy(w)));
        n = normalize(mix(n, f * sign(dot(f, n)), 0.75));
    }
    var alb = tint;
    if plain < 0.5 {
        let sp = (w + kind.z) * select(vec3(1.0, 0.22, 1.0), vec3(1.0), is_rock > 0.5) * kind.y;
        var edge = 1.0;
        var id = vec3(0.5);
        var mid = vec3(0.0, 0.0, 1.0);
        if solid.moss.a > 0.5 {
            let c = cells3(sp);
            edge = c.edge;
            id = c.id;
            mid = c.centre;
        } else {
            id = vec3(a_noise3(sp), a_noise3(sp + 7.0), 0.5);
            edge = 0.5;
        }
        alb = tint * (mix(0.8, 0.9, is_rock) + mix(0.4, 0.2, is_rock) * id.x);
        // each plane: lighter on the edge it turns to the sun, darker on the other; and a dark line between planes
        let ss = select(normalize(sun_dir() * vec3(1.0, 0.22, 1.0)), sun_dir(), is_rock > 0.5);
        let bevel = (1.0 - smoothstep(0.03, 0.26, edge)) * dot(normalize(-mid + 1e-4), ss);
        alb *= 1.0 + mix(0.32, 0.22, is_rock) * bevel;
        if is_rock < 0.5 {
            alb *= 0.86 + 0.28 * smoothstep(0.35, 0.65, a_noise(vec2(dot(w.xz, vec2(1.7, 1.3)) * 1.6, w.y * 0.35) + kind.z));
        }
        alb = mix(alb, tint * mix(vec3(0.3, 0.26, 0.4), vec3(0.62, 0.6, 0.66), is_rock), (1.0 - smoothstep(0.012, mix(0.05, 0.03, is_rock), edge)) * mix(1.0, 0.8, is_rock));
    } else {
        alb = tint * (0.92 + 0.16 * a_noise3(w * 1.3));
    }
    // moss where it faces the sky, in patches
    let mossy = kind.w * smoothstep(0.25, 0.75, n.y + (a_noise3(w * 1.4) - 0.5) * 0.9);
    alb = mix(alb, solid.moss.rgb * (0.7 + 0.3 * a_noise3(w * 3.0)), mossy);
    let sl = smoothstep(-0.05, 0.5, dot(n, sun_dir())) * drift(w.xz);
    var c = lit(alb, sl, 0.35 + 0.65 * (n.y * 0.5 + 0.5));
    // (stone in shade is grey with a little of the sky in it, and takes some warmth up from the grass)
    if is_rock > 0.5 {
        let sky = sky_col();
        c = alb * (sun_col() * sl + mix(sky, vec3(dot(sky, vec3(0.3333))), 0.6) * (0.7 + 0.5 * (n.y * 0.5 + 0.5)) + vec3(0.07, 0.09, 0.03) * (1.0 - n.y) * 0.8);
    }
    c += alb * lamps(w, in.position.xy);
    return vec4(air(c, w), 1.0);
}
