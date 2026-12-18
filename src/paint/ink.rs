//! The ink line round every modelled thing (heroes, creatures, people, houses): the back of its own shape drawn a
//! little larger in dark ink (see `assets/shaders/paint/ink.wesl`), so that what is modelled reads as drawn, like the
//! painted land round it.
//!
//! The line is pushed out along normals that are smoothed across hard edges (each modelled mesh gets an inked twin
//! whose normals are averaged where its corners meet), or a boxy house would be drawn with gaps at its corners.

use bevy::camera::visibility::{NoFrustumCulling, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::mesh::{MeshVertexBufferLayoutRef, VertexAttributeValues};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Face, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError};
use bevy::shader::ShaderRef;

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct InkU {
    pub col: Vec4,
    pub width: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct InkMat {
    #[uniform(0)]
    pub u: InkU,
}

impl Material for InkMat {
    fn vertex_shader() -> ShaderRef {
        "shaders/paint/ink.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "shaders/paint/ink.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(_p: &MaterialPipeline, d: &mut RenderPipelineDescriptor, _layout: &MeshVertexBufferLayoutRef, _k: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        // (only the back of the shape is drawn: the front of the thing itself covers the rest)
        d.primitive.cull_mode = Some(Face::Front);
        Ok(())
    }
}

/// What kind of thing is inked (how heavy its line is).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum InkKind {
    /// heroes, people, creatures
    Figure,
    /// houses, walls, props
    Building,
}

#[derive(Resource)]
pub struct InkAssets {
    figure: Handle<InkMat>,
    building: Handle<InkMat>,
    /// each modelled mesh's inked twin (smoothed normals)
    twins: HashMap<AssetId<Mesh>, Handle<Mesh>>,
}

/// This entity has been given its ink line.
#[derive(Component)]
pub struct Inked;

/// The ink line of the entity it is a child of.
#[derive(Component)]
pub struct InkLine;

fn setup_ink(mut commands: Commands, mut mats: ResMut<Assets<InkMat>>) {
    let ink = Vec4::new(0.045, 0.03, 0.04, 1.0);
    commands.insert_resource(InkAssets {
        figure: mats.add(InkMat { u: InkU { col: ink, width: Vec4::new(0.0026, 0.03, 0.0, 0.0) } }),
        building: mats.add(InkMat { u: InkU { col: ink, width: Vec4::new(0.0022, 0.05, 0.0, 0.0) } }),
        twins: HashMap::default(),
    });
}

/// A copy of a mesh with its normals averaged wherever its corners meet (positions within half a millimetre).
fn smoothed(mesh: &Mesh) -> Option<Mesh> {
    // (a mesh already handed to the GPU alone, without a copy kept here, cannot be read: it goes without its line)
    let Some(VertexAttributeValues::Float32x3(pos)) = mesh.try_attribute_option(Mesh::ATTRIBUTE_POSITION).ok().flatten() else { return None };
    let Some(VertexAttributeValues::Float32x3(nor)) = mesh.try_attribute_option(Mesh::ATTRIBUTE_NORMAL).ok().flatten() else { return None };
    let key = |p: &[f32; 3]| ((p[0] * 2000.0).round() as i32, (p[1] * 2000.0).round() as i32, (p[2] * 2000.0).round() as i32);
    let mut sum: HashMap<(i32, i32, i32), Vec3> = HashMap::default();
    for (p, n) in pos.iter().zip(nor.iter()) {
        *sum.entry(key(p)).or_insert(Vec3::ZERO) += Vec3::from_array(*n);
    }
    let out: Vec<[f32; 3]> = pos.iter().zip(nor.iter()).map(|(p, n)| sum.get(&key(p)).copied().unwrap_or(Vec3::from_array(*n)).normalize_or(Vec3::from_array(*n)).to_array()).collect();
    let mut m = mesh.clone();
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, out);
    Some(m)
}

/// Give a modelled entity its ink line (a child drawing its twin mesh), once. Returns false if its mesh is not
/// there yet (try again later).
pub fn ink(commands: &mut Commands, e: Entity, mesh: &Mesh3d, skin: Option<&bevy::mesh::skinning::SkinnedMesh>, kind: InkKind, meshes: &mut Assets<Mesh>, ia: &mut InkAssets) -> bool {
    let twin = if let Some(t) = ia.twins.get(&mesh.0.id()) {
        t.clone()
    } else {
        let Some(src) = meshes.get(&mesh.0) else { return false };
        let Some(m) = smoothed(src) else { return true };
        let h = meshes.add(m);
        ia.twins.insert(mesh.0.id(), h.clone());
        h
    };
    let mat = match kind {
        InkKind::Figure => ia.figure.clone(),
        InkKind::Building => ia.building.clone(),
    };
    let far = match kind {
        InkKind::Figure => 55.0,
        InkKind::Building => 80.0,
    };
    let mut line = commands.spawn((Mesh3d(twin), MeshMaterial3d(mat), Transform::IDENTITY, Visibility::Inherited, NotShadowCaster, InkLine, VisibilityRange::abrupt(0.0, far)));
    if let Some(s) = skin {
        line.insert((s.clone(), NoFrustumCulling));
    }
    let id = line.id();
    commands.entity(e).insert(Inked).add_child(id);
    true
}

pub struct InkPlugin;

impl Plugin for InkPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<InkMat>::default()).add_systems(Startup, setup_ink);
    }
}
