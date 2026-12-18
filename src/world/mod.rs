//! World: terrain generation (background task at boot), environment, props, the village.

pub mod build;
pub mod layout;
pub mod meshgen;
pub mod props;
pub mod terrain;
pub mod village;
pub mod vista;

use crate::paint::flora::{flower_mesh, grass_mesh};
use build::Flora;
use crate::paint::{self, FlowerMat, GrassLayer, GrassMat, GrassPusher, GroundMat, LeafMat, PaintHandles, PaintMaps, RangeMat, SkyMat, SkyU, SolidMat, SolidU, WaterMat, WaterU};
use crate::settings::{Quality, Settings};
use crate::states::AppState;
use crate::util::*;
use bevy::camera::visibility::{NoFrustumCulling, VisibilityRange};
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::tasks::{block_on, futures_lite::future, AsyncComputeTaskPool, Task};
use layout::*;
use terrain::Terrain;

/// The world map's size in pixels (half a pixel per metre).
pub const MAP_PX: u32 = 1024;

/// Can one stand here: on the island, or on the floor of a place below or a room?
pub fn walkable_at(t: &Terrain, p: Vec2) -> bool {
    if p.x > UNDER_X - 400.0 {
        if crate::houseview::in_room(p) {
            return crate::houseview::walkable(p);
        }
        return crate::below::walkable(p);
    }
    t.walkable(p.x, p.y)
}

pub fn zone_name_at(t: &Terrain, x: f32, z: f32) -> &'static str {
    if x > UNDER_X - 400.0 {
        if crate::houseview::in_room(Vec2::new(x, z)) {
            return "Dein Haus";
        }
        return crate::below::name_at(Vec2::new(x, z));
    }
    t.zone(x, z).name()
}

#[derive(Resource)]
struct TerrainTask(Task<build::WorldBuild>);

/// Painted map texture for minimap / world map.
#[derive(Resource, Clone)]
pub struct MapImage(pub Handle<Image>);

/// Current zone of the player (drives fog, music, banners).
#[derive(Resource, Clone, Copy, PartialEq)]
pub struct CurrentZone(pub ZoneId);

impl Default for CurrentZone {
    fn default() -> Self {
        CurrentZone(ZoneId::Meadow)
    }
}

/// Handles we wait for before leaving the loading screen.
#[derive(Resource, Default)]
pub struct LoadingHandles(pub Vec<UntypedHandle>);

#[derive(Component)]
pub struct SkyDome;

#[derive(Component)]
pub struct FarRanges;

#[derive(Component)]
pub struct WaterPlane;

fn start_terrain_task(mut commands: Commands, settings: Res<Settings>) {
    let pool = AsyncComputeTaskPool::get();
    let q = settings.quality;
    let task = pool.spawn(async move { build::build_world(q) });
    commands.insert_resource(TerrainTask(task));
}

fn poll_terrain_task(mut commands: Commands, task: Option<ResMut<TerrainTask>>, mut images: ResMut<Assets<Image>>, mut meshes: ResMut<Assets<Mesh>>) {
    let Some(mut task) = task else { return };
    if let Some(b) = block_on(future::poll_once(&mut task.0)) {
        let t = b.terrain;
        if std::env::var("EMBERVILLAGE_STATS").is_ok() {
            let mb = |m: &meshgen::MeshBuf| m.pos.len() * 40 + m.idx.len() * 4;
            let rocks: usize = b.chunks.iter().map(|c| c.rock.iter().map(mb).sum::<usize>() + mb(&c.plain)).sum();
            info!("STATS world: plain alone={} MB", b.chunks.iter().map(|c| mb(&c.plain)).sum::<usize>() >> 20);
            let ground = (terrain::GRID - 1) * (terrain::GRID - 1) / (terrain::CHUNK_CELLS * terrain::CHUNK_CELLS) * ((terrain::CHUNK_CELLS + 1) * (terrain::CHUNK_CELLS + 1) * 40 + terrain::CHUNK_CELLS * terrain::CHUNK_CELLS * 24);
            let wood: usize = b.protos.values().map(|p| mb(&p.wood)).sum();
            info!("STATS world: chunks={} rock+plain={} MB, ground={} MB, trees={} protos={} wood={} MB", b.chunks.len(), rocks >> 20, ground >> 20, b.trees.len(), b.protos.len(), wood >> 20);
        }
        let img = terrain::build_map_image(&t, MAP_PX);
        commands.insert_resource(MapImage(images.add(img)));
        let (height, kind, zone) = terrain::paint_map_images(&t);
        let shade = images.add(b.shade.image());
        commands.insert_resource(PaintMaps { height: images.add(height), kind: images.add(kind), zone: images.add(zone), shade });
        commands.insert_resource(Flora { chunks: b.chunks, trees: b.trees, colliders: b.colliders, protos: build::upload_protos(b.protos, &mut meshes) });
        commands.insert_resource(t);
        commands.remove_resource::<TerrainTask>();
    }
}

