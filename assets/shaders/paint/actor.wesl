// Everything with a modelled surface (heroes, creatures, houses, the crypt) painted under the same sun, sky and air
// as the land: the base colour from its own texture, then lit the painter's way. A soft rim of sky light keeps a
// figure apart from what is behind it; and those who walk under trees take the trees' shade.
//
// The lighting is after Small Magic by Patch (src/paint.js, src/air.js, MIT licence, version 2.2.1).

import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::alpha_discard,
    forward_io::{VertexOutput, FragmentOutput},
};
import super::air::{now, eye, sun_dir, sun_col, sky_col, air, lit, lamps, a_noise, a_hash, drift};

struct PaintActor {
    // x: take the trees' shade, y: rim of sky light, z: how much warmth the ground gives back, w: the skin (0 its own
    // colours, 1 lava, 3 sand)
    flags: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> paint_actor: PaintActor;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var t_shade: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var s_shade: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var<uniform> paint_tint: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var<uniform> paint_skin: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var<uniform> paint_hair: vec4<f32>;

// The figures' own skin (one light peach, darker where it is shaded) takes the figure's tone, its shading kept; their
// hair (the second field of their palette's top row, light at its top and dark at its foot) takes the figure's hair
// colour. See `crate::appearance`.
fn restyle(c: vec3<f32>, uv: vec2<f32>) -> vec3<f32> {
    var o = c;
    if paint_skin.a > 0.0 {
        // (close to the line from the skin's light to its shade: #f8ccab .. #f2a87e)
        let a = vec3(0.939, 0.604, 0.407);
        let b = vec3(0.888, 0.392, 0.209);
        let ab = b - a;
        let t = clamp(dot(c - a, ab) / dot(ab, ab), 0.0, 1.0);
        let d = distance(c, a + ab * t);
        let k = 1.0 - smoothstep(0.03, 0.07, d);
        o = mix(o, c * paint_skin.rgb / a, k);
    }
    if paint_hair.a > 0.0 {
        let cell = vec2(fract(uv.x) * 8.0, fract(uv.y) * 4.0);
        if cell.x >= 1.0 && cell.x < 2.0 && cell.y < 1.0 {
            let f = cell.y;
            o = paint_hair.rgb * mix(1.0, 0.42, f * f);
        }
    }
    return o;
}

// Dye a figure's clothes: what is coloured takes the dye's colour at its own lightness, but skin, hair, steel, bone
// and anything grey keep their own (so a bandit in red has a face, not a red one).
fn dye(c: vec3<f32>, t: vec4<f32>) -> vec3<f32> {
    if t.a <= 0.0 {
        return c;
    }
    let mx = max(c.r, max(c.g, c.b));
    let mn = min(c.r, min(c.g, c.b));
    let sat = (mx - mn) / max(mx, 1e-4);
    // (skin: warm, light, the green between the red and the blue)
    let warm = step(c.b, c.g) * step(c.g, c.r);
    let mid = (c.g - c.b) / max(c.r - c.b, 1e-4);
    let skin = warm * smoothstep(0.18, 0.4, mx) * (1.0 - smoothstep(0.12, 0.3, abs(mid - 0.42))) * (1.0 - smoothstep(0.55, 0.8, sat));
    let k = smoothstep(0.12, 0.4, sat) * smoothstep(0.015, 0.06, mx) * (1.0 - skin) * t.a;
    let lum = dot(c, vec3(0.3, 0.55, 0.15));
    let tl = max(dot(t.rgb, vec3(0.3, 0.55, 0.15)), 1e-3);
    return mix(c, t.rgb * (lum / tl) * 1.1, k);
}

// A house's surfaces painted as what they are made of, read from their colour: grey walls laid as stone in courses
// with their mortar, roofs as rows of tiles or shingles, brown as boards with their grain, pale as plaster.
fn build(c_in: vec3<f32>, w: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    var c = c_in;
    let an = abs(n);
    // (the kit's houses are cold blue; in this warm light their roofs are terracotta and their walls warm stone)
    let lum0 = dot(c, vec3(0.3, 0.55, 0.15));
    if c.b > c.r * 1.08 && c.b > c.g {
        if an.y > 0.3 && n.y > 0.0 {
            c = vec3(0.62, 0.25, 0.12) * clamp(lum0 / 0.22, 0.4, 1.6);
        } else {
            c = vec3(1.06, 1.0, 0.9) * min(lum0 * 1.2, 0.6);
        }
    }
    let mx = max(c.r, max(c.g, c.b));
    let mn = min(c.r, min(c.g, c.b));
    let sat = (mx - mn) / max(mx, 1e-4);
    let lum = dot(c, vec3(0.3, 0.55, 0.15));
    var uv = w.xy;
    if an.y > max(an.x, an.z) {
        uv = w.xz;
    } else if an.x > an.z {
        uv = w.zy;
    }
    let up_facing = an.y > 0.3 && an.y < 0.97;
    if up_facing && sat > 0.25 {
        // a roof: rows of tiles down its slope, each row darker at its lower edge, each tile its own
        let row = w.y * 6.5;
        let r = fract(row);
        let tile = a_hash(vec2(floor(row), floor((uv.x + uv.y) * 4.0 + floor(row) * 0.5)));
        let k = (0.7 + 0.36 * smoothstep(0.0, 0.85, r)) * (0.84 + 0.3 * tile) * (1.0 - 0.4 * (1.0 - smoothstep(0.0, 0.08, r)));
        return c * k;
    }
    if sat < 0.2 && lum > 0.03 && lum < 0.68 {
        // stone, laid in courses: the mortar between, each stone a little different
        let course = uv.y * 3.4;
        let row = floor(course);
        let x = uv.x * 2.1 + row * 0.5;
        let ex = min(fract(x), 1.0 - fract(x)) / 2.1;
        let ey = min(fract(course), 1.0 - fract(course)) / 3.4;
        let mortar = 1.0 - smoothstep(0.012, 0.03, min(ex, ey));
        let stone = a_hash(vec2(floor(x), row));
        let face = 0.8 + 0.34 * stone + (a_noise(uv * 5.0) - 0.5) * 0.16;
        let warmth = mix(vec3(0.96, 0.98, 1.04), vec3(1.05, 1.0, 0.93), stone);
        return mix(c * face * warmth, c * 0.32, mortar * 0.85);
    }
    if c.r > c.g && c.g > c.b && sat > 0.3 && lum < 0.3 {
        // boards: a dark line between each, the grain along them
        let plank = uv.y * 4.5;
        let seam = 1.0 - smoothstep(0.02, 0.07, min(fract(plank), 1.0 - fract(plank)));
        let grain = a_noise(vec2(uv.x * 1.2, uv.y * 40.0) + floor(plank) * 7.0);
        let k = (0.86 + 0.24 * grain) * (0.92 + 0.14 * a_hash(vec2(floor(plank), 3.0)));
        return mix(c * k, c * 0.4, seam * 0.7);
    }
    if lum >= 0.68 && sat < 0.3 {
        // plaster: laid on by hand, never quite even
        return c * (0.92 + 0.1 * a_noise(uv * 2.5) + 0.04 * a_noise(uv * 11.0));
    }
    return c * (0.94 + 0.1 * a_noise(uv * 3.0));
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    pbr.material.base_color = alpha_discard(pbr.material.flags, pbr.material.alpha_cutoff, pbr.material.base_color);
    var base = pbr.material.base_color;
    // (dyed first, while the skin is still the figure's own and known for skin; then the skin and hair restyled)
    base = vec4(dye(base.rgb, paint_tint), base.a);
@if(VERTEX_UVS_A)
    base = vec4(restyle(base.rgb, in.uv), base.a);
    // (a house is painted as what it is made of)
    if paint_actor.flags.x < 0.5 {
        base = vec4(build(base.rgb, pbr.world_position.xyz, pbr.N), base.a);
    }
    let n = pbr.N;
    // a skin over a creature's own colours: the pattern is read from the way each face turns and from the creature's
    // own colours, so that it goes with the creature as it moves and does not slide over it
    var glow = vec3(0.0);
    let skin = paint_actor.flags.w;
    if skin > 0.5 {
        let own = dot(base.rgb, vec3(0.3, 0.55, 0.15));
        let p = n * 2.6 + vec3(own * 7.0);
        let k1 = a_noise(p.xz * 1.3 + vec2(p.y * 2.1, own * 11.0));
        let k2 = a_noise(p.zy * 3.7 + vec2(5.0, own * 17.0));
        let k = k1 * 0.62 + k2 * 0.38;
        if skin < 1.5 {
            // lava: black and brown rock in plates, the cracks between them glowing, throbbing slowly as if it
            // breathed; hotter underneath
            let vein = 1.0 - smoothstep(0.015, 0.075, abs(k - 0.5));
            let plate = a_noise(p.xy * 2.2 + 13.0);
            base = vec4(mix(vec3(0.07, 0.05, 0.045), vec3(0.2, 0.12, 0.08), plate) * (0.8 + 0.4 * k2), base.a);
            let beat = 0.72 + 0.28 * sin(now() * 2.2 + k1 * 9.0);
            glow = vec3(5.2, 1.55, 0.3) * vein * beat + vec3(1.1, 0.3, 0.05) * smoothstep(0.1, 0.9, -n.y) * beat;
        } else {
            // sand: pale dusty bands round the body, darker between, grain in them
            let band = 0.5 + 0.5 * sin((own * 40.0 + k1 * 3.0) * 3.14159);
            let sand = mix(vec3(0.62, 0.5, 0.33), vec3(0.86, 0.74, 0.52), band);
            base = vec4(sand * (0.86 + 0.24 * k2), base.a);
        }
    }
    // (laid on in patches, as paint is: each facing of the shape a little lighter or darker, warmer or cooler; the
    // patches go with the thing as it turns, not across it)
    let dab = a_noise(n.xz * 2.4 + vec2(n.y * 3.1, n.y * 1.3)) * 0.6 + a_noise(n.zy * 5.3 + 7.0) * 0.4;
    base = vec4(base.rgb * (0.88 + 0.26 * dab) * mix(vec3(1.0), vec3(1.04, 1.0, 0.94), dab), base.a);
    let v = pbr.V;
    let w = pbr.world_position.xyz;
    let flags = paint_actor.flags;
    let shade = mix(1.0, textureSampleLevel(t_shade, s_shade, (w.xz + 1216.0) / 2432.0, 0.0).r * drift(w.xz), flags.x);
    let ndl = dot(n, sun_dir());
    // (light and shade meet in a short soft edge, as a painter puts them, not a long grey slope)
    let sl = smoothstep(-0.02, 0.22, ndl) * shade;
    var c = lit(base.rgb, sl, 0.35 + 0.65 * (n.y * 0.5 + 0.5));
    // a darker edge where the light turns away, and the shadow side a little deeper and cooler
    c *= 1.0 - 0.16 * exp(-pow((ndl - 0.06) / 0.1, 2.0)) * shade;
    // (what faces down takes a little warmth up from the grass)
    c += base.rgb * vec3(0.07, 0.09, 0.03) * max(-n.y, 0.0) * flags.z;
    // a rim of sky light
    let rim = pow(1.0 - max(dot(n, v), 0.0), 3.0);
    c += base.rgb * sky_col() * rim * 0.45 * flags.y + sun_col() * rim * smoothstep(0.0, 0.6, ndl) * 0.12 * flags.y * shade;
    // against the sun, a figure's edge is lit through, as the grass is
    c += mix(base.rgb, vec3(1.0), 0.35) * sun_col() * rim * rim * pow(max(dot(-v, sun_dir()), 0.0), 2.0) * 0.9 * flags.y * shade;
    c += base.rgb * lamps(w, in.position.xy);
    c += pbr.material.emissive.rgb + glow;
    var out: FragmentOutput;
    out.color = vec4(air(c, w), base.a);
    // (blended things are drawn premultiplied)
@if(PREMULTIPLY_ALPHA)
    out.color = vec4(out.color.rgb * out.color.a, out.color.a);
    return out;
}
