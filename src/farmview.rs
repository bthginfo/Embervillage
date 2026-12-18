//! The farm as it is drawn: the tilled soil (dry or wet), what grows in it, and what lies on it, kept in step with
//! the [`Game`]'s farm. The shipping bin.

use crate::game::crops::{CropId, Look};
use crate::game::farm::{self, Crop, Obj, Tile};
use crate::game::items::Item;
use crate::game::Game;
use crate::paint::flora::boulder;
use crate::paint::{LeafMat, PaintHandles, SolidMat, SolidU};
use crate::session::GameEvent;
use crate::states::AppState;
use crate::util::*;
use crate::world::build::Flora;
use crate::world::layout::*;
use crate::world::meshgen::*;
use crate::world::props::{prop_mesh, PropKind, TreeKind};
use crate::world::terrain::Terrain;
use bevy::light::NotShadowCaster;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

/// The farm's materials (also used for the wild places).
#[derive(Resource, Clone)]
pub struct FarmMats {
    pub plain: Handle<SolidMat>,
    pub rock: Handle<SolidMat>,
    pub bark: Handle<SolidMat>,
}

#[derive(Resource)]
struct FarmAssets {
    plain: Handle<SolidMat>,
    rock: Handle<SolidMat>,
    bark: Handle<SolidMat>,
    meshes: HashMap<String, Handle<Mesh>>,
}

/// What is shown on each tile, and its key (when the key changes it is made anew).
#[derive(Resource, Default)]
struct Shown {
    crops: HashMap<Tile, (Entity, String)>,
    objs: HashMap<Tile, (Entity, String)>,
    soil: Option<Entity>,
    soil_key: u64,
}

#[derive(Component)]
struct FarmThing;

/// A thing that was struck wobbles a moment.
#[derive(Component)]
pub struct Wobble {
    pub t: f32,
    pub base: Quat,
}

fn setup(mut commands: Commands, mut solids: ResMut<Assets<SolidMat>>) {
    let plain = solids.add(SolidMat { solid: SolidU { kind: Vec4::new(2.0, 1.0, 0.0, 0.0), moss: Vec4::ZERO } });
    let rock = solids.add(SolidMat { solid: SolidU { kind: Vec4::new(1.0, 0.9, 3.0, 0.4), moss: Vec4::new(0.165, 0.42, 0.18, 1.0) } });
    let bark = solids.add(SolidMat { solid: SolidU { kind: Vec4::new(0.0, 2.2, 5.0, 0.35), moss: Vec4::new(0.165, 0.42, 0.18, 1.0) } });
    commands.insert_resource(FarmMats { plain: plain.clone(), rock: rock.clone(), bark: bark.clone() });
    commands.insert_resource(FarmAssets { plain, rock, bark, meshes: HashMap::default() });
    commands.insert_resource(Shown::default());
}

fn c3(hex: u32) -> Vec3 {
    let l = lin_hex(hex);
    Vec3::new(l.red, l.green, l.blue)
}