/// The trees out in the world, by cells of land; those near the hero are standing.
#[derive(Resource)]
pub struct TreeStream {
    cells: std::collections::HashMap<(i32, i32), Vec<usize>>,
    loaded: std::collections::HashMap<(i32, i32), Vec<Entity>>,
    leaf: Handle<LeafMat>,
    bark: Handle<SolidMat>,
    near_d: f32,
    far_d: f32,
    tick: f32,
}

const TREE_CELL: f32 = 96.0;

fn tree_cell(p: Vec2) -> (i32, i32) {
    ((p.x / TREE_CELL).floor() as i32, (p.y / TREE_CELL).floor() as i32)
}

/// Spawn one tree's parts.
#[allow(clippy::too_many_arguments)]
fn spawn_tree(commands: &mut Commands, flora: &Flora, t: &props::TreeSpot, leaf: &Handle<LeafMat>, bark: &Handle<SolidMat>, near_d: f32, far_d: f32, out: &mut Vec<Entity>) {
    let Some(p) = flora.protos.get(&(t.kind, t.variant)) else { return };
    let tf = Transform::from_translation(t.pos).with_scale(Vec3::splat(t.scale));
    if let Some((m, a)) = &p.near {
        out.push(commands.spawn((Mesh3d(m.clone()), MeshMaterial3d(leaf.clone()), tf, *a, VisibilityRange::abrupt(0.0, near_d), NotShadowCaster, DespawnOnExit(AppState::Playing))).id());
    }
    if let Some((m, a)) = &p.far {
        out.push(commands.spawn((Mesh3d(m.clone()), MeshMaterial3d(leaf.clone()), tf, *a, VisibilityRange::abrupt(near_d, far_d), NotShadowCaster, DespawnOnExit(AppState::Playing))).id());
    }
    if let Some(m) = &p.wood {
        let end = if t.kind.is_dead() { far_d * 0.7 } else { near_d * 1.15 };
        out.push(commands.spawn((Mesh3d(m.clone()), MeshMaterial3d(bark.clone()), tf, VisibilityRange::abrupt(0.0, end), NotShadowCaster, DespawnOnExit(AppState::Playing))).id());
    }
}

/// The trees of the cells within sight stand; those of cells left far behind are taken down.
fn stream_trees(mut commands: Commands, time: Res<Time>, stream: Option<ResMut<TreeStream>>, flora: Option<Res<Flora>>, player: Query<&Transform, With<crate::player::Player>>) {
    let (Some(mut s), Some(flora)) = (stream, flora) else { return };
    let Ok(ptf) = player.single() else { return };
    let p = Vec2::new(ptf.translation.x, ptf.translation.z);
    s.tick -= time.delta_secs();
    if s.tick > 0.0 && !s.loaded.is_empty() {
        return;
    }
    s.tick = 0.35;
    let reach = s.far_d + TREE_CELL * 0.8;
    let centre = |c: (i32, i32)| Vec2::new((c.0 as f32 + 0.5) * TREE_CELL, (c.1 as f32 + 0.5) * TREE_CELL);
    // (the first time all at once; then a few cells a tick, the nearest first)
    let first = s.loaded.is_empty();
    let mut want: Vec<(f32, (i32, i32))> = s.cells.keys().filter(|c| !s.loaded.contains_key(*c)).map(|c| (centre(*c).distance(p), *c)).filter(|x| x.0 < reach).collect();
    want.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let (leaf, bark, near_d, far_d) = (s.leaf.clone(), s.bark.clone(), s.near_d, s.far_d);
    for (_, c) in want.into_iter().take(if first { usize::MAX } else { 3 }) {
        let mut out = Vec::new();
        for i in s.cells[&c].clone() {
            spawn_tree(&mut commands, &flora, &flora.trees[i], &leaf, &bark, near_d, far_d, &mut out);
        }
        s.loaded.insert(c, out);
    }
    let gone: Vec<(i32, i32)> = s.loaded.keys().filter(|c| centre(**c).distance(p) > reach + TREE_CELL).copied().collect();
    for c in gone {
        for e in s.loaded.remove(&c).unwrap_or_default() {
            commands.entity(e).despawn();
        }
    }
}

