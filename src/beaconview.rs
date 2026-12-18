//! The Glutlicht: the old lighthouse on the south coast, as far as the tale has brought it. Worn and dark at first,
//! mended by the village, and in the end burning, with its beam going round over the sea at night.

use crate::game::Game;
use crate::states::AppState;
use crate::world::layout::LIGHTHOUSE;
use crate::world::meshgen::{cone, cuboid, cyl, ico, MeshBuf};
use crate::world::terrain::Terrain;
use bevy::prelude::*;
use std::f32::consts::TAU;

#[derive(Component)]
struct BeaconPart;

/// The beam: turns about the lantern.
#[derive(Component)]
struct Beam;

/// The stage the lighthouse is shown at (None: not built yet).
#[derive(Resource, Default)]
struct Shown(Option<u8>, bool);

/// How high the lantern's light sits above the ground.
const LAMP_Y: f32 = 15.9;

/// The tower: five rings growing slimmer, a gallery, the lantern and its roof.
fn tower(stage: u8) -> Mesh {
    let mut mb = MeshBuf::default();
    let worn = stage == 0;
    let white = LinearRgba::from(if worn { Color::srgb(0.62, 0.6, 0.55) } else { Color::srgb(0.96, 0.93, 0.86) });
    let red = LinearRgba::from(if worn { Color::srgb(0.5, 0.38, 0.33) } else { Color::srgb(0.82, 0.25, 0.2) });
    let stone = LinearRgba::from(Color::srgb(0.5, 0.48, 0.46));
    let wood = LinearRgba::from(Color::srgb(0.36, 0.22, 0.12));
    let iron = LinearRgba::from(Color::srgb(0.2, 0.2, 0.22));
    // (a stone foot)
    mb.add_solid(&cyl(3.3, 1.0, 14), Transform::from_xyz(0.0, 0.5, 0.0), stone);
    for k in 0..5 {
        let r = 2.7 - k as f32 * 0.22;
        mb.add_solid(&cyl(r, 2.6, 14), Transform::from_xyz(0.0, 1.0 + 1.3 + k as f32 * 2.6, 0.0), if k % 2 == 0 { white } else { red });
    }
    // (the door, to the north where the path comes from, and two little windows)
    mb.add_solid(&cuboid(1.2, 2.1, 0.3), Transform::from_xyz(0.0, 2.05, -2.62), wood);
    for (y, r) in [(6.6, 2.32), (11.6, 1.9)] {
        mb.add_solid(&cuboid(0.6, 0.9, 0.3), Transform::from_xyz(0.0, y, -r), if stage >= 1 { LinearRgba::from(Color::srgb(1.0, 0.8, 0.45)) * 1.6 } else { iron });
    }
    // (the gallery and its rail)
    mb.add_solid(&cyl(2.7, 0.3, 14), Transform::from_xyz(0.0, 14.15, 0.0), stone);
    for k in 0..10 {
        let d = Vec2::from_angle(k as f32 / 10.0 * TAU) * 2.5;
        mb.add_solid(&cuboid(0.1, 0.8, 0.1), Transform::from_xyz(d.x, 14.7, d.y), iron);
    }
    // (the lantern: glass that is dull, then waiting, then alight)
    let glass = match stage {
        0 => LinearRgba::from(Color::srgb(0.25, 0.27, 0.3)),
        1 | 2 => LinearRgba::from(Color::srgb(0.55, 0.62, 0.68)),
        _ => LinearRgba::from(Color::srgb(1.0, 0.72, 0.3)) * 3.0,
    };
    mb.add_solid(&cyl(1.25, 1.9, 10), Transform::from_xyz(0.0, 15.25, 0.0), glass);
    for k in 0..5 {
        let d = Vec2::from_angle(k as f32 / 5.0 * TAU) * 1.3;
        mb.add_solid(&cuboid(0.12, 1.9, 0.12), Transform::from_xyz(d.x, 15.25, d.y), iron);
    }
    mb.add_solid(&cone(1.75, 1.5, 10), Transform::from_xyz(0.0, 16.95, 0.0), red);
    mb.add_solid(&ico(0.22, 1), Transform::from_xyz(0.0, 17.85, 0.0), iron);
    if worn {
        // (planks nailed over the door, and a prop against the wall)
        mb.add_solid(&cuboid(1.9, 0.22, 0.1), Transform::from_xyz(0.0, 2.2, -2.82).with_rotation(Quat::from_rotation_z(0.35)), wood * 1.3);
        mb.add_solid(&cuboid(1.9, 0.22, 0.1), Transform::from_xyz(0.0, 1.6, -2.82).with_rotation(Quat::from_rotation_z(-0.3)), wood * 1.3);
        mb.add_solid(&cuboid(0.25, 6.0, 0.25), Transform::from_xyz(3.4, 2.6, 0.6).with_rotation(Quat::from_rotation_z(0.42)), wood);
    }
    mb.build()
}

