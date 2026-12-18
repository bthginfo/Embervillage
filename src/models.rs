//! Figures in the world: KayKit glTF people and Polyfork creatures (skinned, animated), driven by [`AnimCtl`]; and
//! the tool in a figure's hand.

use crate::assets::{Anim, GameAssets, Model};
use crate::game::items::Item;
use crate::paint::{SolidMat, SolidU};
use crate::util::*;
use crate::world::meshgen::*;
use bevy::light::NotShadowCaster;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use std::time::Duration;

/// Anything that walks about (bends the grass, has a shadow).
#[derive(Component)]
pub struct Actor;

/// Animation control written by gameplay.
#[derive(Component, Default)]
pub struct AnimCtl {
    /// horizontal speed (m/s)
    pub speed: f32,
    /// a looping state that overrides walking (sitting, lying)
    pub hold: Option<Anim>,
    /// a one-shot request, consumed by the animator
    pub play: Option<Anim>,
    pub rate: f32,
}

impl AnimCtl {
    pub fn trigger(&mut self, a: Anim) {
        self.play = Some(a);
    }
}

#[derive(Component)]
pub struct GltfAnimator {
    pub model: Model,
    pub player: Option<Entity>,
    pub current: Option<Anim>,
    pub oneshot_left: f32,
}

/// Which optional parts to show (KayKit figures carry all their gear; most is hidden), and a dye.
#[derive(Component, Clone, Default)]
pub struct Look {
    pub show: Vec<&'static str>,
    pub tint: Option<Color>,
}

#[derive(Component)]
pub struct VisualRoot(pub Entity);

/// The thing held in the right hand (the tool or item in use), shown on the figure's hand slot.
#[derive(Component, Default)]
pub struct Held {
    pub item: Option<Item>,
    pub slot: Option<Entity>,
    pub shown: Option<(Item, Entity)>,
}

pub const OPTIONAL_PARTS: &[&str] = &[
    "1H_Sword_Offhand",
    "Badge_Shield",
    "Rectangle_Shield",
    "Round_Shield",
    "Spike_Shield",
    "1H_Sword",
    "2H_Sword",
    "Knight_Helmet",
    "Knight_Cape",
    "1H_Axe_Offhand",
    "Barbarian_Round_Shield",
    "1H_Axe",
    "2H_Axe",
    "Mug",
    "Barbarian_Hat",
    "Barbarian_Cape",
    "Spellbook",
    "Spellbook_open",
    "1H_Wand",
    "2H_Staff",
    "Mage_Hat",
    "Mage_Cape",
    "Knife_Offhand",
    "1H_Crossbow",
    "2H_Crossbow",
    "Knife",
    "Throwable",
    "Rogue_Cape",
];

/// The figures the player may choose from: model, name, and the parts that stay on.
pub const PLAYER_LOOKS: &[(Model, &str, &[&str])] = &[
    (Model::Rogue, "Wanderin", &[]),
    (Model::Barbarian, "Holzfäller", &["Barbarian_Hat"]),
    (Model::Mage, "Kräuterkundige", &["Mage_Hat"]),
    (Model::Knight, "Ritterin a. D.", &[]),
    (Model::RogueHooded, "Kapuzenwanderer", &[]),
];

#[derive(Resource)]
pub struct FigureAssets {
    pub blob_mesh: Handle<Mesh>,
    pub blob_mat: Handle<StandardMaterial>,
    pub tool_mat: Handle<SolidMat>,
    pub tools: HashMap<Item, Handle<Mesh>>,
}

