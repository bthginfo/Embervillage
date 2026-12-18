// Grass. A blade is a thin strip of a few pieces, wide at its foot and coming to a point. There are tens of
// thousands of them, and they are not planted anywhere: each has a place in a square tile, and the tile is laid
// again and again round the eye, so that wherever one stands the grass is thick underfoot and thins with distance
// into the painted ground, which is the colour the grass was. What a blade is (how tall, what green, whether it is
// burnt stubble or white with frost, which way it is leaning) it works out for itself, each frame, from where it
// has ended up: from the maps of the land, the wind, and whoever is walking through it.
//
// Ported from Small Magic by Patch (src/grass.js, MIT licence, version 2.2.1).

import bevy_pbr::render::mesh_view_bindings::view;
import super::air::{now, eye, sun_dir, sun_col, a_noise, a_hash, air, lit, lamps, drift};
import super::dyn::{pd_at, state_at, meadow, straw, char_col};
import super::maps::{height_at, kind_at, zone_at, shade_at};

struct GrassLayer {
    // x: the side of the tile
    tile: vec4<f32>,
    // from, to, raggedness, inner edge
    fade: vec4<f32>,
    // half width, height, how much wider with distance
    size: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(9) var<uniform> layer: GrassLayer;

struct Vertex {
    @location(0) position: vec3<f32>,
    @location(1) seed: vec4<f32>,
}

struct Blade {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) t: f32,
    @location(2) tip: vec3<f32>,
    @location(3) root: vec3<f32>,
    @location(4) gust: f32,
    @location(5) glow: vec3<f32>,
    @location(6) shade: f32,
}

