//! The painted look: custom materials for the land, the grass, brush-dab tree crowns, painted rock and bark, water,
//! sky and far ranges, and the painter's lighting for every modelled thing.
//!
//! The shading model and the shaders (assets/shaders/paint/*.wesl) are ported from Small Magic by Patch
//! (<https://patch.gg/play/blendi/small-magic>, source `git.patch.gg/blendi/small-magic`), version 2.2.1, which was
//! published under the MIT licence (see `CREDITS.md` and `LICENSES/small-magic-MIT.txt`).

pub mod flora;
pub mod ink;
pub mod shade;
pub mod sky;

use crate::settings::{Quality, Settings};
use crate::states::AppState;
use crate::world::layout::ZoneId;
use crate::world::CurrentZone;
use bevy::mesh::{MeshVertexAttribute, MeshVertexBufferLayoutRef};
use bevy::pbr::{ExtendedMaterial, MaterialExtension, MaterialPipeline, MaterialPipelineKey};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError, VertexFormat};
use bevy::shader::ShaderRef;

/// The direction toward the sun (Small Magic's: low in the north-west, so that most views look into it and the
/// grass is lit through).
pub const SUN: Vec3 = Vec3::new(-0.5, 0.56, -0.66);

pub fn sun_dir() -> Vec3 {
    SUN.normalize()
}

pub const ATTR_SEED: MeshVertexAttribute = MeshVertexAttribute::new("PaintSeed", 710_000_001, VertexFormat::Float32x4);
pub const ATTR_DAB: MeshVertexAttribute = MeshVertexAttribute::new("PaintDab", 710_000_002, VertexFormat::Float32x4);
pub const ATTR_DAB_SIZE: MeshVertexAttribute = MeshVertexAttribute::new("PaintDabSize", 710_000_003, VertexFormat::Float32x2);
pub const ATTR_DAT: MeshVertexAttribute = MeshVertexAttribute::new("PaintDat", 710_000_004, VertexFormat::Float32x4);

// ------------------------------------------------------------------------------------------------ shared uniforms

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct PaintDyn {
    pub wind: Vec4,
    pub params: Vec4,
    pub shock: Vec4,
    pub push: [Vec4; 4],
    pub marks: [Vec4; 12],
    pub greens: [Vec4; 16],
    pub earth: Vec4,
    pub sand: Vec4,
    pub ash: Vec4,
    pub frost: Vec4,
    /// where the hero is (the middle of their body): xyz, w 1 while there is one. The leaves between the eye and this
    /// are drawn away (see `leaf.wesl`).
    pub focus: Vec4,
}

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct GrassLayer {
    pub tile: Vec4,
    pub fade: Vec4,
    pub size: Vec4,
}

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct WaterU {
    pub deep: Vec4,
    pub shallow: Vec4,
    pub sky_low: Vec4,
    pub sky_high: Vec4,
}

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct SolidU {
    pub kind: Vec4,
    pub moss: Vec4,
}

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct SkyU {
    pub zenith: Vec4,
    pub horizon: Vec4,
    pub cloud: Vec4,
    pub cloud_mid: Vec4,
    pub cloud_shade: Vec4,
    pub params: Vec4,
}

fn no_cull(descriptor: &mut RenderPipelineDescriptor) {
    descriptor.primitive.cull_mode = None;
}

// ------------------------------------------------------------------------------------------------ materials

/// The ground.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct GroundMat {
    /// the per-frame state, as a strip of texels (see [`PaintDynTex`])
    #[texture(0, visibility(vertex, fragment), sample_type = "float", filterable = false)]
    pub pd: Handle<Image>,
    #[texture(1, visibility(vertex, fragment))]
    #[sampler(2, visibility(vertex, fragment))]
    pub height: Handle<Image>,
    #[texture(3, visibility(vertex, fragment))]
    #[sampler(4, visibility(vertex, fragment))]
    pub kind: Handle<Image>,
    #[texture(5, visibility(vertex, fragment))]
    #[sampler(6, visibility(vertex, fragment))]
    pub zone: Handle<Image>,
    #[texture(7, visibility(vertex, fragment))]
    #[sampler(8, visibility(vertex, fragment))]
    pub shade: Handle<Image>,
}

