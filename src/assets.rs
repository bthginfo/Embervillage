//! Asset loading: fonts, the figures' glTFs and their animation graphs. The boot screen waits here.

use crate::states::AppState;
use bevy::asset::UntypedAssetId;
use bevy::gltf::Gltf;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Anim {
    Idle,
    Walk,
    Run,
    /// an overhead blow: hoe, axe, pickaxe
    Chop,
    /// a sideways sweep: sickle, sword
    Slice,
    /// the sword's thrust
    Stab,
    /// reaching down: picking up, planting, harvesting
    Interact,
    /// pouring, eating, using a thing
    Use,
    Cheer,
    Hit,
    Death,
    Sit,
    /// lying down to sleep / getting up
    Lie,
    Wave,
}

impl Anim {
    pub const ALL: [Anim; 14] = [
        Anim::Idle,
        Anim::Walk,
        Anim::Run,
        Anim::Chop,
        Anim::Slice,
        Anim::Stab,
        Anim::Interact,
        Anim::Use,
        Anim::Cheer,
        Anim::Hit,
        Anim::Death,
        Anim::Sit,
        Anim::Lie,
        Anim::Wave,
    ];
    /// Candidate clip names in priority order (KayKit adventurers, then Polyfork creatures).
    pub fn clips(self) -> &'static [&'static str] {
        match self {
            Anim::Idle => &["Idle", "Idle_A", "idle"],
            Anim::Walk => &["Walking_A", "Walk", "walk", "Crawl"],
            Anim::Run => &["Running_A", "Run", "run", "Walk"],
            Anim::Chop => &["1H_Melee_Attack_Chop", "Attack"],
            Anim::Slice => &["1H_Melee_Attack_Slice_Horizontal", "Attack"],
            Anim::Stab => &["1H_Melee_Attack_Stab", "Attack"],
            Anim::Interact => &["Interact", "PickUp", "Eat"],
            Anim::Use => &["Use_Item", "Interact"],
            Anim::Cheer => &["Cheer", "Jump"],
            Anim::Hit => &["Hit_A", "Hit", "Damage"],
            Anim::Death => &["Death_A", "Death"],
            Anim::Sit => &["Sit_Chair_Idle", "Sit_Floor_Idle", "Sit"],
            Anim::Lie => &["Lie_Idle", "Lie_Pose", "Death_A_Pose"],
            Anim::Wave => &["Cheer", "Interact"],
        }
    }
    pub fn looping(self) -> bool {
        matches!(self, Anim::Idle | Anim::Walk | Anim::Run | Anim::Sit | Anim::Lie)
    }
}

/// The figures and creatures, each a glTF with its own clips.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Model {
    Knight,
    Mage,
    Rogue,
    RogueHooded,
    Barbarian,
    SkeletonWarrior,
    SkeletonMinion,
    Sheep,
    Horse,
    Deer,
    Fox,
    Crow,
    Owl,
    Bat,
    Toad,
    Spider,
    Slug,
    Boar,
    Wolf,
    Beetle,
    Firefly,
    Chicken,
    Cow,
}

impl Model {
    pub const ALL: [Model; 23] = [
        Model::Knight,
        Model::Mage,
        Model::Rogue,
        Model::RogueHooded,
        Model::Barbarian,
        Model::SkeletonWarrior,
        Model::SkeletonMinion,
        Model::Sheep,
        Model::Horse,
        Model::Deer,
        Model::Fox,
        Model::Crow,
        Model::Owl,
        Model::Bat,
        Model::Toad,
        Model::Spider,
        Model::Slug,
        Model::Boar,
        Model::Wolf,
        Model::Beetle,
        Model::Firefly,
        Model::Chicken,
        Model::Cow,
    ];
    pub fn path(self) -> &'static str {
        match self {
            Model::Knight => "models/chars/Knight.glb",
            Model::Mage => "models/chars/Mage.glb",
            Model::Rogue => "models/chars/Rogue.glb",
            Model::RogueHooded => "models/chars/Rogue_Hooded.glb",
            Model::Barbarian => "models/chars/Barbarian.glb",
            Model::SkeletonWarrior => "models/chars/Skeleton_Warrior.glb",
            Model::SkeletonMinion => "models/chars/Skeleton_Minion.glb",
            Model::Sheep => "models/creatures/sheep.glb",
            Model::Horse => "models/creatures/horse.glb",
            Model::Deer => "models/creatures/deer.glb",
            Model::Fox => "models/creatures/fox.glb",
            Model::Crow => "models/creatures/crow.glb",
            Model::Owl => "models/creatures/owl.glb",
            Model::Bat => "models/creatures/bat.glb",
            Model::Toad => "models/creatures/toad.glb",
            Model::Spider => "models/creatures/spider.glb",
            Model::Slug => "models/creatures/slug.glb",
            Model::Boar => "models/creatures/boar.glb",
            Model::Wolf => "models/creatures/wolf.glb",
            Model::Beetle => "models/creatures/beetle.glb",
            Model::Firefly => "models/creatures/firefly.glb",
            Model::Chicken => "models/farm/chicken.glb",
            Model::Cow => "models/farm/cow.glb",
        }
    }
    pub fn is_creature(self) -> bool {
        !matches!(self, Model::Knight | Model::Mage | Model::Rogue | Model::RogueHooded | Model::Barbarian | Model::SkeletonWarrior | Model::SkeletonMinion)
    }
    /// The scale that brings it to its size in the world, and how high it floats (flyers).
    pub fn fit(self) -> (f32, f32) {
        match self {
            Model::Horse => (0.85, 0.0),
            Model::Boar => (0.8, 0.0),
            Model::Wolf => (1.0, 0.0),
            Model::Spider => (4.2, 0.0),
            Model::Sheep => (0.9, 0.0),
            Model::Toad => (4.5, 0.0),
            Model::Bat => (2.4, 1.3),
            Model::Crow => (2.4, 1.7),
            Model::Owl => (2.8, 1.6),
            Model::Beetle => (0.42, 0.0),
            Model::Slug => (0.36, 0.0),
            Model::Firefly => (0.75, 1.4),
            Model::Fox => (1.25, 0.0),
            Model::Deer => (0.85, 0.0),
            Model::Chicken => (0.8, 0.0),
            Model::Cow => (1.0, 0.0),
            _ => (0.78, 0.0),
        }
    }
}