@vertex
fn vertex(v: Vertex) -> Blade {
    var out: Blade;
    let seed = v.seed;
    let cam = eye();
    let tile = layer.tile.x;
    let cell = seed.xy * tile;
    let gw = cell + floor((cam.xz - cell) / tile + 0.5) * tile;
    let dist = distance(gw, cam.xz);
    let kind = kind_at(gw);
    let zw = zone_at(gw);
    let st = state_at(gw, zw);
    let gy = height_at(gw);
    // (it thins out toward the edge of its tile, each blade at its own distance, so there is no line where grass stops)
    var keep = 1.0 - smoothstep(layer.fade.x, layer.fade.y, dist + (seed.z - 0.5) * layer.fade.z);
    keep *= smoothstep(layer.fade.w - 2.0, layer.fade.w + 2.0, dist + (seed.w - 0.5) * 3.0);

    let t_now = now();
    let ang = seed.z * 18.85;
    let face = vec2(cos(ang), sin(ang));
    let own = vec2(-face.y, face.x);
    // the wind comes over the land in gusts
    var gust = a_noise(gw * 0.055 - pd_at(0).xy * t_now * 0.85);
    gust *= gust;
    let flutter = sin(t_now * (2.3 + seed.w * 1.7) + seed.z * 40.0 + gw.x * 0.7);
    var lean = face * (0.16 + 0.26 * seed.w) + pd_at(0).xy * pd_at(0).z * (0.22 + 0.95 * gust) + own * flutter * 0.06 * pd_at(0).z;
    // and it bends away from whoever is in it
    for (var i = 0; i < 4; i++) {
        let p = pd_at(3 + i32(i));
        let dv = gw - p.xy;
        let dl = length(dv);
        lean += (dv / max(dl, 0.05)) * (1.0 - smoothstep(0.0, p.z, dl)) * p.w;
    }
    // a blast goes out through it as a ring: flat where the ring is, and springing back behind it
    if pd_at(2).w > 0.0 {
        let sv = gw - pd_at(2).xy;
        let sl = length(sv);
        let k = select(exp(-pow((sl - pd_at(2).z) / 2.5, 2.0)), smoothstep(pd_at(2).z - 18.0, pd_at(2).z, sl), sl < pd_at(2).z);
        lean += (sv / max(sl, 0.05)) * pd_at(2).w * k;
    }
    // frost holds it stiff
    lean *= 1.0 - 0.7 * st.g;
    var ll = length(lean);
    if ll > 1.5 {
        lean *= 1.5 / ll;
        ll = 1.5;
    }

    let grow = smoothstep(0.35, 0.6, kind.a) * (1.0 - 0.8 * st.r) * (1.0 + 1.1 * st.a);
    let h = layer.size.y * (0.5 + 0.8 * seed.w * seed.w + 0.25 * seed.z) * grow * keep * (0.75 + 0.6 * a_noise(gw * 0.06 + 9.0));
    let wd = layer.size.x * (0.7 + 0.6 * seed.z) * (1.0 + dist * layer.size.z) * step(0.001, h) * (1.0 - 0.45 * st.r);
    let t = v.position.y;
    // (its width is turned mostly square to the eye: a blade is never seen edge-on)
    let to_eye = normalize(cam.xz - gw + 1e-4);
    let sq = vec2(-to_eye.y, to_eye.x);
    let across = normalize(mix(own * sign(dot(own, sq) + 1e-4), sq, 0.6));
    var p = vec3(gw.x, gy - 0.03, gw.y);
    let xz = p.xz + lean * t * t * h + across * v.position.x * wd * pow(max(1.0 - t, 0.0), 0.7);
    p = vec3(xz.x, p.y + h * t * (1.0 - 0.3 * ll * ll * t), xz.y);

    let mw = meadow(gw, zw);
    var tip = mw.tip * (0.8 + 0.4 * seed.w);
    tip = mix(tip, straw(zw) * 1.05, step(0.94, seed.z) * 0.7);
    var root = mw.root;
    // (alight, it is black at once, with fire at its tip)
    let charred = max(st.r, min(1.0, st.b * 1.7));
    tip = mix(tip, char_col(st.r), charred);
    root = mix(root, char_col(st.r) * 0.6, charred);
    // (rimed: white at the tip and blue below, so that light and mist still show against it)
    tip = mix(tip, pd_at(38).rgb * 0.94, st.g * 0.85);
    root = mix(root, vec3(0.3, 0.44, 0.7), st.g * 0.6);

    out.clip = view.clip_from_world * vec4(p, 1.0);
    out.world = p;
    out.t = t;
    out.tip = tip;
    out.root = root;
    out.gust = gust;
    out.glow = vec3(st.b * (0.55 + 0.45 * sin(t_now * 16.0 + seed.z * 40.0)) * step(0.5, fract(seed.z * 7.0 + seed.w * 3.0)), 0.0, st.g);
    out.shade = shade_at(gw) * drift(gw);
    return out;
}

@fragment
fn fragment(in: Blade) -> @location(0) vec4<f32> {
    let sh = in.shade;
    let t = in.t;
    let alb = mix(in.root, in.tip, smoothstep(0.0, 0.85, t));
    let v = normalize(eye() - in.world);
    // against the sun a blade is lit through
    let back = pow(max(dot(-v, sun_dir()), 0.0), 2.0);
    var c = lit(alb, sh * (0.5 + 0.5 * t), 0.3 + 0.7 * t);
    c += alb * sun_col() * vec3(0.85, 1.0, 0.3) * back * sh * t * 0.3;
    c += sun_col() * 0.07 * sh * in.gust * t * t;
    c += alb * lamps(in.world, in.clip.xy) * (0.35 + 0.65 * t);
    // alight: it glows from its tip down
    c += vec3(2.0, 0.45, 0.04) * in.glow.x * t * t * t;
    // rimed, it glitters: here and there a crystal catches the sun, never the same one for long
    if in.glow.z > 0.03 {
        let q = floor(in.world.xz * 46.0 + in.world.y * 23.0);
        let gh = a_hash(q);
        c += vec3(1.3, 1.6, 2.0) * in.glow.z * step(0.95, a_hash(q + floor(now() * 3.0 + gh * 5.0))) * (0.3 + 0.7 * t) * (0.4 + 0.6 * sh);
    }
    return vec4(air(c, in.world), 1.0);
}