/// All the stores of painted materials, for the systems that make the land.
#[derive(bevy::ecs::system::SystemParam)]
pub struct PaintStores<'w> {
    pub ground: ResMut<'w, Assets<GroundMat>>,
    pub grass: ResMut<'w, Assets<GrassMat>>,
    pub flowers: ResMut<'w, Assets<FlowerMat>>,
    pub water: ResMut<'w, Assets<WaterMat>>,
    pub leaves: ResMut<'w, Assets<LeafMat>>,
    pub solids: ResMut<'w, Assets<SolidMat>>,
    pub skies: ResMut<'w, Assets<SkyMat>>,
    pub ranges: ResMut<'w, Assets<RangeMat>>,
    pub handles: ResMut<'w, PaintHandles>,
    pub dyn_tex: Res<'w, crate::paint::PaintDynTex>,
}

/// The painted land: ground, water, rocks, trees, grass and flowers, the sky and the ranges, and the sun. With
/// `area`, only what lies within that circle (the title's view). Every entity gets `tag`.
pub fn spawn_land<T: Bundle + Clone>(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    ps: &mut PaintStores,
    maps: &PaintMaps,
    terrain: &Terrain,
    flora: &Flora,
    settings: &Settings,
    area: Option<(Vec2, f32)>,
    tag: T,
) {
    let pd = ps.dyn_tex.0.clone();
    *ps.handles = PaintHandles::default();
    let q = settings.quality;
    let inside = |p: Vec2, margin: f32| area.is_none_or(|(c, r)| p.distance(c) < r + margin);

    // ---------------- the ground
    let ground = ps.ground.add(GroundMat { pd: pd.clone(), height: maps.height.clone(), kind: maps.kind.clone(), zone: maps.zone.clone(), shade: maps.shade.clone() });
    ps.handles.ground.push(ground.clone());
    for (mut mesh, origin) in terrain::build_chunk_meshes(terrain) {
        if !inside(Vec2::new(origin.x + 32.0, origin.z + 32.0), 46.0) {
            continue;
        }
        mesh.remove_attribute(Mesh::ATTRIBUTE_COLOR);
        commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(ground.clone()), Transform::from_translation(origin), NotShadowCaster, tag.clone()));
    }

    // ---------------- water
    let water = ps.water.add(WaterMat {
        pd: pd.clone(),
        height: maps.height.clone(),
        kind: maps.kind.clone(),
        zone: maps.zone.clone(),
        shade: maps.shade.clone(),
        water: WaterU { deep: lin4(0x2a78a4), shallow: lin4(0x6fd0c4), sky_low: lin4(0xb9e2ff), sky_high: lin4(0x3f86ea) },
    });
    ps.handles.water.push(water.clone());
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(4300.0, 4300.0).subdivisions(10))),
        MeshMaterial3d(water),
        Transform::from_xyz(0.0, WATER_Y, 0.0),
        NotShadowCaster,
        WaterPlane,
        tag.clone(),
    ));

    // ---------------- rocks, and the small things merged per chunk
    let moss = Vec4::new(0.165, 0.42, 0.18, if q == Quality::Low { 0.0 } else { 1.0 });
    let detail = moss.w;
    let rock_mats = [
        ps.solids.add(SolidMat { solid: SolidU { kind: Vec4::new(1.0, 0.9, 3.0, 0.4), moss } }),
        ps.solids.add(SolidMat { solid: SolidU { kind: Vec4::new(1.0, 0.8, 7.0, 0.95), moss: Vec4::new(0.85, 0.92, 1.0, detail) } }),
        ps.solids.add(SolidMat { solid: SolidU { kind: Vec4::new(1.0, 1.1, 11.0, 0.0), moss } }),
    ];
    let plain_mat = ps.solids.add(SolidMat { solid: SolidU { kind: Vec4::new(2.0, 1.0, 0.0, 0.0), moss } });
    let bark_mat = ps.solids.add(SolidMat { solid: SolidU { kind: Vec4::new(0.0, 2.2, 5.0, 0.35), moss } });
    let (_, _, near_d, far_d) = build::tree_detail(q);
    for cp in &flora.chunks {
        if !inside(Vec2::new(cp.origin.x + 32.0, cp.origin.z + 32.0), 46.0) {
            continue;
        }
        for (k, buf) in cp.rock.iter().enumerate() {
            if !buf.is_empty() {
                commands.spawn((
                    Mesh3d(meshes.add(buf.clone().build())),
                    MeshMaterial3d(rock_mats[k].clone()),
                    Transform::from_translation(cp.origin),
                    VisibilityRange::abrupt(0.0, far_d * 0.8),
                    NotShadowCaster,
                    tag.clone(),
                ));
            }
        }
        if !cp.plain.is_empty() {
            commands.spawn((
                Mesh3d(meshes.add(cp.plain.clone().build())),
                MeshMaterial3d(plain_mat.clone()),
                Transform::from_translation(cp.origin),
                VisibilityRange::abrupt(0.0, near_d * 1.6),
                NotShadowCaster,
                tag.clone(),
            ));
        }
    }

    // (for looking at the small things one by one: `EMBERVILLAGE_PROPSHEET=1` lays them out in rows on the meadow)
    if area.is_none() && std::env::var("EMBERVILLAGE_PROPSHEET").is_ok() {
        use props::PropKind::*;
        let kinds = [Crystal, IceShard, Mushroom, Toadstool, Reeds, Fern, Broadleaf, Spires, Stump, Log, Drift, Pebbles];
        let mut sheet = meshgen::MeshBuf::default();
        for (i, k) in kinds.into_iter().enumerate() {
            for v in 0..3u32 {
                let (x, z) = (-236.0 + i as f32 * 3.5, 292.0 + v as f32 * 3.5);
                sheet.append(&props::prop_mesh(k, v + k as u32 * 31).transformed(Transform::from_xyz(x, terrain.height(x, z), z)));
            }
        }
        commands.spawn((Mesh3d(meshes.add(sheet.build())), MeshMaterial3d(plain_mat.clone()), Transform::IDENTITY, NotShadowCaster, tag.clone()));
    }

    // ---------------- trees: painted prototypes, drawn many times
    let leaf_mat = ps.leaves.add(LeafMat { pd: pd.clone() });
    ps.handles.leaves.push(leaf_mat.clone());
    if area.is_none() {
        // (out in the world the trees come and go with the hero, a cell of land at a time: see `stream_trees`)
        let mut cells: std::collections::HashMap<(i32, i32), Vec<usize>> = std::collections::HashMap::new();
        for (i, t) in flora.trees.iter().enumerate() {
            cells.entry(tree_cell(Vec2::new(t.pos.x, t.pos.z))).or_default().push(i);
        }
        commands.insert_resource(TreeStream { cells, loaded: Default::default(), leaf: leaf_mat.clone(), bark: bark_mat.clone(), near_d, far_d, tick: 0.0 });
    }
    for t in flora.trees.iter().filter(|_| area.is_some()) {
        if !inside(Vec2::new(t.pos.x, t.pos.z), 0.0) {
            continue;
        }
        let Some(p) = flora.protos.get(&(t.kind, t.variant)) else { continue };
        let tf = Transform::from_translation(t.pos).with_scale(Vec3::splat(t.scale));
        if let Some((m, a)) = &p.near {
            commands.spawn((Mesh3d(m.clone()), MeshMaterial3d(leaf_mat.clone()), tf, *a, VisibilityRange::abrupt(0.0, near_d), NotShadowCaster, tag.clone()));
        }
        if let Some((m, a)) = &p.far {
            commands.spawn((Mesh3d(m.clone()), MeshMaterial3d(leaf_mat.clone()), tf, *a, VisibilityRange::abrupt(near_d, far_d), NotShadowCaster, tag.clone()));
        }
        if let Some(m) = &p.wood {
            let end = if t.kind.is_dead() { far_d * 0.7 } else { near_d * 1.15 };
            commands.spawn((Mesh3d(m.clone()), MeshMaterial3d(bark_mat.clone()), tf, VisibilityRange::abrupt(0.0, end), NotShadowCaster, tag.clone()));
        }
    }

    // ---------------- grass, and the flowers in it
    let layers: &[(usize, usize, f32, [f32; 4], [f32; 3], u64)] = match q {
        Quality::Low => &[],
        Quality::Medium => &[(34_000, 3, 18.0, [5.5, 8.5, 3.0, -100.0], [0.024, 0.46, 0.02], 11), (46_000, 1, 64.0, [19.0, 27.0, 8.0, 7.0], [0.05, 0.5, 0.03], 23)],
        Quality::High => &[(140_000, 4, 28.0, [9.0, 13.5, 5.0, -100.0], [0.017, 0.44, 0.013], 11), (220_000, 2, 96.0, [30.0, 46.0, 12.0, 9.0], [0.032, 0.48, 0.022], 23)],
    };
    for (count, segs, tile, fade, size, seed) in layers {
        let m = ps.grass.add(GrassMat {
            pd: pd.clone(),
            height: maps.height.clone(),
            kind: maps.kind.clone(),
            zone: maps.zone.clone(),
            shade: maps.shade.clone(),
            layer: GrassLayer { tile: Vec4::new(*tile, 0.0, 0.0, 0.0), fade: Vec4::from_array(*fade), size: Vec3::from_array(*size).extend(0.0) },
        });
        ps.handles.grass.push(m.clone());
        commands.spawn((Mesh3d(meshes.add(grass_mesh(*count, *segs, *seed))), MeshMaterial3d(m), Transform::IDENTITY, NoFrustumCulling, NotShadowCaster, tag.clone()));
    }
    let flowers: Option<(usize, f32, [f32; 4])> = match q {
        Quality::Low => None,
        Quality::Medium => Some((10_000, 48.0, [15.0, 21.0, 6.0, -100.0])),
        Quality::High => Some((50_000, 80.0, [28.0, 38.0, 8.0, -100.0])),
    };
    if let Some((count, tile, fade)) = flowers {
        let m = ps.flowers.add(FlowerMat {
            pd: pd.clone(),
            height: maps.height.clone(),
            kind: maps.kind.clone(),
            zone: maps.zone.clone(),
            shade: maps.shade.clone(),
            layer: GrassLayer { tile: Vec4::new(tile, 0.0, 0.0, 0.0), fade: Vec4::from_array(fade), size: Vec4::new(1.0, 1.0, 0.0, 0.0) },
        });
        ps.handles.flowers.push(m.clone());
        commands.spawn((Mesh3d(meshes.add(flower_mesh(count, 37))), MeshMaterial3d(m), Transform::IDENTITY, NoFrustumCulling, NotShadowCaster, tag.clone()));
    }

    // ---------------- the sky, and the ranges beyond the sea
    let sky = ps.skies.add(SkyMat { sky: SkyU { params: Vec4::new(0.6, 4.0, 1.0, 0.82), ..default() } });
    ps.handles.sky.push(sky.clone());
    commands.spawn((
        Mesh3d(meshes.add(paint::sky::sky_mesh())),
        MeshMaterial3d(sky),
        Transform::from_scale(Vec3::splat(5200.0)),
        NotShadowCaster,
        NotShadowReceiver,
        NoFrustumCulling,
        SkyDome,
        tag.clone(),
    ));
    let ranges = ps.ranges.add(RangeMat { unused: Vec4::ZERO });
    commands.spawn((Mesh3d(meshes.add(paint::sky::ranges_mesh())), MeshMaterial3d(ranges), Transform::IDENTITY, NotShadowCaster, NoFrustumCulling, FarRanges, tag.clone()));

    // ---------------- the sun (it only gives the painted shaders their light: its shadows are laid in)
    commands.spawn((
        DirectionalLight { illuminance: 1200.0, color: Color::srgb(1.0, 0.94, 0.82), shadow_maps_enabled: false, ..default() },
        Transform::default().looking_to(-paint::sun_dir(), Vec3::Y),
        tag,
    ));
}