pub struct ModelAnims {
    pub graph: Handle<AnimationGraph>,
    pub nodes: HashMap<Anim, AnimationNodeIndex>,
    pub durations: HashMap<Anim, f32>,
}

#[derive(Resource, Default)]
pub struct GameAssets {
    pub font_title: Handle<Font>,
    pub font_body: Handle<Font>,
    pub font_ui: Handle<Font>,
    pub font_bold: Handle<Font>,
    pub gltfs: HashMap<Model, Handle<Gltf>>,
    pub anims: HashMap<Model, ModelAnims>,
    pub pending: Vec<UntypedAssetId>,
}

fn start_loading(mut ga: ResMut<GameAssets>, server: Res<AssetServer>) {
    ga.font_title = server.load("fonts/Cinzel.ttf");
    ga.font_body = server.load("fonts/Alegreya.ttf");
    ga.font_ui = server.load("fonts/AlegreyaSans-Medium.ttf");
    ga.font_bold = server.load("fonts/AlegreyaSans-Bold.ttf");
    let fonts = [ga.font_title.id().untyped(), ga.font_body.id().untyped(), ga.font_ui.id().untyped(), ga.font_bold.id().untyped()];
    ga.pending.extend(fonts);
    for m in Model::ALL {
        let h: Handle<Gltf> = server.load(m.path());
        ga.pending.push(h.id().untyped());
        ga.gltfs.insert(m, h);
    }
}

fn build_anim_graphs(mut ga: ResMut<GameAssets>, gltfs: Res<Assets<Gltf>>, clips: Res<Assets<AnimationClip>>, mut graphs: ResMut<Assets<AnimationGraph>>) {
    let models: Vec<Model> = ga.gltfs.keys().copied().filter(|m| !ga.anims.contains_key(m)).collect();
    for m in models {
        let Some(g) = ga.gltfs.get(&m).and_then(|h| gltfs.get(h)) else { continue };
        let mut graph = AnimationGraph::new();
        let mut nodes = HashMap::default();
        let mut durations = HashMap::default();
        for a in Anim::ALL {
            // (a bat is always on the wing)
            let fly: &[&str] = &["Fly", "Flying"];
            let names = if matches!(m, Model::Bat | Model::Crow | Model::Owl | Model::Firefly) && matches!(a, Anim::Idle | Anim::Walk | Anim::Run) { fly } else { a.clips() };
            for name in names.iter().chain(a.clips()) {
                if let Some(clip) = g.named_animations.get(*name) {
                    let idx = graph.add_clip(clip.clone(), 1.0, graph.root);
                    nodes.insert(a, idx);
                    if let Some(c) = clips.get(clip) {
                        durations.insert(a, c.duration());
                    }
                    break;
                }
            }
        }
        let graph = graphs.add(graph);
        ga.anims.insert(m, ModelAnims { graph, nodes, durations });
    }
}

fn check_boot_done(ga: Res<GameAssets>, server: Res<AssetServer>, mut next: ResMut<NextState<AppState>>, terrain: Option<Res<crate::world::terrain::Terrain>>) {
    let loaded = ga.pending.iter().all(|id| server.is_loaded_with_dependencies(*id));
    let anims_ready = ga.anims.len() == Model::ALL.len();
    if loaded && anims_ready && terrain.is_some() {
        next.set(AppState::Title);
    }
}

pub struct AssetsPlugin;

impl Plugin for AssetsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameAssets>()
            .add_systems(Startup, start_loading)
            .add_systems(Update, (build_anim_graphs, check_boot_done).run_if(in_state(AppState::Boot)));
    }
}
