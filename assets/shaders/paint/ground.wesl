// The ground. Near, it is the dark between the blades; further, where the blades give out, it is the grass itself
// seen from above, the colour the grass was: so there is no line where grass stops. Roads are bare earth, shores
// are sand, the Ashen wastes are char and ash with embers glowing between the stubble, the Frost reach lies under
// rime, and where the land is steep it breaks into painted planes of rock.
//
// Ported from Small Magic by Patch (src/meadow/world.js, MIT licence, version 2.2.1).

import bevy_pbr::render::forward_io::VertexOutput;
import super::air::{now, eye, sun_dir, sun_col, sky_col, a_noise, a_noise3, cells2, air, lit, lamps, drift};
import super::dyn::{pd_at, state_at, meadow, char_col};
import super::maps::{kind_at, zone_at, shade_at, in_map};

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let w = in.world_position.xyz;
    let xz = w.xz;
    let inside = in_map(xz);
    let kind = mix(vec4(0.0, 0.0, 0.0, 1.0), kind_at(xz), inside);
    let zw = zone_at(xz);
    let st = state_at(xz, zw) * inside;
    let m = meadow(xz, zw);
    let d = distance(w, eye());
    var n = normalize(in.world_normal);

    // near, the dark between the blades; further, the grass itself seen from above
    let far_t = mix(1.0, smoothstep(5.0, pd_at(1).y, d), pd_at(1).x);
    var col = mix(m.root * 1.2, m.tip * 0.8, far_t);
    // (where no grass grows, the turf is short and the colour of its tips)
    col = mix(m.tip * 0.72, col, smoothstep(0.2, 0.6, kind.a));
    // burnt ground is not one black: char, and paler drifts of ash on it
    let ashy = mix(char_col(st.r) * 0.8, vec3(0.2, 0.18, 0.165), smoothstep(0.45, 0.8, a_noise(xz * 0.9 + 11.0) * 0.7 + a_noise(xz * 3.1) * 0.3) * 0.55 * st.r);
    col = mix(col, ashy * (0.88 + 0.24 * a_noise(xz * 0.21 + 5.0)), max(st.r, min(1.0, st.b * 1.7)) * 0.92);
    // the roads, trodden bare
    let road = mix(mix(pd_at(35).rgb, vec3(0.5, 0.34, 0.2), zw.z * 0.35), vec3(0.42, 0.40, 0.42), zw.w * 0.5);
    let road_c = road * (0.82 + 0.36 * smoothstep(0.3, 0.7, a_noise(xz * 1.3)));
    let seam = 0.0;
    col = mix(col, road_c, kind.r);
    // the shore
    col = mix(col, mix(pd_at(36).rgb, pd_at(35).rgb * 0.55, smoothstep(0.3, 0.8, a_noise(xz * 0.8))), kind.g);

    // steep ground is rock, painted in broad planes with dark lines between, lighter on the edge toward the sun
    let rock = smoothstep(0.86, 0.72, n.y + (a_noise(xz * 0.35) - 0.5) * 0.12);
    if rock > 0.0 {
        let facing_z = abs(n.z) > abs(n.x);
        let side = select(vec2(w.z, w.y), vec2(w.x, w.y), facing_z);
        let sun2 = normalize(select(vec2(sun_dir().z, sun_dir().y), vec2(sun_dir().x, sun_dir().y), facing_z) + 1e-4);
        // (broad planes, taller than they are wide, warped so no two are alike; and finer cracks within them)
        let warp = vec2(a_noise(side * 0.13), a_noise(side * 0.13 + 9.0)) - 0.5;
        let big = cells2(vec2(side.x * 0.24, side.y * 0.11) + warp * 0.9);
        let fine = cells2(vec2(side.x * 0.62, side.y * 0.95) + warp * 2.2 + 31.0);
        let tint = mix(vec3(0.44, 0.41, 0.38), vec3(0.38, 0.40, 0.47), zw.w) * mix(1.0, 0.92, zw.y);
        var r = tint * (0.76 + 0.38 * big.id.x) * (0.94 + 0.12 * fine.id.y);
        let bevel = (1.0 - smoothstep(0.03, 0.3, big.edge)) * dot(normalize(-big.centre.xy + 1e-4), sun2);
        r *= 1.0 + 0.3 * bevel;
        r = mix(r, tint * vec3(0.42, 0.39, 0.48), (1.0 - smoothstep(0.01, 0.035, big.edge)) * 0.6);
        r = mix(r, tint * vec3(0.55, 0.52, 0.6), (1.0 - smoothstep(0.008, 0.03, fine.edge)) * 0.22);
        // (and it lies in beds, one over another)
        let bed = abs(fract(w.y * 0.32 + warp.x * 0.9 + a_noise(side * 0.05) * 0.6) - 0.5);
        r *= 0.92 + 0.12 * smoothstep(0.1, 0.3, bed);
        let c = big;
        // moss on the ledges where it faces the sky
        r = mix(r, m.tip * 0.62, smoothstep(0.62, 0.8, n.y + (a_noise3(w * 0.8) - 0.5) * 0.5) * 0.8);
        col = mix(col, r, rock);
        n = normalize(n + vec3(c.centre.x, 0.0, c.centre.y) * 0.25 * rock);
    }
    // frost lies on whatever is there: grass, a road, a shore, the tops of rocks
    col = mix(col, pd_at(38).rgb * (0.78 + 0.14 * a_noise(xz * 2.2 + 3.0)), st.g * 0.85 * (1.0 - rock * smoothstep(0.7, 0.45, n.y)));

    let shade = shade_at(xz) * drift(xz);
    let sun = smoothstep(-0.1, 0.55, dot(n, sun_dir())) * shade;
    var c = lit(col, sun * mix(1.0, 0.62, kind.a * (1.0 - rock) * pd_at(1).x), 1.0) + col * lamps(w, in.position.xy);
    // where it is alight the ground glows between the blades
    let turf = (1.0 - kind.r) * (1.0 - kind.g) * (1.0 - rock);
    c += vec3(2.2, 0.55, 0.06) * st.b * smoothstep(0.35, 0.75, a_noise(xz * 5.0 + now() * vec2(0.7, 1.3))) * turf;
    c += vec3(1.6, 0.3, 0.03) * turf * st.r * (1.0 - st.b) * smoothstep(0.9, 0.97, a_noise(xz * 7.0 + 17.0)) * smoothstep(0.45, 0.7, a_noise(xz * 0.4 + 3.0)) * (0.5 + 0.5 * sin(now() * 2.0 + xz.x * 3.0));
    c += vec3(0.6, 0.5, 1.4) * seam * kind.r * (0.7 + 0.3 * sin(now() * 1.7 + xz.x * 0.3 + xz.y * 0.2));
    return vec4(air(c, w), 1.0);
}