/// A crop at a stage of its growth (4: grown; ripe: with its fruit on).
pub fn crop_mesh(id: CropId, stage: u32, ripe: bool, dead: bool) -> MeshBuf {
    let d = id.def();
    let mut mb = MeshBuf::default();
    let mut rng = Rng::new(id as u64 * 31 + stage as u64);
    let leaf = if dead { lin(0x8a6a40) } else { lin(d.leaf) };
    let leaf2 = if dead { lin(0x6a5030) } else { lin(d.leaf) * 0.75 };
    let fruit = lin(d.fruit);
    if stage == 0 {
        // (a little mound with the first green showing)
        mb.add_solid(&ico(0.2, 1), Transform::from_xyz(0.0, 0.02, 0.0).with_scale(Vec3::new(1.0, 0.42, 1.0)), lin(0x4a2e1a));
        for i in 0..3 {
            let a = i as f32 * 2.1 + 0.4;
            let dir = Quat::from_rotation_y(a) * Quat::from_rotation_x(0.55);
            mb.add_solid(&cuboid(0.07, 0.02, 0.13), Transform::from_translation(Vec3::Y * 0.1 + dir * Vec3::new(0.0, 0.0, 0.06)).with_rotation(dir), leaf);
        }
        return mb;
    }
    let g = (stage as f32 / 4.0).min(1.0);
    // a rosette of leaves
    let n = 4 + stage as usize;
    let leaf_len = 0.12 + 0.24 * g;
    let tall = matches!(d.look, Look::Tall | Look::Vine);
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU + rng.f() * 0.4;
        let tilt = if tall { 0.5 } else { 0.9 + rng.f() * 0.3 };
        let dir = Quat::from_rotation_y(a) * Quat::from_rotation_x(tilt);
        let len = leaf_len * (0.8 + rng.f() * 0.4);
        mb.add_solid(&cuboid(0.07 + 0.05 * g, 0.02, len), Transform::from_translation(dir * Vec3::new(0.0, 0.0, len * 0.5) + Vec3::Y * 0.04).with_rotation(dir), if i % 2 == 0 { leaf } else { leaf2 });
    }
    match d.look {
        Look::Tall => {
            let h = 0.3 + 1.3 * g;
            mb.add_solid(&cyl(0.035, h, 5), Transform::from_xyz(0.0, h * 0.5, 0.0), leaf2);
            for k in 0..(stage * 2) {
                let y = 0.2 + k as f32 / (stage * 2) as f32 * h * 0.9;
                let a = k as f32 * 2.4;
                let dir = Quat::from_rotation_y(a) * Quat::from_rotation_x(0.9);
                mb.add_solid(&cuboid(0.06, 0.015, 0.34 * g + 0.1), Transform::from_translation(Vec3::Y * y + dir * Vec3::new(0.0, 0.0, 0.16)).with_rotation(dir), leaf);
            }
            if stage >= 4 && (ripe || dead) {
                if id == CropId::Wheat {
                    for k in 0..5 {
                        let o = Vec3::new((k as f32 * 1.7).sin() * 0.12, 0.0, (k as f32 * 2.3).cos() * 0.12);
                        mb.add_solid(&cyl(0.012, h, 4), Transform::from_translation(o + Vec3::Y * h * 0.5), lin(0xc8a848));
                        mb.add_solid(&capsule(0.035, 0.16), Transform::from_translation(o + Vec3::Y * (h + 0.06)), fruit);
                    }
                } else {
                    for s in [-1.0, 1.0] {
                        mb.add_solid(&capsule(0.06, 0.2), Transform::from_xyz(0.08 * s, h * 0.6, 0.0).with_rotation(Quat::from_rotation_z(0.4 * s)), fruit);
                    }
                }
            }
        }
        Look::Vine => {
            let h = 0.3 + 1.0 * g;
            mb.add_solid(&cyl(0.025, h + 0.2, 4), Transform::from_xyz(0.06, (h + 0.2) * 0.5, 0.0), lin(0x8a6a40));
            for k in 0..(3 + stage * 2) {
                let y = 0.15 + k as f32 * h / (3 + stage * 2) as f32;
                let o = Vec3::new((k as f32 * 2.1).sin() * 0.16, y, (k as f32 * 1.3).cos() * 0.16);
                mb.add_solid(&ico(0.08 + 0.05 * g, 0), Transform::from_translation(o).with_scale(Vec3::new(1.2, 0.6, 1.2)), if k % 2 == 0 { leaf } else { leaf2 });
            }
            if stage >= 4 && ripe {
                for k in 0..5 {
                    let o = Vec3::new((k as f32 * 2.7).sin() * 0.18, 0.3 + k as f32 * h * 0.15, (k as f32 * 1.9).cos() * 0.18);
                    let r = if id == CropId::Grape { 0.05 } else { 0.08 };
                    if id == CropId::Eggplant {
                        mb.add_solid(&capsule(0.06, 0.12), Transform::from_translation(o), fruit);
                    } else {
                        mb.add_solid(&ico(r, 1), Transform::from_translation(o), fruit);
                    }
                }
            }
        }
        Look::Bush => {
            let r = 0.12 + 0.2 * g;
            for k in 0..(3 + stage) {
                let a = k as f32 * 2.1;
                let o = Vec3::new(a.sin() * r * 0.6, r * 0.8 + (k % 2) as f32 * 0.06, a.cos() * r * 0.6);
                mb.add_solid(&ico(r * 0.7, 1), Transform::from_translation(o).with_scale(Vec3::new(1.0, 0.8, 1.0)), if k % 2 == 0 { leaf } else { leaf2 });
            }
            if stage >= 4 && ripe {
                for k in 0..7 {
                    let a = k as f32 * 0.9;
                    let o = Vec3::new(a.sin() * r * 0.95, r * (0.5 + (k % 3) as f32 * 0.35), a.cos() * r * 0.95);
                    mb.add_solid(&ico(0.05, 1), Transform::from_translation(o), fruit);
                }
            }
        }
        Look::Ground => {
            for k in 0..(stage * 2) {
                let a = k as f32 * 1.7;
                let o = Vec3::new(a.sin() * 0.3 * g, 0.06, a.cos() * 0.3 * g);
                mb.add_solid(&ico(0.1 + 0.06 * g, 0), Transform::from_translation(o).with_scale(Vec3::new(1.3, 0.45, 1.3)), leaf);
            }
            if stage >= 3 && !dead {
                let s = if stage >= 4 { 0.32 } else { 0.14 };
                let col = if stage >= 4 { fruit } else { leaf2 };
                mb.add_solid(&ico(s, 2), Transform::from_xyz(0.05, s * 0.75, 0.05).with_scale(Vec3::new(1.0, 0.82, 1.0)), col);
                if id == CropId::Pumpkin && stage >= 4 {
                    mb.add_solid(&cyl(0.03, 0.1, 5), Transform::from_xyz(0.05, s * 1.5, 0.05), lin(0x5a7a3a));
                }
            }
        }
        Look::Root => {
            if stage >= 4 {
                mb.add_solid(&ico(0.13, 1), Transform::from_xyz(0.0, 0.05, 0.0).with_scale(Vec3::new(1.0, 0.75, 1.0)), fruit);
            }
        }
        Look::Head => {
            if stage >= 3 {
                let s = 0.1 + 0.08 * g;
                mb.add_solid(&ico(s, 1), Transform::from_xyz(0.0, s * 0.9, 0.0), fruit);
            }
        }
    }
    mb
}

