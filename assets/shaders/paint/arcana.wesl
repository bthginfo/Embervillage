// The solid shapes of the ascents' spells (see `src/magic/arcana.rs`): crystals of ice, lances and pillars of light,
// spires of rock with fire in their cracks, the arms of a kraken, domes and spheres, curtains of the northern lights,
// the black of the void, gates of vine. All of them are one mesh, written again each frame there is any of them, and
// drawn by this one shader; each vertex says which look it has. Styles:
//   0 crystal: ice, its body deeper where it is thick, a bright rim at grazing angles, veins and cracks inside,
//     glints, rime where it left the ground (after IceMaterial in Chiro Visuals' Elemental Sandbox);
//   1 energy: light with no body (fire, lightning, water, wind, the void's glow): bands of brightness running along
//     it, hotter at its core and at its edges;
//   2 rock: lit stone, with molten cracks glowing through it, hottest near the ground (after RockMaterial and
//     PyreMaterial);
//   3 flesh: a kraken's arm, mottled, its underside paler, its rim lit and glowing spots along it (after
//     KrakenMaterial);
//   4 shell: a dome or a sphere of light, nothing but its rim, a lattice and slow ripples (after FresnelAura and
//     Humpalumps' Aegis);
//   5 curtain: the northern lights, rays hanging down, green below and violet above (after Ultra Elements' Aurora Veil);
//   6 void: black that swallows the light, rimmed with violet fire (after Ultra Elements' Rift and Singularity);
//   7 vine: living green with glowing veins (after the Verdant Gate).
// Every shape grows in and is eaten away by noise as it goes, with a bright edge where it is eaten.
//
// The looks are ported from the spell effects on Patch (patch.gg/patch/abilities, MIT; patch.gg/patch/elements, MIT).

import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::mesh_functions::get_world_from_local;
import super::air::{now, sun_col, sky_col, sun_dir, a_noise3, air};

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    // already in the world
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    // around, along
    @location(2) uv: vec2<f32>,
    // first colour, style
    @location(8) a: vec4<f32>,
    // second colour, strength (fades it in and out)
    @location(9) b: vec4<f32>,
    // how far through its life (0..1), seed, how far eaten away (0..1), glow
    @location(10) c: vec4<f32>,
}

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) n: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) a: vec4<f32>,
    @location(4) b: vec4<f32>,
    @location(5) c: vec4<f32>,
}

@vertex
fn vertex(v: Vertex) -> Out {
    var out: Out;
    let w = (get_world_from_local(v.instance_index) * vec4(v.position, 1.0)).xyz;
    out.clip = view.clip_from_world * vec4(w, 1.0);
    out.world = w;
    out.n = v.normal;
    out.uv = v.uv;
    out.a = v.a;
    out.b = v.b;
    out.c = v.c;
    return out;
}

fn fbm(p: vec3<f32>) -> f32 {
    return a_noise3(p) * 0.55 + a_noise3(p * 2.03 + 17.1) * 0.3 + a_noise3(p * 4.11 - 9.7) * 0.15;
}

// ridges: 1 along the lines where noise crosses its middle
fn ridged(p: vec3<f32>) -> f32 {
    let n = 1.0 - abs(a_noise3(p) * 2.0 - 1.0);
    let m = 1.0 - abs(a_noise3(p * 2.1 + 5.3) * 2.0 - 1.0);
    return n * n * 0.65 + m * m * 0.35;
}