impl Material for GroundMat {
    fn fragment_shader() -> ShaderRef {
        "shaders/paint/ground.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// A ring of grass blades laid round the eye.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct GrassMat {
    /// the per-frame state, as a strip of texels (see [`PaintDynTex`])
    #[texture(0, visibility(vertex, fragment), sample_type = "float", filterable = false)]
    pub pd: Handle<Image>,
    #[texture(1, visibility(vertex, fragment))]
    #[sampler(2, visibility(vertex, fragment))]
    pub height: Handle<Image>,
    #[texture(3, visibility(vertex, fragment))]
    #[sampler(4, visibility(vertex, fragment))]
    pub kind: Handle<Image>,
    #[texture(5, visibility(vertex, fragment))]
    #[sampler(6, visibility(vertex, fragment))]
    pub zone: Handle<Image>,
    #[texture(7, visibility(vertex, fragment))]
    #[sampler(8, visibility(vertex, fragment))]
    pub shade: Handle<Image>,
    #[uniform(9)]
    pub layer: GrassLayer,
}

impl Material for GrassMat {
    fn vertex_shader() -> ShaderRef {
        "shaders/paint/grass.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "shaders/paint/grass.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let vl = layout.0.get_layout(&[Mesh::ATTRIBUTE_POSITION.at_shader_location(0), ATTR_SEED.at_shader_location(1)])?;
        descriptor.vertex.buffers = vec![vl];
        no_cull(descriptor);
        Ok(())
    }
}

/// Flowers in the same tiling as the grass.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct FlowerMat {
    /// the per-frame state, as a strip of texels (see [`PaintDynTex`])
    #[texture(0, visibility(vertex, fragment), sample_type = "float", filterable = false)]
    pub pd: Handle<Image>,
    #[texture(1, visibility(vertex, fragment))]
    #[sampler(2, visibility(vertex, fragment))]
    pub height: Handle<Image>,
    #[texture(3, visibility(vertex, fragment))]
    #[sampler(4, visibility(vertex, fragment))]
    pub kind: Handle<Image>,
    #[texture(5, visibility(vertex, fragment))]
    #[sampler(6, visibility(vertex, fragment))]
    pub zone: Handle<Image>,
    #[texture(7, visibility(vertex, fragment))]
    #[sampler(8, visibility(vertex, fragment))]
    pub shade: Handle<Image>,
    #[uniform(9)]
    pub layer: GrassLayer,
}

impl Material for FlowerMat {
    fn vertex_shader() -> ShaderRef {
        "shaders/paint/flowers.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "shaders/paint/flowers.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let vl = layout.0.get_layout(&[Mesh::ATTRIBUTE_POSITION.at_shader_location(0), ATTR_SEED.at_shader_location(1)])?;
        descriptor.vertex.buffers = vec![vl];
        no_cull(descriptor);
        Ok(())
    }
}

/// Water.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct WaterMat {
    /// the per-frame state, as a strip of texels (see [`PaintDynTex`])
    #[texture(0, visibility(vertex, fragment), sample_type = "float", filterable = false)]
    pub pd: Handle<Image>,
    #[texture(1, visibility(vertex, fragment))]
    #[sampler(2, visibility(vertex, fragment))]
    pub height: Handle<Image>,
    #[texture(3, visibility(vertex, fragment))]
    #[sampler(4, visibility(vertex, fragment))]
    pub kind: Handle<Image>,
    #[texture(5, visibility(vertex, fragment))]
    #[sampler(6, visibility(vertex, fragment))]
    pub zone: Handle<Image>,
    #[texture(7, visibility(vertex, fragment))]
    #[sampler(8, visibility(vertex, fragment))]
    pub shade: Handle<Image>,
    #[uniform(9)]
    pub water: WaterU,
}

impl Material for WaterMat {
    fn fragment_shader() -> ShaderRef {
        "shaders/paint/water.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// Brush-dab tree crowns, bushes and pines.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct LeafMat {
    /// the per-frame state, as a strip of texels (see [`PaintDynTex`])
    #[texture(0, visibility(vertex, fragment), sample_type = "float", filterable = false)]
    pub pd: Handle<Image>,
}

impl Material for LeafMat {
    fn vertex_shader() -> ShaderRef {
        "shaders/paint/leaf.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "shaders/paint/leaf.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let vl = layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_NORMAL.at_shader_location(1),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(2),
            Mesh::ATTRIBUTE_COLOR.at_shader_location(5),
            ATTR_DAB.at_shader_location(8),
            ATTR_DAB_SIZE.at_shader_location(9),
        ])?;
        descriptor.vertex.buffers = vec![vl];
        no_cull(descriptor);
        Ok(())
    }
}

/// Painted bark, rock, and plain painted things (vertex colours).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct SolidMat {
    #[uniform(0)]
    pub solid: SolidU,
}

impl Material for SolidMat {
    fn fragment_shader() -> ShaderRef {
        "shaders/paint/solid.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        no_cull(descriptor);
        Ok(())
    }
}

/// The sky dome.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct SkyMat {
    #[uniform(0)]
    pub sky: SkyU,
}

impl Material for SkyMat {
    fn fragment_shader() -> ShaderRef {
        "shaders/paint/sky.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        no_cull(descriptor);
        Ok(())
    }
}

/// The far ranges.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct RangeMat {
    #[uniform(0)]
    pub unused: Vec4,
}

impl Material for RangeMat {
    fn vertex_shader() -> ShaderRef {
        "shaders/paint/ranges.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "shaders/paint/ranges.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let vl = layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_COLOR.at_shader_location(5),
            ATTR_DAT.at_shader_location(8),
        ])?;
        descriptor.vertex.buffers = vec![vl];
        no_cull(descriptor);
        Ok(())
    }
}

/// The painter's lighting for modelled things (KayKit characters and buildings, creatures, props).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct PaintExt {
    #[uniform(100)]
    pub flags: Vec4,
    #[texture(101)]
    #[sampler(102)]
    pub shade: Handle<Image>,
    /// a colour for its clothes (rgb), and how much (a: 0 none); skin, hair, steel and bone keep their own
    #[uniform(103)]
    pub tint: Vec4,
    /// a figure's skin tone (rgb, at the lightest point of its skin), and whether to take it (a)
    #[uniform(104)]
    pub skin_tone: Vec4,
    /// a figure's hair colour (rgb, light end), and whether to take it (a): on its head only
    #[uniform(105)]
    pub hair: Vec4,
}