pub fn obj_mesh_pub(o: Obj, t: Tile) -> (MeshBuf, u8) {
    obj_mesh(o, t)
}

fn obj_mesh(o: Obj, t: Tile) -> (MeshBuf, u8) {
    // (0: plain, 1: rock, 2: bark)
    let seed = (t.0 * 73 + t.1 * 151) as u32;
    let mut rng = Rng::new(seed as u64);
    match o {
        Obj::Weed => {
            let mut mb = prop_mesh(PropKind::Fern, seed % 6 + PropKind::Fern as u32 * 31);
            mb = mb.transformed(Transform::from_scale(Vec3::splat(0.75)));
            (mb, 0)
        }
        Obj::Twig => (prop_mesh(PropKind::Log, seed % 6).transformed(Transform::from_scale(Vec3::splat(0.45))), 0),
        Obj::Stone => {
            let mut mb = MeshBuf::default();
            boulder(&mut mb, Vec3::ZERO, 0.32 + rng.f() * 0.1, c3(0xa8a49c), &mut rng);
            (mb, 1)
        }
        Obj::Boulder(_) => {
            let mut mb = MeshBuf::default();
            boulder(&mut mb, Vec3::new(0.0, 0.1, 0.0), 0.95, c3(0x9c988f), &mut rng);
            (mb, 1)
        }
        Obj::Stump(_) => (prop_mesh(PropKind::Stump, seed % 6 + PropKind::Stump as u32 * 31).transformed(Transform::from_scale(Vec3::splat(0.9))), 0),
        Obj::Forage(i) => {
            let mut mb = MeshBuf::default();
            let d = i.def();
            for k in 0..4 {
                let a = k as f32 * 1.57 + 0.3;
                let dir = Quat::from_rotation_y(a) * Quat::from_rotation_x(1.0);
                mb.add_solid(&cuboid(0.08, 0.02, 0.22), Transform::from_translation(dir * Vec3::new(0.0, 0.0, 0.1)).with_rotation(dir), lin(0x5aa040));
            }
            mb.add_solid(&ico(0.09, 1), Transform::from_xyz(0.0, 0.12, 0.0), lin(d.color));
            mb.add_solid(&ico(0.06, 1), Transform::from_xyz(0.07, 0.08, 0.04), lin(d.accent));
            (mb, 0)
        }
        Obj::Placed(i) => (placed_mesh(i), 0),
        Obj::Tree(..) => (MeshBuf::default(), 2),
    }
}