pub(crate) fn spawn_world(
    mut commands: Commands,
    terrain: Res<Terrain>,
    maps: Res<PaintMaps>,
    flora: Res<Flora>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut ps: PaintStores,
    server: Res<AssetServer>,
    settings: Res<Settings>,
) {
    let mut colliders = flora.colliders.clone();
    let mut crowns = props::Crowns::default();
    let mut loading = LoadingHandles::default();
    spawn_land(&mut commands, &mut meshes, &mut ps, &maps, &terrain, &flora, &settings, None, DespawnOnExit(AppState::Playing));

    // the camera must not go into a crown
    for t in &flora.trees {
        let Some(p) = flora.protos.get(&(t.kind, t.variant)) else { continue };
        let at = Vec2::new(t.pos.x, t.pos.z);
        let s = t.scale;
        let cr = p.crown_r * s;
        let (drawn_r, drawn_low) = match &p.near {
            Some((_, b)) => (Vec2::new(b.center.x, b.center.z).length() + b.half_extents.x.max(b.half_extents.z), b.center.y - b.half_extents.y),
            None => (p.crown_r, p.crown.y - p.crown_r * 0.55),
        };
        if t.kind.is_pine() {
            crowns.add_leaves(at, (cr * 0.8).max(drawn_r * s * 0.75), t.pos.y + p.height * s * 0.25);
        } else if !t.kind.is_bush() && !t.kind.is_dead() {
            crowns.add_leaves(at, (cr * 0.92).max(drawn_r * s + 0.6), t.pos.y + ((p.crown.y - p.crown_r * 0.55) * s).min(drawn_low * s - 0.5));
        }
    }

    // ---------------- the village and the farmstead
    loading.0.extend(village::spawn_village(&mut commands, &server, &terrain, &mut colliders, &mut crowns));
    spawn_pier(&mut commands, &mut meshes, &mut ps, &terrain);

    commands.insert_resource(colliders);
    commands.insert_resource(crowns);
    commands.insert_resource(loading);
    commands.insert_resource(CurrentZone::default());
}