/// The colour each tinted material's clothes are to be dyed (set where a figure is tinted; read when it is painted).
#[derive(Resource, Default)]
pub struct TintOf(pub HashMap<AssetId<StandardMaterial>, LinearRgba>);

/// The skin painted over a creature's own colours, by its material: 1 lava (black rock and glowing veins that
/// throb), 3 sand (banded, dusty); 0 its own.
#[derive(Resource, Default)]
pub struct SkinOf(pub HashMap<AssetId<StandardMaterial>, u8>);

/// A figure's skin tone and hair colour, by its material (see `crate::appearance`).
#[derive(Resource, Default)]
pub struct LookOf(pub HashMap<AssetId<StandardMaterial>, (Vec4, Vec4)>);

impl MaterialExtension for PaintExt {
    fn fragment_shader() -> ShaderRef {
        "shaders/paint/actor.wesl".into()
    }
}

pub type PaintMat = ExtendedMaterial<StandardMaterial, PaintExt>;

// ------------------------------------------------------------------------------------------------ resources

/// The pictures of the land, made once when the world is generated.
#[derive(Resource, Clone)]
pub struct PaintMaps {
    pub height: Handle<Image>,
    pub kind: Handle<Image>,
    pub zone: Handle<Image>,
    pub shade: Handle<Image>,
}

/// Handles of every painted world material, so their per-frame uniforms can be written.
#[derive(Resource, Default)]
pub struct PaintHandles {
    pub ground: Vec<Handle<GroundMat>>,
    pub grass: Vec<Handle<GrassMat>>,
    pub flowers: Vec<Handle<FlowerMat>>,
    pub water: Vec<Handle<WaterMat>>,
    pub leaves: Vec<Handle<LeafMat>>,
    pub sky: Vec<Handle<SkyMat>>,
}

/// A mark that a spell leaves on the land: scorched (and burning while fresh), rimed with frost, or overgrown (the
/// grass grown lush and tall where the wild's magic went).
#[derive(Clone, Copy)]
pub struct GroundMark {
    pub pos: Vec2,
    pub radius: f32,
    /// 0 burnt, 1 frost, 2 overgrown (as `dyn.wesl` reads it)
    pub kind: u8,
    pub life: f32,
    pub max: f32,
}

/// What happens to the land: marks, a blast's ring through the grass, the wind.
#[derive(Resource)]
pub struct LandFx {
    pub marks: Vec<GroundMark>,
    pub shock: Option<(Vec2, f32, f32)>,
    pub wind: Vec3,
}

impl Default for LandFx {
    fn default() -> Self {
        LandFx { marks: Vec::new(), shock: None, wind: Vec3::new(0.86, 0.5, 0.55) }
    }
}

impl LandFx {
    /// A spell has burnt (or frozen) the land here.
    pub fn mark(&mut self, pos: Vec2, radius: f32, frost: bool, seconds: f32) {
        self.mark_kind(pos, radius, u8::from(frost), seconds);
    }
    /// A spell has left its mark of this kind here (see [`GroundMark::kind`]).
    pub fn mark_kind(&mut self, pos: Vec2, radius: f32, kind: u8, seconds: f32) {
        if self.marks.len() >= 12 {
            // replace the one with least life left
            if let Some((i, _)) = self.marks.iter().enumerate().min_by(|a, b| (a.1.max - a.1.life).partial_cmp(&(b.1.max - b.1.life)).unwrap()) {
                self.marks.remove(i);
            }
        }
        self.marks.push(GroundMark { pos, radius, kind, life: 0.0, max: seconds });
    }
    /// A blast goes out through the grass as a ring.
    pub fn shockwave(&mut self, pos: Vec2, strength: f32) {
        self.shock = Some((pos, 0.0, strength));
    }
}

/// Things that bend the grass away from them.
#[derive(Component)]
pub struct GrassPusher {
    pub radius: f32,
    pub strength: f32,
}

fn hex(c: u32) -> Vec4 {
    let l = crate::util::lin_hex(c);
    Vec4::new(l.red, l.green, l.blue, 1.0)
}

/// Each zone's greens: fresh, yellow, straw, lush (meadow ones are Small Magic's own).
pub fn zone_greens() -> [Vec4; 16] {
    [
        // meadow
        hex(0x56b23a), hex(0x8cc63a), hex(0xcfd058), hex(0x2a8c46),
        // forest: deeper, bluer, with moss
        hex(0x3f9440), hex(0x6aa83a), hex(0xa8b050), hex(0x1f6a48),
        // autumn: golden, rust and straw
        hex(0xb8a040), hex(0xd8a840), hex(0xe0b860), hex(0x8a8a38),
        // frost: cold teal greens under the rime
        hex(0x5aa880), hex(0x86b898), hex(0xb8c8b0), hex(0x3a8a78),
    ]
}