#[allow(clippy::too_many_arguments)]
fn show(
    mut commands: Commands,
    game: Res<Game>,
    mut shown: ResMut<Shown>,
    terrain: Res<Terrain>,
    farm: Option<Res<crate::farmview::FarmMats>>,
    old: Query<Entity, With<BeaconPart>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    (mut colliders, mut crowns): (ResMut<crate::world::props::Colliders>, ResMut<crate::world::props::Crowns>),
) {
    let stage = game.beacon_stage();
    let Some(farm) = farm else { return };
    if shown.0 == Some(stage) {
        return;
    }
    if !shown.1 {
        shown.1 = true;
        colliders.add(LIGHTHOUSE, 3.2);
        let h = terrain.height(LIGHTHOUSE.x, LIGHTHOUSE.y);
        crowns.add_house(LIGHTHOUSE, 3.4, h - 2.0, h + 18.0);
    }
    shown.0 = Some(stage);
    for e in &old {
        commands.entity(e).despawn();
    }
    let h = terrain.height(LIGHTHOUSE.x, LIGHTHOUSE.y) - 0.2;
    let at = Vec3::new(LIGHTHOUSE.x, h, LIGHTHOUSE.y);
    commands.spawn((Mesh3d(meshes.add(tower(stage))), MeshMaterial3d(farm.plain.clone()), Transform::from_translation(at), BeaconPart, DespawnOnExit(AppState::Playing)));
    if stage >= 3 {
        commands.spawn((
            PointLight { color: Color::srgb(1.0, 0.7, 0.35), intensity: 6_000_000.0, range: 70.0, ..default() },
            Transform::from_translation(at + Vec3::Y * LAMP_Y),
            BeaconPart,
            DespawnOnExit(AppState::Playing),
        ));
        // (two beams, opposite each other: long thin cones lying on their side)
        let beam = meshes.add(cone(3.2, 60.0, 10));
        let mat = mats.add(StandardMaterial { base_color: Color::srgba(1.0, 0.82, 0.45, 0.0), unlit: true, alpha_mode: AlphaMode::Blend, cull_mode: None, ..default() });
        commands.spawn((Transform::from_translation(at + Vec3::Y * LAMP_Y), Visibility::default(), Beam, BeaconPart, DespawnOnExit(AppState::Playing))).with_children(|p| {
            for s in [1.0f32, -1.0] {
                // (the cone's tip at the lantern, widening outward)
                p.spawn((Mesh3d(beam.clone()), MeshMaterial3d(mat.clone()), Transform::from_xyz(s * 30.0, 0.0, 0.0).with_rotation(Quat::from_rotation_z(s * std::f32::consts::FRAC_PI_2))));
            }
        });
    }
}

/// The beam goes round, and shows only in the dark.
fn turn(time: Res<Time>, day: Res<crate::paint::DayLight>, mut q: Query<(&mut Transform, &Children), With<Beam>>, handles: Query<&MeshMaterial3d<StandardMaterial>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let h = day.hour % 24.0;
    let dark = if h >= 18.0 { ((h - 18.0) / 2.0).min(1.0) } else if h < 5.0 { 1.0 } else if h < 6.5 { 1.0 - (h - 5.0) / 1.5 } else { 0.0 };
    for (mut tf, kids) in &mut q {
        tf.rotate_y(time.delta_secs() * 0.5);
        for k in kids.iter() {
            if let Ok(m) = handles.get(k)
                && let Some(mut m) = mats.get_mut(&m.0) {
                    let a = 0.16 * dark;
                    if (m.base_color.alpha() - a).abs() > 0.004 {
                        m.base_color.set_alpha(a);
                    }
                }
        }
    }
}

/// Standing at the lighthouse's door.
fn reach(player: Query<&Transform, With<crate::player::Player>>, mut reach: ResMut<crate::player::Reach>) {
    let near = player.single().is_ok_and(|t| Vec2::new(t.translation.x, t.translation.z).distance(LIGHTHOUSE) < 5.6);
    if reach.beacon != near {
        reach.beacon = near;
    }
}

pub struct BeaconViewPlugin;

impl Plugin for BeaconViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Shown>()
            .add_systems(OnEnter(AppState::Playing), |mut s: ResMut<Shown>| s.0 = None)
            .add_systems(Update, (show, turn, reach.before(crate::player::PlayerSet)).run_if(in_state(AppState::Playing)));
    }
}
