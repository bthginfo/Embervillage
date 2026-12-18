//! The title's view: a corner of the painted land, behind the menus, the eye drifting slowly over it.

use super::build::Flora;
use super::layout::ZoneId;
use super::terrain::Terrain;
use super::{spawn_land, CurrentZone, PaintStores};
use crate::paint::PaintMaps;
use crate::settings::Settings;
use crate::states::AppState;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;

#[derive(Component, Clone)]
pub struct VistaPart;

#[derive(Component)]
pub struct VistaCam {
    t: f32,
    eye: Vec3,
    look: Vec3,
}

/// Where the eye stands and what it looks at (x, z of each); `EMBERVILLAGE_VISTA=ex,ez,lx,lz` to try others.
fn view() -> (Vec2, Vec2) {
    if let Ok(v) = std::env::var("EMBERVILLAGE_VISTA") {
        let n: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        if n.len() == 4 {
            return (Vec2::new(n[0], n[1]), Vec2::new(n[2], n[3]));
        }
    }
    (Vec2::new(-120.0, 190.0), Vec2::new(-230.0, 70.0))
}

#[allow(clippy::too_many_arguments)]
fn spawn_vista(
    mut commands: Commands,
    existing: Query<(), With<VistaCam>>,
    terrain: Option<Res<Terrain>>,
    maps: Option<Res<PaintMaps>>,
    flora: Option<Res<Flora>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut ps: PaintStores,
    settings: Res<Settings>,
    mut std_mats: ResMut<Assets<StandardMaterial>>,
) {
    if !existing.is_empty() {
        return;
    }
    let (Some(terrain), Some(maps), Some(flora)) = (terrain, maps, flora) else { return };
    let (e, l) = view();
    let centre = e + (l - e).normalize_or_zero() * 150.0;
    spawn_land(&mut commands, &mut meshes, &mut ps, &maps, &terrain, &flora, &settings, Some((centre, 330.0)), VistaPart);
    let eye = Vec3::new(e.x, terrain.height(e.x, e.y).max(0.0) + 4.2, e.y);
    let look = Vec3::new(l.x, terrain.height(l.x, l.y).max(0.0) + 14.0, l.y);
    // (EMBERVILLAGE_DEBUG_CUBES=1: three cubes before the eye, to see which kinds of material are drawn)
    if std::env::var("EMBERVILLAGE_DEBUG_CUBES").is_ok() {
        let fwd = (look - eye).normalize();
        let right = fwd.cross(Vec3::Y).normalize();
        let at = eye + fwd * 9.0;
        let cube = meshes.add(Cuboid::new(1.6, 1.6, 1.6));
        commands.spawn((Mesh3d(cube.clone()), MeshMaterial3d(std_mats.add(StandardMaterial { base_color: Color::srgb(1.0, 0.1, 0.1), ..default() })), Transform::from_translation(at - right * 2.5), crate::paint::KeepStandard, VistaPart));
        let mut mb = super::meshgen::MeshBuf::default();
        mb.add_solid(&super::meshgen::cuboid(1.6, 1.6, 1.6), Transform::IDENTITY, LinearRgba::rgb(0.1, 0.9, 0.1));
        commands.spawn((Mesh3d(meshes.add(mb.build())), MeshMaterial3d(ps.solids.add(crate::paint::SolidMat { solid: crate::paint::SolidU { kind: Vec4::new(2.0, 1.0, 0.0, 0.0), moss: Vec4::ZERO } })), Transform::from_translation(at), VistaPart));
        commands.spawn((Mesh3d(cube), MeshMaterial3d(std_mats.add(StandardMaterial { base_color: Color::srgba(0.1, 0.2, 1.0, 0.7), alpha_mode: AlphaMode::Blend, ..default() })), Transform::from_translation(at + right * 2.5), crate::paint::KeepStandard, VistaPart));
    }
    commands.spawn((
        Camera3d::default(),
        Camera { order: 0, ..default() },
        Projection::Perspective(PerspectiveProjection { fov: 56f32.to_radians(), far: 6000.0, ..default() }),
        Tonemapping::None,
        DistanceFog { falloff: FogFalloff::Exponential { density: 0.0036 }, ..default() },
        Transform::from_translation(eye).looking_at(look, Vec3::Y),
        VistaCam { t: 0.0, eye, look },
        IsDefaultUiCamera,
        VistaPart,
    ));
    commands.insert_resource(CurrentZone(ZoneId::Meadow));
}

/// The eye drifts: a slow sway along and a little toward what it looks at.
fn drift(time: Res<Time<Real>>, mut q: Query<(&mut Transform, &mut VistaCam)>) {
    for (mut tf, mut v) in &mut q {
        v.t += time.delta_secs();
        let t = v.t;
        let ahead = (v.look - v.eye).with_y(0.0).normalize_or_zero();
        let side = Vec3::new(-ahead.z, 0.0, ahead.x);
        let eye = v.eye + side * (t * 0.045).sin() * 9.0 + ahead * (t * 0.031).sin() * 4.0 + Vec3::Y * (t * 0.07).sin() * 0.6;
        *tf = Transform::from_translation(eye).looking_at(v.look + side * (t * 0.045).sin() * 4.0, Vec3::Y);
    }
}

pub fn despawn_vista(mut commands: Commands, q: Query<Entity, With<VistaPart>>) {
    for e in &q {
        commands.entity(e).despawn();
    }
}

pub struct VistaPlugin;

impl Plugin for VistaPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Title), spawn_vista)
            .add_systems(OnEnter(AppState::CharCreate), spawn_vista)
            .add_systems(Update, drift.run_if(in_state(AppState::Title).or_else(in_state(AppState::CharCreate))));
    }
}