fn setup_figure_assets(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>, mut solids: ResMut<Assets<SolidMat>>) {
    let blob_mesh = meshes.add(Circle::new(0.5).mesh().resolution(20).build().rotated_by(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)));
    let blob_mat = mats.add(StandardMaterial { base_color: Color::srgba(0.05, 0.04, 0.08, 0.32), alpha_mode: AlphaMode::Blend, unlit: true, ..default() });
    let tool_mat = solids.add(SolidMat { solid: SolidU { kind: Vec4::new(2.0, 1.0, 0.0, 0.0), moss: Vec4::ZERO } });
    let mut tools = HashMap::default();
    for it in [Item::Hoe, Item::WateringCan, Item::Axe, Item::Pickaxe, Item::Scythe, Item::Sword, Item::FishingRod] {
        tools.insert(it, meshes.add(tool_mesh(it).build()));
    }
    commands.insert_resource(FigureAssets { blob_mesh, blob_mat, tool_mat, tools });
}

/// A tool as held in the hand (the grip at the origin, the handle along +y as the KayKit hand slot holds a sword).
pub fn tool_mesh(it: Item) -> MeshBuf {
    let mut mb = MeshBuf::default();
    let wood = lin(0x9a6a3a);
    let metal = lin(0xb8bcc8);
    let dark = lin(0x5a5a64);
    let handle = |mb: &mut MeshBuf, len: f32| {
        mb.add_solid(&cyl(0.035, len, 6), Transform::from_xyz(0.0, len * 0.5 - 0.15, 0.0), wood);
    };
    match it {
        Item::Hoe => {
            handle(&mut mb, 1.1);
            mb.add_solid(&cuboid(0.05, 0.08, 0.26), Transform::from_xyz(0.0, 0.92, 0.1), dark);
            mb.add_solid(&cuboid(0.26, 0.22, 0.03), Transform::from_xyz(0.0, 0.85, 0.24), metal);
        }
        Item::Axe => {
            handle(&mut mb, 0.8);
            mb.add_solid(&cuboid(0.06, 0.24, 0.3), Transform::from_xyz(0.0, 0.58, 0.12), metal);
            mb.add_solid(&cuboid(0.07, 0.12, 0.08), Transform::from_xyz(0.0, 0.58, -0.05), dark);
        }
        Item::Pickaxe => {
            handle(&mut mb, 0.85);
            mb.add_solid(&cuboid(0.06, 0.08, 0.7), Transform::from_xyz(0.0, 0.66, 0.0).with_rotation(Quat::from_rotation_x(0.1)), metal);
            mb.add_solid(&cone(0.05, 0.14, 5), Transform::from_xyz(0.0, 0.66, 0.4).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)), metal);
            mb.add_solid(&cone(0.05, 0.14, 5), Transform::from_xyz(0.0, 0.66, -0.4).with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)), metal);
        }
        Item::Scythe => {
            handle(&mut mb, 0.45);
            for i in 0..6 {
                let a = i as f32 * 0.32;
                let p = Vec3::new(0.0, 0.3 + a.sin() * 0.22, 0.04 + (1.0 - a.cos()) * 0.3 + i as f32 * 0.03);
                mb.add_solid(&cuboid(0.02, 0.07, 0.12), Transform::from_translation(p).with_rotation(Quat::from_rotation_x(-a)), metal);
            }
        }
        Item::Sword => {
            mb.add_solid(&cyl(0.035, 0.22, 6), Transform::from_xyz(0.0, -0.02, 0.0), lin(0x5a3a22));
            mb.add_solid(&cuboid(0.06, 0.05, 0.26), Transform::from_xyz(0.0, 0.1, 0.0), lin(0xc8a050));
            mb.add_solid(&cuboid(0.025, 0.72, 0.09), Transform::from_xyz(0.0, 0.48, 0.0), lin(0xdce0ec));
        }
        Item::WateringCan => {
            mb.add_solid(&cyl(0.16, 0.3, 10), Transform::from_xyz(0.0, 0.08, 0.18), lin(0x6a9ac8));
            mb.add_solid(&cyl(0.03, 0.35, 6), Transform::from_xyz(0.0, 0.14, 0.42).with_rotation(Quat::from_rotation_x(1.0)), lin(0x5a8ab8));
            mb.add_solid(&cuboid(0.03, 0.04, 0.26), Transform::from_xyz(0.0, 0.3, 0.12), lin(0x3a6a9a));
        }
        Item::FishingRod => {
            mb.add_solid(&cyl(0.025, 1.6, 6), Transform::from_xyz(0.0, 0.65, 0.0), wood);
            mb.add_solid(&cyl(0.06, 0.08, 8), Transform::from_xyz(0.05, 0.1, 0.0).with_rotation(Quat::from_rotation_z(1.57)), dark);
        }
        _ => {}
    }
    mb
}