/// The pier on the south coast: planks on posts out over the water.
fn spawn_pier(commands: &mut Commands, meshes: &mut Assets<Mesh>, ps: &mut PaintStores, terrain: &Terrain) {
    let mut mb = meshgen::MeshBuf::default();
    let plank = lin_hex(0x9a7048);
    let post = lin_hex(0x5a4030);
    let start = PIER.y - 4.0;
    let mut z = start;
    let mut i = 0;
    while z < PIER.y + 40.0 {
        let tint = if i % 3 == 0 { plank * 0.9 } else { plank };
        mb.add_solid(&meshgen::cuboid(4.4, 0.18, 0.9), Transform::from_xyz(PIER.x, 0.9, z + 0.45), tint);
        if i % 4 == 0 {
            for sx in [-2.0, 2.0] {
                let ground = terrain.height(PIER.x + sx, z).min(0.9);
                let h = 0.9 - ground + 1.5;
                mb.add_solid(&meshgen::cuboid(0.3, h, 0.3), Transform::from_xyz(PIER.x + sx, ground - 1.5 + h * 0.5, z + 0.45), post);
            }
        }
        z += 1.0;
        i += 1;
    }
    let mat = ps.solids.add(SolidMat { solid: SolidU { kind: Vec4::new(2.0, 1.0, 0.0, 0.0), moss: Vec4::ZERO } });
    commands.spawn((Mesh3d(meshes.add(mb.build())), MeshMaterial3d(mat), Transform::IDENTITY, NotShadowCaster, DespawnOnExit(AppState::Playing)));
}