pub fn base_dyn(settings: &Settings) -> PaintDyn {
    let (near, far_d, detail) = match settings.quality {
        Quality::Low => (0.0, 1.0, 0.0),
        Quality::Medium => (1.0, 26.0, 1.0),
        Quality::High => (1.0, 44.0, 2.0),
    };
    PaintDyn {
        wind: Vec4::new(0.86, 0.5, 0.55, 0.0),
        params: Vec4::new(near, far_d, detail, 0.0),
        greens: zone_greens(),
        earth: hex(0xd4a468),
        sand: hex(0xd9c896),
        ash: hex(0x3a302a),
        frost: hex(0xdff2ff),
        ..default()
    }
}

/// The per-frame state of every painted world material ([`PaintDyn`]), held as one strip of 39 texels that all of
/// them read. It is written in place each frame; the materials themselves never change, so Bevy never has to look
/// again at the thousands of trees, grass rings and patches of ground that use them (changing a material asset makes
/// it re-specialize every entity that uses it, every frame it changes).
#[derive(Resource)]
pub struct PaintDynTex(pub Handle<Image>);

pub const DYN_TEXELS: u32 = 40;

fn dyn_bytes(pd: &PaintDyn) -> Vec<u8> {
    let mut v: Vec<Vec4> = Vec::with_capacity(DYN_TEXELS as usize);
    v.extend([pd.wind, pd.params, pd.shock]);
    v.extend(pd.push);
    v.extend(pd.marks);
    v.extend(pd.greens);
    v.extend([pd.earth, pd.sand, pd.ash, pd.frost, pd.focus]);
    v.iter().flat_map(|x| x.to_array()).flat_map(f32::to_le_bytes).collect()
}

pub fn setup_dyn_tex(mut commands: Commands, settings: Res<Settings>, mut images: ResMut<Assets<Image>>) {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let img = Image::new(
        Extent3d { width: DYN_TEXELS, height: 1, depth_or_array_layers: 1 },
        TextureDimension::D2,
        dyn_bytes(&base_dyn(&settings)),
        TextureFormat::Rgba32Float,
        bevy::asset::RenderAssetUsages::MAIN_WORLD | bevy::asset::RenderAssetUsages::RENDER_WORLD,
    );
    commands.insert_resource(PaintDynTex(images.add(img)));
}

/// Write the per-frame state for every painted world material.
#[allow(clippy::too_many_arguments)]
fn update_paint_dyn(
    time: Res<Time>,
    real: Res<Time<Real>>,
    settings: Res<Settings>,
    mut fx: ResMut<LandFx>,
    tex: Option<Res<PaintDynTex>>,
    pushers: Query<(&GlobalTransform, &GrassPusher)>,
    cams: Query<&GlobalTransform, With<Camera3d>>,
    heroes: Query<&GlobalTransform, With<crate::player::Player>>,
    mut images: ResMut<Assets<Image>>,
    mut last: Local<Vec<u8>>,
) {
    let dt = time.delta_secs();
    let mut pd = base_dyn(&settings);
    pd.wind = Vec4::new(fx.wind.x, fx.wind.y, fx.wind.z, 0.0);
    // marks age; fresh ones burn
    fx.marks.retain_mut(|m| {
        m.life += dt;
        m.life < m.max
    });
    for (i, m) in fx.marks.iter().enumerate().take(12) {
        let left = 1.0 - m.life / m.max;
        // (fresh: 1, and it stays strong most of its life, fading at the end)
        let s = (left * 1.6).min(1.0) * if m.kind != 0 { 1.0 } else { 0.55 + 0.45 * (1.0 - (m.life / 2.5).min(1.0)) };
        let kind = m.kind as f32;
        // (growth comes up slowly; fire and frost at once)
        let grow = (m.life * if m.kind == 2 { 1.5 } else { 6.0 }).min(1.0);
        pd.marks[i] = Vec4::new(m.pos.x, m.pos.y, m.radius * (0.4 + 0.6 * grow), kind * 4.0 + s.clamp(0.0, 0.999));
    }
    if let Some((p, r, s)) = fx.shock.as_mut() {
        *r += dt * 38.0;
        let strength = *s * (1.0 - *r / 60.0).max(0.0);
        pd.shock = Vec4::new(p.x, p.y, *r, strength);
        if *r > 60.0 {
            fx.shock = None;
        }
    }
    // those nearest the eye bend the grass
    let eye = cams.iter().next().map(|c| c.translation()).unwrap_or(Vec3::ZERO);
    let mut near: Vec<(f32, Vec4)> = pushers
        .iter()
        .map(|(t, p)| {
            let w = t.translation();
            (w.distance_squared(eye), Vec4::new(w.x, w.z, p.radius, p.strength))
        })
        .filter(|(d, _)| *d < 60.0 * 60.0)
        .collect();
    near.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    for (i, (_, v)) in near.iter().take(4).enumerate() {
        pd.push[i] = *v;
    }
    // (the hero the eye looks at: the leaves between them are drawn away)
    if let Some(h) = heroes.iter().min_by(|a, b| a.translation().distance_squared(eye).total_cmp(&b.translation().distance_squared(eye))) {
        let p = h.translation();
        pd.focus = Vec4::new(p.x, p.y + 1.2, p.z, 1.0);
    }
    let _ = real.delta_secs();
    // (written only when it has changed: standing still in an untouched meadow, nothing is sent at all)
    let bytes = dyn_bytes(&pd);
    if *last != bytes {
        if let Some(t) = tex {
            if let Some(mut img) = images.get_mut(&t.0) {
                img.data = Some(bytes.clone());
                *last = bytes;
            }
        }
    }
}