/// Things the player sets down, drawn simply.
pub fn placed_mesh(i: Item) -> MeshBuf {
    let mut mb = MeshBuf::default();
    let d = i.def();
    let (a, b) = (lin(d.color), lin(d.accent));
    match i {
        Item::Sprinkler | Item::GoodSprinkler => {
            mb.add_solid(&cyl(0.12, 0.3, 8), Transform::from_xyz(0.0, 0.15, 0.0), a);
            mb.add_solid(&ico(0.08, 1), Transform::from_xyz(0.0, 0.34, 0.0), b);
        }
        Item::Scarecrow => {
            mb.add_solid(&cyl(0.04, 1.6, 5), Transform::from_xyz(0.0, 0.8, 0.0), lin(0x8a5a2a));
            mb.add_solid(&cuboid(1.0, 0.06, 0.06), Transform::from_xyz(0.0, 1.2, 0.0), lin(0x8a5a2a));
            mb.add_solid(&cuboid(0.5, 0.6, 0.25), Transform::from_xyz(0.0, 1.05, 0.0), lin(0x6a8ac8));
            mb.add_solid(&ico(0.18, 1), Transform::from_xyz(0.0, 1.55, 0.0), lin(0xe8d8a8));
            mb.add_solid(&cone(0.3, 0.25, 8), Transform::from_xyz(0.0, 1.75, 0.0), a);
        }
        Item::WoodPath | Item::StonePath => {
            for k in 0..4 {
                let o = Vec3::new(((k % 2) as f32 - 0.5) * 0.55, 0.02, ((k / 2) as f32 - 0.5) * 0.55);
                mb.add_solid(&cuboid(0.5, 0.05, 0.5), Transform::from_translation(o).with_rotation(Quat::from_rotation_y(k as f32 * 0.1)), if k % 2 == 0 { a } else { b });
            }
        }
        Item::Fence => {
            mb.add_solid(&cuboid(0.12, 0.9, 0.12), Transform::from_xyz(0.0, 0.45, 0.0), a);
            for y in [0.3, 0.7] {
                mb.add_solid(&cuboid(1.2, 0.08, 0.05), Transform::from_xyz(0.0, y, 0.0), b);
            }
        }
        Item::Lantern => {
            mb.add_solid(&cyl(0.04, 1.4, 5), Transform::from_xyz(0.0, 0.7, 0.0), b);
            mb.add_solid(&cuboid(0.22, 0.28, 0.22), Transform::from_xyz(0.0, 1.5, 0.0), a);
        }
        _ => {
            mb.add_solid(&cuboid(0.8, 0.7, 0.7), Transform::from_xyz(0.0, 0.35, 0.0), a);
            mb.add_solid(&cuboid(0.84, 0.12, 0.74), Transform::from_xyz(0.0, 0.62, 0.0), b);
        }
    }
    mb
}

fn tree_kind(v: u8) -> (TreeKind, u32) {
    match v % 6 {
        0 => (TreeKind::Green, 0),
        1 => (TreeKind::Warm, 1),
        2 => (TreeKind::Birch, 2),
        3 => (TreeKind::Green, 3),
        4 => (TreeKind::Pine, 1),
        _ => (TreeKind::Warm, 2),
    }
}

fn crop_key(c: &Crop) -> String {
    format!("{:?}{}{}{}", c.id, c.stage(), c.ripe() as u8, c.dead as u8)
}