/// Spawn the visual for a figure as a child of `root`.
pub fn spawn_visual(commands: &mut Commands, server: &AssetServer, fa: &FigureAssets, root: Entity, model: Model, scale: f32, look: Look) {
    let (fit, lift) = model.fit();
    let vis = commands
        .spawn((
            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(model.path()))),
            Transform::from_scale(Vec3::splat(scale * fit)).with_translation(Vec3::Y * lift * scale),
            VisualRoot(root),
            look,
        ))
        .observe(on_scene_ready)
        .id();
    commands.entity(root).add_child(vis);
    commands.entity(root).insert((GltfAnimator { model, player: None, current: None, oneshot_left: 0.0 }, Actor));
    let shadow = commands
        .spawn((Mesh3d(fa.blob_mesh.clone()), MeshMaterial3d(fa.blob_mat.clone()), Transform::from_xyz(0.0, 0.06, 0.0).with_scale(Vec3::new(1.4 * scale, 1.0, 1.4 * scale)), NotShadowCaster, crate::paint::KeepStandard))
        .id();
    commands.entity(root).add_child(shadow);
}

#[derive(Resource, Default)]
pub struct TintCache(pub HashMap<(AssetId<StandardMaterial>, u64), Handle<StandardMaterial>>);

#[allow(clippy::too_many_arguments)]
fn on_scene_ready(
    ev: On<WorldInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    names: Query<&Name>,
    looks: Query<(&Look, &VisualRoot)>,
    players: Query<Entity, With<AnimationPlayer>>,
    mesh_mats: Query<&MeshMaterial3d<StandardMaterial>>,
    mut animators: Query<&mut GltfAnimator>,
    mut held: Query<&mut Held>,
    ga: Res<GameAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut cache: ResMut<TintCache>,
    mut tints: ResMut<crate::paint::TintOf>,
) {
    let vis = ev.entity;
    let Ok((look, vroot)) = looks.get(vis) else { return };
    let root = vroot.0;
    let model = animators.get(root).map(|a| a.model).ok();
    for d in children.iter_descendants(vis) {
        if let Ok(name) = names.get(d) {
            let n = name.as_str();
            if OPTIONAL_PARTS.contains(&n) && !look.show.contains(&n) {
                commands.entity(d).insert(Visibility::Hidden);
            }
            if n == "handslot.r" {
                if let Ok(mut h) = held.get_mut(root) {
                    h.slot = Some(d);
                    h.shown = None;
                }
            }
        }
        if players.get(d).is_ok() {
            if let Some(m) = model {
                if let Some(anims) = ga.anims.get(&m) {
                    commands.entity(d).insert((AnimationGraphHandle(anims.graph.clone()), AnimationTransitions::new()));
                    if let Ok(mut a) = animators.get_mut(root) {
                        a.player = Some(d);
                        a.current = None;
                    }
                }
            }
        }
        if let Some(t) = look.tint {
            if let Ok(mm) = mesh_mats.get(d) {
                let s = t.to_srgba();
                let key = ((s.red * 255.0) as u64) << 16 | ((s.green * 255.0) as u64) << 8 | (s.blue * 255.0) as u64;
                let id = mm.0.id();
                let handle = if let Some(h) = cache.0.get(&(id, key)) {
                    h.clone()
                } else if let Some(base) = materials.get(&mm.0).cloned() {
                    let h = materials.add(base);
                    if model.is_some_and(|m| m.is_creature()) {
                        if let Some(mut m) = materials.get_mut(&h) {
                            let tl = t.to_linear();
                            m.base_color = Color::LinearRgba(LinearRgba::new(tl.red * 1.7, tl.green * 1.7, tl.blue * 1.7, 1.0));
                        }
                    } else {
                        tints.0.insert(h.id(), t.to_linear());
                    }
                    cache.0.insert((id, key), h.clone());
                    h
                } else {
                    continue;
                };
                commands.entity(d).insert(MeshMaterial3d(handle));
            }
        }
    }
}