// ------------------------------------------------------------------------------------------------ conversion

/// Keep this mesh on Bevy's own StandardMaterial (no painter's lighting).
#[derive(Component)]
pub struct KeepStandard;

#[derive(Resource, Default)]
struct ConvCache {
    map: HashMap<(AssetId<StandardMaterial>, bool), Handle<PaintMat>>,
    pending: Vec<Entity>,
    /// waiting for their mesh, to be inked
    ink_pending: Vec<(Entity, ink::InkKind)>,
}

/// Every lit StandardMaterial in the world (glTF characters and buildings, creatures, props) is repainted with the
/// painter's lighting, once, as it appears.
#[allow(clippy::too_many_arguments)]
fn convert_materials(
    mut commands: Commands,
    changed: Query<Entity, (Changed<MeshMaterial3d<StandardMaterial>>, Without<KeepStandard>)>,
    q: Query<&MeshMaterial3d<StandardMaterial>>,
    shapes: Query<(&Mesh3d, Option<&bevy::mesh::skinning::SkinnedMesh>), Without<ink::Inked>>,
    std_mats: Res<Assets<StandardMaterial>>,
    mut paint: ResMut<Assets<PaintMat>>,
    mut cache: ResMut<ConvCache>,
    maps: Option<Res<PaintMaps>>,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    ia: Option<ResMut<ink::InkAssets>>,
    tints: Res<TintOf>,
    skins: Res<SkinOf>,
    looks: Res<LookOf>,
    settings: Res<Settings>,
) {
    let Some(maps) = maps else { return };
    let Some(mut ia) = ia else { return };
    // (those still waiting for their mesh to be inked)
    for (e, kind) in std::mem::take(&mut cache.ink_pending) {
        if let Ok((m, skin)) = shapes.get(e) {
            if !ink::ink(&mut commands, e, m, skin, kind, &mut meshes, &mut ia) {
                cache.ink_pending.push((e, kind));
            }
        }
    }
    let mut todo: Vec<Entity> = std::mem::take(&mut cache.pending);
    todo.extend(changed.iter());
    for e in todo {
        let Ok(mm) = q.get(e) else { continue };
        let Some(m) = std_mats.get(&mm.0) else {
            cache.pending.push(e);
            continue;
        };
        if m.unlit || !matches!(m.alpha_mode, AlphaMode::Opaque | AlphaMode::Mask(_) | AlphaMode::Blend) {
            continue;
        }
        // (buildings do not take the trees' shade: their own would fall on their roofs)
        let path = server.get_path(mm.0.id()).map(|p| p.path().to_string_lossy().to_string()).unwrap_or_default();
        let building = path.starts_with("models/town") || path.starts_with("models/dungeon") || path.starts_with("models/grave");
        let key = (mm.0.id(), !building);
        let handle = if let Some(h) = cache.map.get(&key) {
            h.clone()
        } else {
            let mut base = m.clone();
            base.fog_enabled = false;
            let h = paint.add(PaintMat {
                base,
                extension: PaintExt {
                    flags: Vec4::new(if building { 0.0 } else { 1.0 }, if building { 0.35 } else { 1.0 }, 1.0, skins.0.get(&mm.0.id()).copied().unwrap_or(0) as f32),
                    shade: maps.shade.clone(),
                    tint: tints.0.get(&mm.0.id()).map(|t| Vec4::new(t.red, t.green, t.blue, 1.0)).unwrap_or(Vec4::ZERO),
                    skin_tone: looks.0.get(&mm.0.id()).map(|l| l.0).unwrap_or(Vec4::ZERO),
                    hair: looks.0.get(&mm.0.id()).map(|l| l.1).unwrap_or(Vec4::ZERO),
                },
            });
            cache.map.insert(key, h.clone());
            h
        };
        commands.entity(e).remove::<MeshMaterial3d<StandardMaterial>>().insert(MeshMaterial3d(handle));
        // and its ink line, if it is solid (not at the lowest quality: it draws each thing twice)
        if matches!(m.alpha_mode, AlphaMode::Opaque | AlphaMode::Mask(_)) && settings.quality != Quality::Low {
            let kind = if building { ink::InkKind::Building } else { ink::InkKind::Figure };
            if let Ok((mesh, skin)) = shapes.get(e) {
                if !ink::ink(&mut commands, e, mesh, skin, kind, &mut meshes, &mut ia) {
                    cache.ink_pending.push((e, kind));
                }
            }
        }
    }
}

// ------------------------------------------------------------------------------------------------ atmosphere

/// The painter's palette of one zone's light and air.
#[derive(Clone, Copy)]
pub struct Palette {
    pub sun: Vec3,
    pub sky: Vec3,
    pub haze: Vec3,
    pub haze_sun: Vec3,
    pub density: f32,
    pub zenith: Vec3,
    pub horizon: Vec3,
    pub cloud: Vec3,
    pub cloud_mid: Vec3,
    pub cloud_shade: Vec3,
    pub cloudiness: f32,
}

fn l3(c: u32, k: f32) -> Vec3 {
    hex(c).truncate() * k
}