fn lin4(hex: u32) -> Vec4 {
    let l = lin_hex(hex);
    Vec4::new(l.red, l.green, l.blue, 1.0)
}

fn sky_follow(cam: Query<&GlobalTransform, With<crate::player::GameCamera>>, mut sky: Query<&mut Transform, With<SkyDome>>) {
    let Ok(cam) = cam.single() else { return };
    for mut t in &mut sky {
        t.translation = cam.translation();
    }
}

fn crypt_sky(
    zone: Res<CurrentZone>,
    mut q: Query<&mut Visibility, Or<(With<SkyDome>, With<FarRanges>, With<WaterPlane>)>>,
    mut clear: ResMut<ClearColor>,
) {
    if !zone.is_changed() {
        return;
    }
    let crypt = matches!(zone.0, ZoneId::Under | ZoneId::Indoor);
    for mut v in &mut q {
        *v = if crypt { Visibility::Hidden } else { Visibility::Inherited };
    }
    clear.0 = if crypt { Color::srgb(0.02, 0.015, 0.04) } else { Color::srgb(0.72, 0.86, 1.0) };
}

/// Everyone who walks bends the grass.
fn add_pushers(mut commands: Commands, q: Query<(Entity, Option<&Transform>), (Added<crate::models::Actor>, Without<GrassPusher>)>) {
    for (e, t) in &q {
        let s = t.map(|t| t.scale.x).unwrap_or(1.0);
        commands.entity(e).insert(GrassPusher { radius: 1.1 * s.max(0.6), strength: 0.85 });
    }
}

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CurrentZone>()
            .add_systems(Startup, start_terrain_task)
            .add_systems(Update, poll_terrain_task)
            .add_systems(OnEnter(AppState::Loading), (vista::despawn_vista, spawn_world).chain())
            .add_plugins(vista::VistaPlugin)
            .add_systems(Update, (sky_follow, crypt_sky, add_pushers, stream_trees).run_if(in_state(AppState::Playing)));
    }
}

