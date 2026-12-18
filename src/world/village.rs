//! The village of Glimmbach and the farmstead: the houses (KayKit's medieval hexagon set, CC0), where they stand,
//! which way their doors face, and the little things round them.

use super::layout::*;
use super::props::{Colliders, Crowns};
use super::terrain::Terrain;
use crate::states::AppState;
use bevy::prelude::*;

/// What a building is for (who lives or works there).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BuildingId {
    Farmhouse,
    Store,
    Smithy,
    Carpenter,
    Tavern,
    Hall,
    Ranch,
    Home(u8),
    Windmill,
    Watermill,
    Well,
}

pub struct Building {
    pub id: BuildingId,
    pub path: &'static str,
    pub pos: Vec2,
    /// the direction its door faces
    pub face: Vec2,
    pub scale: f32,
    /// its footprint's radius
    pub radius: f32,
}

impl Building {
    /// How wide and how high (above the ground) it stands in the camera's way: a house is about as high as it is
    /// wide, the roof included; the well, a small roof on posts, is 0.83 of its scale high and 0.34 of it out.
    pub fn view_block(&self) -> (f32, f32) {
        if self.id == BuildingId::Well {
            (self.scale * 0.34 + 0.6, self.scale * 0.83)
        } else {
            (self.radius + 0.6, self.radius * 2.2 + 1.0)
        }
    }
    pub fn yaw(&self) -> f32 {
        // (the town's models have their door on +z: turned by yaw, +z goes to (sin, cos))
        self.face.x.atan2(self.face.y)
    }
    /// Where one stands before its door.
    pub fn door(&self) -> Vec2 {
        self.pos + self.face.normalize() * (self.radius + 1.4)
    }
}

/// A point on the ring round the square (angle in degrees, 0 east, 90 south) and the way back to the square.
fn ring(deg: f32, r: f32) -> (Vec2, Vec2) {
    let d = Vec2::from_angle(deg.to_radians());
    (VILLAGE + d * r, -d)
}

macro_rules! b {
    ($id:expr, $path:expr, $deg:expr, $r:expr, $scale:expr, $rad:expr) => {{
        let (pos, face) = ring($deg, $r);
        Building { id: $id, path: $path, pos, face, scale: $scale, radius: $rad }
    }};
}

/// Every building on the island.
pub fn buildings() -> Vec<Building> {
    vec![
        Building { id: BuildingId::Farmhouse, path: "models/town/building_home_B_yellow.gltf", pos: HOUSE_POS, face: Vec2::Y, scale: 7.6, radius: 4.0 },
        b!(BuildingId::Store, "models/town/building_market_red.gltf", 225.0, 38.0, 4.2, 4.2),
        b!(BuildingId::Smithy, "models/town/building_blacksmith_blue.gltf", 305.0, 44.0, 7.0, 5.4),
        b!(BuildingId::Tavern, "models/town/building_tavern_green.gltf", 60.0, 42.0, 7.2, 6.0),
        b!(BuildingId::Carpenter, "models/town/building_lumbermill_yellow.gltf", 128.0, 46.0, 6.0, 5.2),
        b!(BuildingId::Hall, "models/town/building_church_yellow.gltf", 250.0, 62.0, 7.4, 5.2),
        b!(BuildingId::Ranch, "models/town/building_barracks_yellow.gltf", 150.0, 68.0, 6.0, 5.6),
        b!(BuildingId::Home(0), "models/town/building_home_A_red.gltf", 196.0, 58.0, 7.4, 4.0),
        b!(BuildingId::Home(1), "models/town/building_home_B_blue.gltf", 105.0, 62.0, 7.4, 4.0),
        b!(BuildingId::Home(2), "models/town/building_home_A_green.gltf", 76.0, 64.0, 7.4, 4.0),
        b!(BuildingId::Home(3), "models/town/building_home_B_red.gltf", 40.0, 60.0, 7.4, 4.0),
        b!(BuildingId::Home(4), "models/town/building_home_A_blue.gltf", 322.0, 62.0, 7.4, 4.0),
        b!(BuildingId::Home(5), "models/town/building_home_B_green.gltf", 284.0, 60.0, 7.4, 4.0),
        Building { id: BuildingId::Well, path: "models/town/building_well_blue.gltf", pos: SQUARE, face: Vec2::Y, scale: 4.0, radius: 1.6 },
        Building { id: BuildingId::Windmill, path: "models/town/building_windmill_yellow.gltf", pos: Vec2::new(150.0, 130.0), face: Vec2::new(-1.0, -0.6), scale: 7.0, radius: 4.4 },
        Building { id: BuildingId::Watermill, path: "models/town/building_watermill_blue.gltf", pos: Vec2::new(-96.0, -18.0), face: Vec2::new(0.4, 1.0), scale: 6.0, radius: 4.6 },
    ]
}