pub fn palette(zone: ZoneId) -> Palette {
    match zone {
        // Small Magic's own meadow
        ZoneId::Meadow => Palette {
            sun: l3(0xfff0d2, 1.22),
            sky: l3(0x7c92ff, 0.72),
            haze: l3(0x8fbdf6, 1.0),
            haze_sun: l3(0xe9e2d2, 1.0),
            density: 0.0036,
            zenith: l3(0x2f79e6, 1.0),
            horizon: l3(0xb9e2ff, 1.0),
            cloud: l3(0xfffaf0, 1.45),
            cloud_mid: l3(0xf6e4ee, 1.0),
            cloud_shade: l3(0x9fb4ea, 1.0),
            cloudiness: 0.6,
        },
        ZoneId::Forest => Palette {
            sun: l3(0xfff4d8, 1.1),
            sky: l3(0x6f94e8, 0.7),
            haze: l3(0x86b4c8, 1.0),
            haze_sun: l3(0xdfe6cc, 1.0),
            density: 0.0058,
            zenith: l3(0x3378d8, 1.0),
            horizon: l3(0xbadfe8, 1.0),
            cloud: l3(0xfffaf0, 1.35),
            cloud_mid: l3(0xe8e4ee, 1.0),
            cloud_shade: l3(0x93a8d8, 1.0),
            cloudiness: 0.56,
        },
        // the autumn grove: a low golden sun, warm haze
        ZoneId::Autumn => Palette {
            sun: l3(0xffe0b0, 1.25),
            sky: l3(0x9a90d8, 0.66),
            haze: l3(0xd8b898, 1.0),
            haze_sun: l3(0xffe0b0, 1.0),
            density: 0.0044,
            zenith: l3(0x4a74d0, 1.0),
            horizon: l3(0xf4d4b0, 1.0),
            cloud: l3(0xfff0dc, 1.4),
            cloud_mid: l3(0xf0d0c8, 1.0),
            cloud_shade: l3(0x9a90c0, 1.0),
            cloudiness: 0.55,
        },
        // the copper mountains: clear thin air, far views
        ZoneId::Mountain => Palette {
            sun: l3(0xfff2dc, 1.26),
            sky: l3(0x8098f0, 0.78),
            haze: l3(0xa8c4f0, 1.0),
            haze_sun: l3(0xf0e8da, 1.0),
            density: 0.0028,
            zenith: l3(0x2a70e0, 1.0),
            horizon: l3(0xc8e0ff, 1.0),
            cloud: l3(0xffffff, 1.4),
            cloud_mid: l3(0xece6f2, 1.0),
            cloud_shade: l3(0x98acdc, 1.0),
            cloudiness: 0.5,
        },
        // the blossom hills: soft pink light
        ZoneId::Blossom => Palette {
            sun: l3(0xfff0e4, 1.22),
            sky: l3(0x9a8cf0, 0.74),
            haze: l3(0xe0bcd8, 1.0),
            haze_sun: l3(0xfde4e4, 1.0),
            density: 0.0038,
            zenith: l3(0x4a78e8, 1.0),
            horizon: l3(0xf4d8ec, 1.0),
            cloud: l3(0xfff6fa, 1.45),
            cloud_mid: l3(0xf8dcea, 1.0),
            cloud_shade: l3(0xb0a0e0, 1.0),
            cloudiness: 0.6,
        },
        ZoneId::Frost => Palette {
            sun: l3(0xfff6ea, 1.28),
            sky: l3(0x86a0ff, 0.82),
            haze: l3(0xb4d2f4, 1.0),
            haze_sun: l3(0xf4f0e6, 1.0),
            density: 0.0042,
            zenith: l3(0x2f80ea, 1.0),
            horizon: l3(0xd6ecff, 1.0),
            cloud: l3(0xffffff, 1.4),
            cloud_mid: l3(0xeaeaf6, 1.0),
            cloud_shade: l3(0xa8bce8, 1.0),
            cloudiness: 0.58,
        },
        // the storm coast: a bright, wind-scoured sky over a grey-green sea, salt in the air
        ZoneId::Coast => Palette {
            sun: l3(0xfff2dc, 1.2),
            sky: l3(0x8aa4e8, 0.78),
            haze: l3(0xa6c2d8, 1.0),
            haze_sun: l3(0xeee8da, 1.0),
            density: 0.0046,
            zenith: l3(0x3a74c8, 1.0),
            horizon: l3(0xc8dcea, 1.0),
            cloud: l3(0xfafaf6, 1.35),
            cloud_mid: l3(0xd8dcea, 1.0),
            cloud_shade: l3(0x7a8cb4, 1.0),
            cloudiness: 0.72,
        },
        // the shadow moor: a low dim sun through green-grey fog, everything far off lost in it
        ZoneId::Moor => Palette {
            sun: l3(0xe8dcb0, 0.95),
            sky: l3(0x7a9a8a, 0.7),
            haze: l3(0x7a8c78, 1.0),
            haze_sun: l3(0xc8c8a0, 1.0),
            density: 0.0085,
            zenith: l3(0x48606a, 1.0),
            horizon: l3(0x9aae98, 1.0),
            cloud: l3(0xd8dcc8, 1.1),
            cloud_mid: l3(0xa8b0a0, 1.0),
            cloud_shade: l3(0x5a6a62, 1.0),
            cloudiness: 0.82,
        },
        ZoneId::Lake => Palette {
            sun: l3(0xffecd6, 1.2),
            sky: l3(0x8a90ff, 0.74),
            haze: l3(0x98b2f2, 1.0),
            haze_sun: l3(0xf0dcd4, 1.0),
            density: 0.0036,
            zenith: l3(0x3a6ee6, 1.0),
            horizon: l3(0xc4d8ff, 1.0),
            cloud: l3(0xfff6f0, 1.45),
            cloud_mid: l3(0xf4dcee, 1.0),
            cloud_shade: l3(0x9faaea, 1.0),
            cloudiness: 0.6,
        },
        ZoneId::Farm | ZoneId::Village => palette(ZoneId::Meadow),
        // indoors: a warm lamp-lit room (no sky is seen)
        ZoneId::Indoor => Palette {
            sun: l3(0xffd8a8, 0.55),
            sky: l3(0xffd0a0, 0.62),
            haze: l3(0x2a2018, 1.0),
            haze_sun: l3(0x2a2018, 1.0),
            density: 0.02,
            zenith: l3(0x05040a, 1.0),
            horizon: l3(0x0a0812, 1.0),
            cloud: l3(0x0a0812, 1.0),
            cloud_mid: l3(0x0a0812, 1.0),
            cloud_shade: l3(0x0a0812, 1.0),
            cloudiness: 0.9,
        },
        ZoneId::Under => Palette {
            // (dim, but bright enough to see the rocks and the creatures)
            sun: l3(0x9a88c0, 0.7),
            sky: l3(0x8a80c0, 1.0),
            haze: l3(0x1c1628, 1.0),
            haze_sun: l3(0x1c1628, 1.0),
            density: 0.022,
            zenith: l3(0x05040a, 1.0),
            horizon: l3(0x0a0812, 1.0),
            cloud: l3(0x0a0812, 1.0),
            cloud_mid: l3(0x0a0812, 1.0),
            cloud_shade: l3(0x0a0812, 1.0),
            cloudiness: 0.9,
        },
    }
}