// a soft ceiling, so that terms peaking together do not burn white (as the Sandbox's Reinhard roll-off)
fn soft(c: vec3<f32>) -> vec3<f32> {
    return c / (1.0 + c * 0.22);
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let style = in.a.w;
    let ca = in.a.rgb;
    let cb = in.b.rgb;
    let power = in.b.w;
    let life = in.c.x;
    let seed = in.c.y;
    let eaten = in.c.z;
    let glow_k = in.c.w;
    let t = now();
    let to_eye = normalize(view.world_position - in.world);
    var n = normalize(in.n);
    // (seen from behind: its inside)
    if dot(n, to_eye) < 0.0 {
        n = -n;
    }
    let ndv = clamp(dot(n, to_eye), 0.0, 1.0);
    let rim = pow(1.0 - ndv, 2.2);
    // eaten away by noise as it goes, a bright seam at the edge of what is left
    let dn = fbm(in.world * 1.7 + seed * 31.0);
    let cut = dn - eaten * 1.15 + 0.05;
    if eaten > 0.001 && cut < 0.0 {
        discard;
    }
    let seam = select(0.0, 1.0 - smoothstep(0.0, 0.09, cut), eaten > 0.001);
    var col = vec3(0.0);
    var alpha = 0.0;
    let sun = max(dot(n, sun_dir()), 0.0);
    if style < 0.5 {
        // ---- crystal
        let thick = clamp(ndv * 1.15, 0.0, 1.0);
        let cracks = smoothstep(0.55, 0.98, ridged(in.world * 2.2 + seed * 37.0));
        let veins = smoothstep(0.45, 0.92, fbm(vec3(in.uv * vec2(3.0, 6.0), seed * 11.0)));
        var body = mix(ca, cb, thick);
        body = mix(body, vec3(0.95, 0.99, 1.0), veins * 0.25 + cracks * 0.18);
        let rime = smoothstep(0.35, 0.0, in.uv.y) * (0.5 + 0.5 * fbm(in.world * 6.0 + seed));
        body = mix(body, vec3(0.95, 0.99, 1.0), clamp(rime, 0.0, 1.0) * 0.5);
        body *= 0.55 + 0.9 * ndv;
        let sp = pow(clamp(a_noise3(in.world * 22.0 + vec3(0.0, t * 0.7, 0.0) + seed * 23.0) * 1.6 - 0.6, 0.0, 1.0), 10.0) * smoothstep(0.0, 0.7, rim + 0.3);
        var g = vec3(0.95, 0.99, 1.0) * rim * 2.0 + cb * (cracks * 0.8 + veins * 0.35) * 0.6 + vec3(1.0) * sp * 2.4;
        g += ca * (1.0 - smoothstep(0.0, 0.25, life)) * 2.5;
        col = body * (sun_col() * (0.25 + 0.5 * sun) + sky_col() * 0.8) + soft(g * glow_k);
        alpha = clamp(0.62 + 0.5 * rim + cracks * 0.12, 0.0, 1.0);
    } else if style < 1.5 {
        // ---- energy: bands running along it, its core and its edges hottest
        let along = in.uv.y * 3.0 - t * 2.4;
        let flow = fbm(vec3(in.uv.x * 4.0, along, seed * 7.0));
        let streak = pow(smoothstep(0.35, 0.95, fbm(vec3(in.uv.x * 9.0 + seed * 3.0, along * 2.2, t * 0.5))), 1.5);
        let hot = clamp(flow * 0.75 + streak * 0.9 + rim * 0.6, 0.0, 1.6);
        col = mix(ca, cb, smoothstep(0.35, 1.2, hot)) * hot * 2.2 * glow_k;
        // (fades off along its ends, so a lance or a pillar has no hard cut)
        let ends = smoothstep(0.0, 0.08, in.uv.y) * smoothstep(1.0, 0.85, in.uv.y);
        col *= ends * (0.45 + 0.55 * ndv + rim);
        alpha = 0.0;
    } else if style < 2.5 {
        // ---- rock, cracked with fire
        let grain = fbm(in.world * 3.1 + seed * 13.0);
        let albedo = ca * (0.65 + 0.55 * grain);
        let lava = smoothstep(0.62, 0.95, ridged(in.world * 1.3 + seed * 5.0));
        let heat = (1.0 - smoothstep(0.0, 0.85, in.uv.y)) * 0.6 + 0.4;
        let throb = 0.75 + 0.25 * sin(t * 3.0 + seed * 9.0 + in.world.y * 2.0);
        col = albedo * (sun_col() * (0.15 + 0.85 * sun) + sky_col() * (0.5 + 0.3 * n.y));
        col += cb * lava * heat * throb * 3.2 * glow_k;
        col += cb * (1.0 - smoothstep(0.0, 0.18, life)) * 1.4;
        alpha = 1.0;
    } else if style < 3.5 {
        // ---- flesh: the kraken's arm
        let mott = fbm(vec3(in.uv * vec2(4.0, 14.0), seed * 3.0));
        var skin = mix(cb, ca, mott);
        let belly = pow(max(cos((in.uv.x - 0.5) * 6.2832), 0.0), 1.6);
        skin = mix(skin, vec3(0.95, 0.75, 0.7), belly * 0.45);
        skin *= mix(0.55, 1.0, smoothstep(0.0, 0.25, in.uv.y));
        let wrap = clamp((dot(n, sun_dir()) + 0.4) / 1.4, 0.0, 1.0);
        col = skin * (sun_col() * (0.2 + 0.8 * wrap) + sky_col() * 0.65);
        // suckers glowing along the underside, a cold rim
        let sk = fract(in.uv.y * 18.0 + seed);
        let suck = (1.0 - smoothstep(0.12, 0.3, abs(sk - 0.5))) * belly * smoothstep(0.1, 0.9, 1.0 - in.uv.y);
        col += vec3(0.5, 0.95, 1.0) * suck * 1.4 * glow_k + vec3(0.6, 0.85, 1.0) * rim * 0.6;
        alpha = 1.0;
    } else if style < 4.5 {
        // ---- shell: rim, lattice, ripples
        let p = in.uv * vec2(24.0, 12.0);
        let hx = abs(fract(p.x + 0.5 * floor(p.y)) - 0.5);
        let hy = abs(fract(p.y) - 0.5);
        let lattice = 1.0 - smoothstep(0.0, 0.06, min(hx, hy));
        let ripple = 0.5 + 0.5 * sin(in.uv.y * 30.0 - t * 4.0 + fbm(in.world * 0.8) * 6.0);
        let k = rim * 1.6 + lattice * 0.35 * (0.4 + rim) + ripple * 0.12 + 0.05;
        col = mix(ca, cb, rim) * k * 1.8 * glow_k;
        alpha = clamp(rim * 0.15, 0.0, 0.2);
    } else if style < 5.5 {
        // ---- curtain: rays hanging from the top
        let x = in.uv.x * 22.0 + seed * 40.0;
        let rays = pow(fbm(vec3(x, t * 0.35, seed)), 2.0) * 1.4 + pow(a_noise3(vec3(x * 3.0, t * 0.6, 3.0)), 3.0) * 0.8;
        let fold = smoothstep(0.0, 0.25, in.uv.y) * (1.0 - smoothstep(0.55, 1.0, in.uv.y));
        let foot = (1.0 - smoothstep(0.0, 0.12, abs(in.uv.y - 0.12))) * 0.8;
        let hue = mix(ca, cb, smoothstep(0.2, 0.95, in.uv.y));
        col = hue * (rays * fold + foot * rays) * 2.4 * glow_k;
        alpha = 0.0;
    } else if style < 6.5 {
        // ---- void: black at its heart, a violet fire round its rim
        let swirl = fbm(vec3(in.uv.x * 6.0 + t * 0.4, in.uv.y * 3.0 - t * 0.9, seed));
        let edge = pow(rim, 0.8) * (0.6 + 0.8 * swirl);
        col = ca * 0.04 + cb * edge * 3.0 * glow_k;
        alpha = clamp(0.92 - edge * 0.6, 0.0, 1.0);
    } else {
        // ---- vine: green, lit, its veins glowing
        let grain = fbm(vec3(in.uv * vec2(3.0, 18.0), seed));
        let albedo = ca * (0.7 + 0.5 * grain);
        col = albedo * (sun_col() * (0.2 + 0.8 * sun) + sky_col() * 0.7);
        let vein = 1.0 - smoothstep(0.0, 0.08, abs(fract(in.uv.x * 3.0 + grain * 0.5) - 0.5));
        col += cb * (vein * 0.9 + rim * 0.5) * (0.7 + 0.3 * sin(t * 2.0 + in.uv.y * 8.0)) * 1.6 * glow_k;
        alpha = 1.0;
    }
    col += cb * seam * 4.0;
    col *= power;
    alpha *= power;
    // (the bodies stand in the air like everything else: farther off, paler)
    if alpha > 0.5 {
        col = air(col, in.world);
    }
    if max(max(col.r, col.g), col.b) < 0.002 && alpha < 0.004 {
        discard;
    }
    return vec4(col * select(1.0, alpha, alpha > 0.0 && alpha < 1.0 && style < 0.5) , alpha);
}
