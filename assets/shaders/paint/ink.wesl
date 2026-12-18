// The ink line round a figure, a creature or a house: the back of its own shape drawn a little larger, in a dark
// warm ink, so that what is modelled reads as drawn, as the land is painted. The line keeps about the same width on
// the screen however far off (it is pushed out by so much of the distance), but never more than `width.y` across,
// and it goes into the air with distance as everything does.

import bevy_pbr::render::{
    mesh_functions,
    skinning,
    forward_io::{Vertex, decompress_vertex},
    view_transformations::position_world_to_clip,
    mesh_view_bindings::view,
};
import super::air::air;

struct InkU {
    // the ink's colour
    col: vec4<f32>,
    // x: how wide, as a part of the distance to the eye; y: never wider than this (m)
    width: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> ink: InkU;

struct InkOut {
    @builtin(position) position: vec4<f32>,
    @location(0) world: vec3<f32>,
}

@vertex
fn vertex(vertex_in: Vertex) -> InkOut {
    var out: InkOut;
    let vertex = decompress_vertex(vertex_in, vertex_in.instance_index);
@if(SKINNED)
    let world_from_local = skinning::skin_model(vertex.joint_indices, vertex.joint_weights, vertex_in.instance_index);
@else
    let world_from_local = mesh_functions::get_world_from_local(vertex_in.instance_index);
@if(SKINNED)
    let n = skinning::skin_normals(world_from_local, vertex.normal);
@else
    let n = mesh_functions::mesh_normal_local_to_world(vertex.normal, vertex_in.instance_index);
    var w = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(vertex.position, 1.0)).xyz;
    let d = distance(w, view.world_position);
    w += normalize(n + vec3(0.0, 1e-5, 0.0)) * min(ink.width.x * d, ink.width.y);
    out.position = position_world_to_clip(w);
    out.world = w;
    return out;
}

@fragment
fn fragment(in: InkOut) -> @location(0) vec4<f32> {
    return vec4(air(ink.col.rgb, in.world), 1.0);
}