/// Put the right thing in the hand.
fn show_held(mut commands: Commands, fa: Res<FigureAssets>, mut q: Query<&mut Held>) {
    for mut h in &mut q {
        let Some(slot) = h.slot else { continue };
        let want = h.item.filter(|i| fa.tools.contains_key(i));
        if h.shown.map(|s| s.0) == want {
            continue;
        }
        if let Some((_, e)) = h.shown.take() {
            commands.entity(e).despawn();
        }
        if let Some(it) = want {
            let e = commands.spawn((Mesh3d(fa.tools[&it].clone()), MeshMaterial3d(fa.tool_mat.clone()), Transform::IDENTITY, NotShadowCaster)).id();
            commands.entity(slot).add_child(e);
            h.shown = Some((it, e));
        }
    }
}

fn drive_gltf_anims(time: Res<Time>, ga: Res<GameAssets>, mut q: Query<(&mut GltfAnimator, &mut AnimCtl)>, mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>) {
    let dt = time.delta_secs();
    for (mut an, mut ctl) in &mut q {
        let Some(pe) = an.player else { continue };
        let Ok((mut player, mut tr)) = players.get_mut(pe) else { continue };
        let Some(anims) = ga.anims.get(&an.model) else { continue };
        an.oneshot_left -= dt;
        let rate = if ctl.rate > 0.0 { ctl.rate } else { 1.0 };
        let want: (Anim, bool) = if let Some(p) = ctl.play.take() {
            (p, true)
        } else if an.oneshot_left > 0.0 {
            continue;
        } else if let Some(h) = ctl.hold {
            (h, false)
        } else if ctl.speed > 4.8 {
            (Anim::Run, false)
        } else if ctl.speed > 0.3 {
            (Anim::Walk, false)
        } else {
            (Anim::Idle, false)
        };
        let (a, oneshot) = want;
        if an.current == Some(a) && !oneshot {
            if let Some(idx) = anims.nodes.get(&a) {
                if let Some(active) = player.animation_mut(*idx) {
                    let s = match a {
                        Anim::Walk => (ctl.speed / 2.4).clamp(0.6, 1.7),
                        Anim::Run => (ctl.speed / 6.0).clamp(0.7, 1.5),
                        _ => rate,
                    };
                    active.set_speed(s);
                }
            }
            continue;
        }
        let Some(idx) = anims.nodes.get(&a).or_else(|| anims.nodes.get(&Anim::Idle)) else { continue };
        let fade = if oneshot { 80 } else { 180 };
        let active = tr.play(&mut player, *idx, Duration::from_millis(fade));
        if oneshot && !a.looping() {
            active.set_speed(rate);
            let dur = anims.durations.get(&a).copied().unwrap_or(1.0);
            an.oneshot_left = (dur / rate - 0.12).max(0.2);
        } else {
            active.repeat();
        }
        an.current = Some(a);
    }
}

pub struct ModelsPlugin;

impl Plugin for ModelsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TintCache>()
            .add_systems(Startup, setup_figure_assets.after(crate::paint::setup_dyn_tex))
            .add_systems(Update, (drive_gltf_anims, show_held));
    }
}

#[allow(dead_code)]
fn _unused(_: &Rng) {}