#[allow(clippy::too_many_arguments)]
fn sync_farm(
    mut commands: Commands,
    game: Res<Game>,
    terrain: Res<Terrain>,
    flora: Res<Flora>,
    handles: Res<PaintHandles>,
    mut fa: ResMut<FarmAssets>,
    mut shown: ResMut<Shown>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if !game.is_changed() && shown.soil.is_some() {
        return;
    }
    let h_at = |t: Tile| {
        let c = farm::world_of(t);
        Vec3::new(c.x, terrain.height(c.x, c.y), c.y)
    };
    // the soil: one mesh for all of it, made anew when it changed
    let key = {
        let mut k: u64 = 1469598103934665603;
        for (t, s) in &game.farm.soil {
            k = (k ^ (t.0 as u64 * 131 + t.1 as u64 * 7 + s.watered as u64 * 3 + s.fert as u64)).wrapping_mul(1099511628211);
        }
        k
    };
    if key != shown.soil_key || shown.soil.is_none() {
        shown.soil_key = key;
        if let Some(e) = shown.soil.take() {
            commands.entity(e).despawn();
        }
        let mut mb = MeshBuf::default();
        for (t, s) in &game.farm.soil {
            let p = h_at(*t);
            let base = if s.watered { lin(0x4a3020) } else { lin(0x8c5e38) };
            let rim = if s.watered { lin(0x5a3a26) } else { lin(0x9e6c42) };
            mb.add_solid(&cuboid(TILE * 0.98, 0.1, TILE * 0.98), Transform::from_translation(p + Vec3::Y * 0.0), base);
            // (furrows)
            for k in [-0.3, 0.0, 0.3] {
                mb.add_solid(&cuboid(TILE * 0.9, 0.05, 0.12), Transform::from_translation(p + Vec3::new(0.0, 0.06, k * TILE)), rim);
            }
            if s.fert {
                mb.add_solid(&cuboid(0.12, 0.03, 0.12), Transform::from_translation(p + Vec3::new(0.3, 0.08, 0.2)), lin(0xe8e0d0));
            }
        }
        if !mb.is_empty() {
            let e = commands.spawn((Mesh3d(meshes.add(mb.build())), MeshMaterial3d(fa.plain.clone()), Transform::IDENTITY, NotShadowCaster, FarmThing, DespawnOnExit(AppState::Playing))).id();
            shown.soil = Some(e);
        } else {
            let e = commands.spawn((Transform::IDENTITY, FarmThing, DespawnOnExit(AppState::Playing))).id();
            shown.soil = Some(e);
        }
    }
    // the crops
    let mut keep = Vec::new();
    for (t, s) in &game.farm.soil {
        let Some(c) = &s.crop else { continue };
        let k = crop_key(c);
        keep.push(*t);
        if shown.crops.get(t).is_some_and(|(_, kk)| *kk == k) {
            continue;
        }
        if let Some((e, _)) = shown.crops.remove(t) {
            commands.entity(e).despawn();
        }
        let mh = fa.meshes.entry(k.clone()).or_insert_with(|| meshes.add(crop_mesh(c.id, c.stage(), c.ripe() || (c.grown() && c.id.def().regrow == 0), c.dead).build())).clone();
        let turn = hash2(t.0, t.1, 77) * std::f32::consts::TAU;
        let e = commands.spawn((Mesh3d(mh), MeshMaterial3d(fa.plain.clone()), Transform::from_translation(h_at(*t) + Vec3::Y * 0.05).with_rotation(Quat::from_rotation_y(turn)), NotShadowCaster, FarmThing, DespawnOnExit(AppState::Playing))).id();
        shown.crops.insert(*t, (e, k));
    }
    let gone: Vec<Tile> = shown.crops.keys().filter(|t| !keep.contains(t)).copied().collect();
    for t in gone {
        if let Some((e, _)) = shown.crops.remove(&t) {
            commands.entity(e).despawn();
        }
    }
    // what lies about
    let leaf = handles.leaves.first().cloned();
    for (t, o) in &game.farm.objs {
        let k = match o {
            Obj::Stump(_) => "stump".to_string(),
            Obj::Boulder(_) => "boulder".to_string(),
            Obj::Tree(_, v) => format!("tree{v}"),
            other => format!("{other:?}"),
        };
        if shown.objs.get(t).is_some_and(|(_, kk)| *kk == k) {
            continue;
        }
        if let Some((e, _)) = shown.objs.remove(t) {
            commands.entity(e).despawn();
        }
        let p = h_at(*t);
        let turn = hash2(t.0, t.1, 91) * std::f32::consts::TAU;
        let e = if let Obj::Tree(_, v) = o {
            let (kind, var) = tree_kind(*v);
            let root = commands.spawn((Transform::from_translation(p).with_rotation(Quat::from_rotation_y(turn)).with_scale(Vec3::splat(0.62)), Visibility::default(), FarmThing, DespawnOnExit(AppState::Playing))).id();
            if let Some(pr) = flora.protos.get(&(kind, var % kind.variants())) {
                if let (Some((m, a)), Some(l)) = (&pr.near, &leaf) {
                    let c = commands.spawn((Mesh3d(m.clone()), MeshMaterial3d::<LeafMat>(l.clone()), *a, NotShadowCaster)).id();
                    commands.entity(root).add_child(c);
                }
                if let Some(w) = &pr.wood {
                    let c = commands.spawn((Mesh3d(w.clone()), MeshMaterial3d(fa.bark.clone()), NotShadowCaster)).id();
                    commands.entity(root).add_child(c);
                }
            }
            root
        } else {
            let mk = format!("obj:{k}:{}", (t.0 * 7 + t.1 * 3).rem_euclid(5));
            let (mb, mat) = obj_mesh(*o, *t);
            let mh = fa.meshes.entry(mk).or_insert_with(|| meshes.add(mb.build())).clone();
            let mat = match mat {
                1 => fa.rock.clone(),
                _ => fa.plain.clone(),
            };
            commands.spawn((Mesh3d(mh), MeshMaterial3d(mat), Transform::from_translation(p).with_rotation(Quat::from_rotation_y(turn)), NotShadowCaster, FarmThing, DespawnOnExit(AppState::Playing))).id()
        };
        shown.objs.insert(*t, (e, k));
    }
    let gone: Vec<Tile> = shown.objs.keys().filter(|t| !game.farm.objs.contains_key(t)).copied().collect();
    for t in gone {
        if let Some((e, _)) = shown.objs.remove(&t) {
            commands.entity(e).despawn();
        }
    }
}