pub fn building(id: BuildingId) -> Building {
    buildings().into_iter().find(|b| b.id == id).expect("building")
}

/// Small things placed by hand: (model, position, yaw, scale, collider radius).
fn dressing() -> Vec<(&'static str, Vec2, f32, f32, f32)> {
    let mut v = vec![
        // the farmstead: barrels and crates by the house, a wheelbarrow, a sack
        ("models/town/barrel.gltf", HOUSE_POS + Vec2::new(5.6, 3.2), 0.0, 5.0, 0.6),
        ("models/town/crate_A_big.gltf", HOUSE_POS + Vec2::new(-5.8, 3.0), 0.3, 4.0, 0.7),
        ("models/town/wheelbarrow.gltf", HOUSE_POS + Vec2::new(-8.0, 7.0), 2.2, 4.0, 0.8),
        ("models/town/sack.gltf", HOUSE_POS + Vec2::new(6.8, 4.6), 0.8, 4.0, 0.0),
        // the market stalls' goods on the square
        ("models/town/crate_long_A.gltf", SQUARE + Vec2::new(-14.0, -9.0), 0.6, 4.0, 0.8),
        ("models/town/barrel.gltf", SQUARE + Vec2::new(-16.0, -6.0), 0.0, 5.0, 0.6),
        ("models/town/bucket_water.gltf", SQUARE + Vec2::new(3.0, 2.6), 0.0, 4.0, 0.0),
        ("models/town/resource_lumber.gltf", VILLAGE + Vec2::new(-22.0, 34.0), 1.0, 4.0, 1.0),
        ("models/town/resource_stone.gltf", VILLAGE + Vec2::new(30.0, -40.0), 0.2, 4.0, 1.0),
        ("models/town/weaponrack.gltf", VILLAGE + Vec2::new(33.0, -30.0), 2.4, 4.0, 0.5),
        ("models/town/pallet.gltf", VILLAGE + Vec2::new(-28.0, 40.0), 0.4, 4.0, 0.0),
        ("models/town/flag_yellow.gltf", SQUARE + Vec2::new(9.0, -9.0), 0.0, 5.0, 0.3),
        ("models/town/flag_red.gltf", SQUARE + Vec2::new(-9.0, 9.0), 0.0, 5.0, 0.3),
    ];
    // lanterns round the square
    for i in 0..8 {
        let a = i as f32 / 8.0 * std::f32::consts::TAU + 0.39;
        v.push(("models/grave/lantern_standing.gltf", SQUARE + Vec2::from_angle(a) * 20.0, -a, 1.6, 0.3));
    }
    // benches by the well
    for i in 0..4 {
        let a = i as f32 / 4.0 * std::f32::consts::TAU + 0.78;
        let d = Vec2::from_angle(a);
        v.push(("models/grave/bench.gltf", SQUARE + d * 9.0, d.x.atan2(d.y), 1.6, 0.0));
    }
    // the lanterns by the farmhouse door
    v.push(("models/grave/post_lantern.gltf", HOUSE_DOOR + Vec2::new(-3.2, 1.0), 0.0, 1.5, 0.25));
    v
}

/// A model to be shown in the world.
#[derive(Component)]
pub struct WorldModel;

/// The house a building is (on its root).
#[derive(Component, Clone, Copy)]
pub struct HouseOf(pub BuildingId);