fn lerp_pal(a: &Palette, b: &Palette, t: f32) -> Palette {
    Palette {
        sun: a.sun.lerp(b.sun, t),
        sky: a.sky.lerp(b.sky, t),
        haze: a.haze.lerp(b.haze, t),
        haze_sun: a.haze_sun.lerp(b.haze_sun, t),
        density: a.density + (b.density - a.density) * t,
        zenith: a.zenith.lerp(b.zenith, t),
        horizon: a.horizon.lerp(b.horizon, t),
        cloud: a.cloud.lerp(b.cloud, t),
        cloud_mid: a.cloud_mid.lerp(b.cloud_mid, t),
        cloud_shade: a.cloud_shade.lerp(b.cloud_shade, t),
        cloudiness: a.cloudiness + (b.cloudiness - a.cloudiness) * t,
    }
}

#[derive(Resource)]
pub struct CurrentPalette(pub Palette);

impl Default for CurrentPalette {
    fn default() -> Self {
        CurrentPalette(palette(ZoneId::Meadow))
    }
}

fn v3c(v: Vec3) -> Color {
    Color::LinearRgba(LinearRgba::rgb(v.x, v.y, v.z))
}

/// The time of day, as the painter's light needs it: the hour (6.0 = six in the morning, 25.5 = half past one at
/// night). Set by the game clock.
#[derive(Resource, Clone, Copy)]
pub struct DayLight {
    pub hour: f32,
}

impl Default for DayLight {
    fn default() -> Self {
        DayLight { hour: 10.0 }
    }
}

/// How much night it is (0 by day, 1 deep in the night), and how much of the gold of dawn and dusk.
pub fn night_dusk(hour: f32) -> (f32, f32) {
    let h = hour.rem_euclid(24.0);
    let night = if h < 12.0 { 1.0 - crate::util::smoothstep(4.8, 7.0, h) } else { crate::util::smoothstep(18.6, 21.0, h) };
    let dusk = (1.0 - ((h - 6.2).abs() / 1.4).min(1.0)).max(1.0 - ((h - 19.2).abs() / 1.6).min(1.0));
    (night, dusk)
}

/// The palette at this hour: the zone's own, golden at dawn and dusk, deep blue at night.
pub fn at_hour(p: Palette, hour: f32) -> Palette {
    let (night, dusk) = night_dusk(hour);
    let gold = l3(0xffb070, 1.0);
    let mut q = p;
    q.sun = p.sun.lerp(p.sun * gold * 1.1, dusk * 0.8).lerp(l3(0x5a6cc0, 0.12), night);
    q.sky = p.sky.lerp(p.sky * l3(0xffc8a8, 1.0), dusk * 0.5).lerp(l3(0x3a4ca8, 0.42), night);
    q.haze = p.haze.lerp(l3(0xf0b090, 1.0), dusk * 0.55).lerp(l3(0x1a2448, 1.0), night);
    q.haze_sun = p.haze_sun.lerp(l3(0xffb070, 1.0), dusk * 0.7).lerp(l3(0x283460, 1.0), night);
    q.zenith = p.zenith.lerp(l3(0x4a5ab0, 1.0), dusk * 0.4).lerp(l3(0x070b24, 1.0), night);
    q.horizon = p.horizon.lerp(l3(0xffb890, 1.0), dusk * 0.75).lerp(l3(0x1c2850, 1.0), night);
    q.cloud = p.cloud.lerp(l3(0xffd0b0, 1.3), dusk * 0.6).lerp(l3(0x303a68, 0.6), night);
    q.cloud_mid = p.cloud_mid.lerp(l3(0xf0a0a0, 1.0), dusk * 0.6).lerp(l3(0x222a50, 1.0), night);
    q.cloud_shade = p.cloud_shade.lerp(l3(0x8070a8, 1.0), dusk * 0.5).lerp(l3(0x121830, 1.0), night);
    q
}

