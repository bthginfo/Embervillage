// The land is known to everything through pictures of it, laid over the same square (2432 m, one point every 2 m):
//   t_height  how high it is;
//   t_kind    what it is: r bare earth (the roads), g shore, b how thick flowers grow, a how well grass grows;
//   t_zone    which zone it belongs to: r meadow, g forest, b ashen, a frost (blended at their borders);
//   t_shade   how much sun reaches it (the shadows of trees and houses, laid in once when the world is made).
//
// After Small Magic by Patch (src/air.js, MIT licence, version 2.2.1).

@group(constants::MATERIAL_BIND_GROUP) @binding(1) var t_height: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var s_height: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var t_kind: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var s_kind: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var t_zone: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var s_zone: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(7) var t_shade: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(8) var s_shade: sampler;

// (the same as WORLD_HALF, CELL and GRID in the game: a test there checks it; when the world grew and these did
// not, grass was lifted to the heights of places far off and hung in the air)
const MAP_HALF: f32 = 1216.0;
const MAP_CELL: f32 = 2.0;
const MAP_N: f32 = 1217.0;

fn map_uv(xz: vec2<f32>) -> vec2<f32> {
    return ((xz + MAP_HALF) / MAP_CELL + 0.5) / MAP_N;
}

fn in_map(xz: vec2<f32>) -> f32 {
    let uv = (xz + MAP_HALF) / (2.0 * MAP_HALF);
    return step(abs(uv.x - 0.5), 0.499) * step(abs(uv.y - 0.5), 0.499);
}

fn height_at(xz: vec2<f32>) -> f32 {
    return textureSampleLevel(t_height, s_height, map_uv(xz), 0.0).r;
}

fn kind_at(xz: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(t_kind, s_kind, map_uv(xz), 0.0);
}

fn zone_at(xz: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(t_zone, s_zone, map_uv(xz), 0.0);
}

fn shade_at(xz: vec2<f32>) -> f32 {
    return textureSampleLevel(t_shade, s_shade, (xz + MAP_HALF) / (2.0 * MAP_HALF), 0.0).r;
}