pub fn spawn_village(commands: &mut Commands, server: &AssetServer, terrain: &Terrain, colliders: &mut Colliders, crowns: &mut Crowns) -> Vec<UntypedHandle> {
    let mut handles = Vec::new();
    for b in buildings() {
        let h = terrain.height(b.pos.x, b.pos.y);
        let scene: Handle<bevy::world_serialization::WorldAsset> = server.load(GltfAssetLabel::Scene(0).from_asset(b.path));
        handles.push(scene.clone().untyped());
        let sink = if b.scale > 3.0 { 0.3 } else { 0.0 };
        commands.spawn((
            WorldAssetRoot(scene),
            Transform::from_xyz(b.pos.x, h - sink, b.pos.y).with_rotation(Quat::from_rotation_y(b.yaw())).with_scale(Vec3::splat(b.scale)),
            WorldModel,
            HouseOf(b.id),
            DespawnOnExit(AppState::Playing),
        ));
        colliders.add(b.pos, b.radius * 0.85);
        let (r, top) = b.view_block();
        crowns.add_house(b.pos, r, h - 2.0, h + top);
    }
    for (path, pos, yaw, scale, col) in dressing() {
        let h = terrain.height(pos.x, pos.y);
        let scene: Handle<bevy::world_serialization::WorldAsset> = server.load(GltfAssetLabel::Scene(0).from_asset(path));
        handles.push(scene.clone().untyped());
        commands.spawn((
            WorldAssetRoot(scene),
            Transform::from_xyz(pos.x, h - 0.05, pos.y).with_rotation(Quat::from_rotation_y(yaw)).with_scale(Vec3::splat(scale)),
            WorldModel,
            DespawnOnExit(AppState::Playing),
        ));
        if col > 0.0 {
            colliders.add(pos, col);
        }
    }
    // the farm's fence: along its edges, open where the roads leave it
    let r = farm_rect();
    let gaps = [Vec2::new(r.max.x, 96.0), Vec2::new(-235.0, r.min.y), Vec2::new(r.min.x, 110.0), HOUSE_DOOR];
    let mut fence = |a: Vec2, b: Vec2| {
        let len = a.distance(b);
        let n = (len / 2.0).floor() as i32;
        let dir = (b - a) / len;
        for i in 0..n {
            let p = a + dir * (i as f32 + 0.5) * 2.0;
            if gaps.iter().any(|g| g.distance(p) < 4.5) || p.distance(HOUSE_POS) < 9.0 {
                continue;
            }
            let h = terrain.height(p.x, p.y);
            let scene: Handle<bevy::world_serialization::WorldAsset> = server.load(GltfAssetLabel::Scene(0).from_asset("models/town/fence_wood_straight.gltf"));
            handles.push(scene.clone().untyped());
            // (the fence piece runs along its z, one unit off its origin in x: turned to run along the edge, and moved
            // back so that its middle stands at p)
            let rot = Quat::from_rotation_y(dir.x.atan2(dir.y));
            commands.spawn((
                WorldAssetRoot(scene),
                Transform::from_translation(Vec3::new(p.x, h - 0.05, p.y) + rot * Vec3::X).with_rotation(rot).with_scale(Vec3::new(1.0, 2.2, 1.75)),
                WorldModel,
                DespawnOnExit(AppState::Playing),
            ));
            colliders.add(p, 0.6);
        }
    };
    let m = 1.5;
    fence(Vec2::new(r.min.x - m, r.min.y - m), Vec2::new(r.max.x + m, r.min.y - m));
    fence(Vec2::new(r.max.x + m, r.min.y - m), Vec2::new(r.max.x + m, r.max.y + m));
    fence(Vec2::new(r.max.x + m, r.max.y + m), Vec2::new(r.min.x - m, r.max.y + m));
    fence(Vec2::new(r.min.x - m, r.max.y + m), Vec2::new(r.min.x - m, r.min.y - m));
    handles
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No house stands on a road, nor in another house, and every door can be reached.
    #[test]
    fn houses_stand_clear() {
        let all = buildings();
        for (i, a) in all.iter().enumerate() {
            let rd = super::super::terrain::road_distance(a.pos);
            assert!(rd > a.radius + ROAD_HALF_WIDTH - 0.5 || a.id == BuildingId::Farmhouse || a.id == BuildingId::Well, "{:?} stands on a road ({rd:.1} m)", a.id);
            for b in all.iter().skip(i + 1) {
                assert!(a.pos.distance(b.pos) > a.radius + b.radius + 2.0, "{:?} and {:?} overlap", a.id, b.id);
            }
        }
    }
    /// Every building, the well on the square included, pulls the camera in before it, so that its roof never hides
    /// the hero; seen from high above its roof it does not.
    #[test]
    fn every_building_keeps_the_camera_out() {
        for b in buildings() {
            let mut cr = super::super::props::Crowns::default();
            let (r, top) = b.view_block();
            cr.add_house(b.pos, r, -2.0, top);
            let stand = b.radius * 0.85 + 0.4;
            let from = Vec3::new(b.pos.x + stand, 1.1, b.pos.y);
            let across = Vec3::new(-1.0, 0.45, 0.0).normalize();
            assert!(cr.first_block(from, across, 13.0).is_some(), "{:?} does not keep the camera out", b.id);
            let away = Vec3::new(1.0, 0.45, 0.0).normalize();
            assert!(cr.first_block(from, away, 13.0).is_none(), "{:?} pulls the camera in when looking away", b.id);
            assert!(cr.first_block(Vec3::new(b.pos.x + stand, top + 1.0, b.pos.y), Vec3::NEG_X, 13.0).is_none(), "{:?} has no roof", b.id);
        }
    }
}