/// Blend toward the zone's palette at this hour and drive Bevy's sun, ambient light and fog from it (every painted
/// shader reads those), and the sky.
#[allow(clippy::too_many_arguments)]
fn update_palette(
    real: Res<Time<Real>>,
    zone: Res<CurrentZone>,
    day: Res<DayLight>,
    settings: Res<Settings>,
    mut cur: ResMut<CurrentPalette>,
    mut fog: Query<&mut DistanceFog>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut lights: Query<&mut DirectionalLight>,
    handles: Res<PaintHandles>,
    mut skies: ResMut<Assets<SkyMat>>,
    mut last: Local<Option<(ZoneId, f32)>>,
) {
    let inside = matches!(zone.0, ZoneId::Under | ZoneId::Indoor);
    let target = if inside { palette(zone.0) } else { at_hour(palette(zone.0), day.hour) };
    let (night, _) = if inside { (0.0, 0.0) } else { night_dusk(day.hour) };
    let snap = last.is_none() || inside || last.is_some_and(|(z, _)| matches!(z, ZoneId::Under | ZoneId::Indoor));
    let t = if snap && last.is_none_or(|(z, _)| z != zone.0) { 1.0 } else { (real.delta_secs() * 1.1).min(1.0) };
    let next = lerp_pal(&cur.0, &target, t);
    let moving = (next.sun - cur.0.sun).length() + (next.haze - cur.0.haze).length() + (next.density - cur.0.density).abs() * 100.0 > 1e-4;
    cur.0 = next;
    let p = cur.0;
    let exposure = bevy::camera::Exposure::default().exposure();
    let far_k = match settings.quality {
        Quality::Low => 1.35,
        Quality::Medium => 1.12,
        Quality::High => 1.0,
    };
    for mut f in &mut fog {
        f.color = v3c(p.haze);
        f.directional_light_color = v3c(p.haze_sun);
        f.directional_light_exponent = 3.0;
        f.falloff = FogFalloff::Exponential { density: p.density * far_k };
    }
    let amb = p.sky / exposure;
    let amb_b = amb.max_element().max(1e-3);
    ambient.color = v3c(amb / amb_b);
    ambient.brightness = amb_b;
    for mut l in &mut lights {
        let s = p.sun / exposure;
        let b = s.max_element().max(1e-3);
        l.color = v3c(s / b);
        l.illuminance = b;
    }
    let changed_zone = last.is_none_or(|(z, _)| z != zone.0);
    if moving || changed_zone || handles.is_changed() {
        let oct = match settings.quality {
            Quality::Low => 3.0,
            Quality::Medium => 4.0,
            Quality::High => 5.0,
        };
        let stars = night;
        for h in &handles.sky {
            if let Some(mut s) = skies.get_mut(h) {
                s.sky = SkyU {
                    zenith: p.zenith.extend(stars),
                    horizon: p.horizon.extend(1.0),
                    cloud: p.cloud.extend(1.0),
                    cloud_mid: p.cloud_mid.extend(1.0),
                    cloud_shade: p.cloud_shade.extend(1.0),
                    params: Vec4::new(p.cloudiness, oct, if inside { 0.0 } else { 1.0 }, 0.82),
                };
            }
        }
    }
    *last = Some((zone.0, p.density));
}

pub struct PaintPlugin;

impl Plugin for PaintPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MaterialPlugin::<GroundMat>::default(),
            MaterialPlugin::<GrassMat>::default(),
            MaterialPlugin::<FlowerMat>::default(),
            MaterialPlugin::<WaterMat>::default(),
            MaterialPlugin::<LeafMat>::default(),
            MaterialPlugin::<SolidMat>::default(),
            MaterialPlugin::<SkyMat>::default(),
            MaterialPlugin::<RangeMat>::default(),
            MaterialPlugin::<PaintMat>::default(),
            ink::InkPlugin,
        ))
        .init_resource::<PaintHandles>()
        .init_resource::<LandFx>()
        .init_resource::<CurrentPalette>()
            .init_resource::<DayLight>()
        .init_resource::<ConvCache>()
        .init_resource::<TintOf>()
        .init_resource::<SkinOf>()
        .init_resource::<LookOf>()
        .add_systems(OnExit(AppState::Playing), |mut fx: ResMut<LandFx>| *fx = LandFx::default())
        .add_systems(Startup, setup_dyn_tex)
        .add_systems(Update, (update_paint_dyn, update_palette).run_if(not(in_state(AppState::Boot))))
        .add_systems(PostUpdate, convert_materials);
    }
}