fn wobble_struck(mut commands: Commands, mut events: MessageReader<GameEvent>, shown: Res<Shown>, q: Query<&Transform>) {
    for GameEvent(e) in events.read() {
        if let crate::game::Ev::Hit { tile, broken: false } = e {
            if let Some((ent, _)) = shown.objs.get(tile) {
                if let Ok(tf) = q.get(*ent) {
                    commands.entity(*ent).insert(Wobble { t: 0.0, base: tf.rotation });
                }
            }
        }
    }
}

fn animate_wobble(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Transform, &mut Wobble)>) {
    for (e, mut tf, mut w) in &mut q {
        w.t += time.delta_secs();
        let k = (1.0 - w.t / 0.4).max(0.0);
        tf.rotation = w.base * Quat::from_rotation_z((w.t * 40.0).sin() * 0.06 * k);
        if k <= 0.0 {
            tf.rotation = w.base;
            commands.entity(e).remove::<Wobble>();
        }
    }
}

fn reset(mut shown: ResMut<Shown>) {
    *shown = Shown::default();
}

/// The shipping bin by the house.
fn spawn_bin(mut commands: Commands, server: Res<AssetServer>, terrain: Res<Terrain>) {
    let h = terrain.height(SHIP_BIN.x, SHIP_BIN.y);
    commands.spawn((
        WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset("models/dungeon/chest.glb"))),
        Transform::from_xyz(SHIP_BIN.x, h, SHIP_BIN.y).with_rotation(Quat::from_rotation_y(std::f32::consts::PI * 0.0)).with_scale(Vec3::splat(0.8)),
        DespawnOnExit(AppState::Playing),
    ));
}

pub struct FarmViewPlugin;

impl Plugin for FarmViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(OnEnter(AppState::Playing), (reset, spawn_bin))
            .add_systems(Update, (sync_farm, wobble_struck, animate_wobble).run_if(in_state(AppState::Playing)));
    }
}
