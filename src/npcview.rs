//! The people of Glimmbach in the world: each walks to where their day's plan puts them (work, the square, the
//! tavern, the pier ...), turns to the player, and wears a name over the head when the player is near. And the
//! notice board on the square.

use crate::assets::Model;
use crate::game::village::{Npc, Spot};
use crate::game::{Cmd, Game};
use crate::models::{spawn_visual, AnimCtl, FigureAssets, Look};
use crate::player::{GameCamera, Player};
use crate::session::PlayerCommand;
use crate::states::{sim_running, AppState};
use crate::ui::theme::*;
use crate::util::*;
use crate::world::layout::*;
use crate::world::terrain::{ground_height, Terrain};
use crate::world::village::{building, BuildingId};
use bevy::prelude::*;

#[derive(Component)]
pub struct Villager {
    pub npc: Npc,
    /// where they are going
    pub goal: Vec2,
    pub out: bool,
}

#[derive(Component)]
struct NameTag(Npc);

/// The notice board's place on the square.
pub const BOARD_POS: Vec2 = Vec2::new(SQUARE.x, SQUARE.y - 14.0);

/// Who someone looks like: figure, parts worn, a dye, a size.
fn look_of(n: Npc) -> (Model, &'static [&'static str], Option<Color>, f32) {
    match n {
        Npc::Hanne => (Model::Rogue, &["Mug"], Some(Color::srgb(0.95, 0.75, 0.7)), 0.97),
        Npc::Bruno => (Model::Barbarian, &["Barbarian_Hat"], Some(Color::srgb(0.8, 0.7, 0.62)), 1.08),
        Npc::Greta => (Model::Knight, &[], Some(Color::srgb(0.95, 0.85, 0.6)), 1.0),
        Npc::Ole => (Model::Barbarian, &["Mug"], Some(Color::srgb(0.85, 0.95, 0.8)), 1.04),
        Npc::Marta => (Model::RogueHooded, &[], Some(Color::srgb(0.75, 0.9, 0.7)), 0.98),
        Npc::Albrecht => (Model::Mage, &["Mage_Hat"], Some(Color::srgb(0.85, 0.8, 1.0)), 1.02),
        Npc::Lina => (Model::Rogue, &[], Some(Color::srgb(0.8, 0.88, 1.0)), 0.8),
        Npc::Kuno => (Model::Knight, &[], Some(Color::srgb(0.7, 0.8, 0.9)), 1.0),
        Npc::Selma => (Model::Mage, &["2H_Staff"], Some(Color::srgb(0.8, 1.0, 0.82)), 0.96),
    }
}

fn work_building(n: Npc) -> BuildingId {
    match n {
        Npc::Hanne => BuildingId::Store,
        Npc::Bruno => BuildingId::Smithy,
        Npc::Greta => BuildingId::Carpenter,
        Npc::Ole => BuildingId::Tavern,
        Npc::Marta => BuildingId::Ranch,
        Npc::Albrecht => BuildingId::Hall,
        Npc::Lina => BuildingId::Home(1),
        Npc::Kuno => BuildingId::Home(2),
        Npc::Selma => BuildingId::Home(3),
    }
}

fn home_building(n: Npc) -> BuildingId {
    match n {
        Npc::Hanne => BuildingId::Home(0),
        Npc::Bruno => BuildingId::Home(4),
        Npc::Greta => BuildingId::Home(5),
        Npc::Ole => BuildingId::Tavern,
        Npc::Marta => BuildingId::Ranch,
        Npc::Albrecht => BuildingId::Hall,
        other => work_building(other),
    }
}

/// Places outside the village worked out once from the island.
#[derive(Resource)]
pub struct Outskirts {
    pub forest: Vec2,
    pub lake: Vec2,
    pub pier: Vec2,
}

fn find_outskirts(terrain: &Terrain) -> Outskirts {
    // (walk from the square toward a place until the land there is of its kind and one can stand)
    let walk_to = |to: Vec2, want: ZoneId| {
        let from = SQUARE;
        let mut last = from + (to - from) * 0.5;
        for i in 1..200 {
            let p = from + (to - from) * (i as f32 / 200.0);
            if terrain.walkable(p.x, p.y) {
                last = p;
                if terrain.zone(p.x, p.y) == want && p.distance(from) > 40.0 {
                    return p;
                }
            }
        }
        last
    };
    let forest = walk_to(Vec2::new(-560.0, -260.0), ZoneId::Forest);
    let lake = {
        // (the shore nearest the village)
        let d = (SQUARE - LAKE.0).normalize();
        let mut p = LAKE.0 + d * LAKE.1;
        for _ in 0..60 {
            if terrain.walkable(p.x, p.y) && terrain.height(p.x, p.y) > WATER_Y + 0.3 {
                break;
            }
            p += d * 1.5;
        }
        p + d * 2.0
    };
    let pier = {
        let d = (SQUARE - PIER).normalize();
        let mut p = PIER;
        for _ in 0..60 {
            if terrain.walkable(p.x, p.y) {
                break;
            }
            p += d * 1.5;
        }
        p
    };
    Outskirts { forest, lake, pier }
}

/// Where this spot is in the world for this person (each has their own place there).
pub fn spot_pos(n: Npc, s: Spot, out: &Outskirts) -> Vec2 {
    let i = n as usize as f32;
    let jitter = Vec2::from_angle(i * 2.39) * 1.6;
    match s {
        Spot::Work => building(work_building(n)).door() + jitter * 0.6,
        Spot::Home | Spot::Asleep => building(home_building(n)).door(),
        Spot::Square => SQUARE + Vec2::from_angle(i * 0.7 + 0.4) * (5.5 + (i * 1.3) % 4.0),
        Spot::Tavern => building(BuildingId::Tavern).door() + Vec2::from_angle(i * 1.1) * 3.0,
        Spot::Pier => out.pier + jitter,
        Spot::Lake => out.lake + jitter * 1.5,
        Spot::Forest => out.forest + jitter,
    }
}

fn spawn_villagers(mut commands: Commands, server: Res<AssetServer>, fa: Res<FigureAssets>, terrain: Res<Terrain>, game: Res<Game>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let out = find_outskirts(&terrain);
    for n in Npc::ALL {
        let s = game.npc_spot(n);
        let p = spot_pos(n, s, &out);
        let (model, parts, tint, scale) = look_of(n);
        let root = commands
            .spawn((
                Transform::from_xyz(p.x, ground_height(&terrain, p.x, p.y), p.y),
                if s.outside() && s != Spot::Home { Visibility::Inherited } else { Visibility::Hidden },
                Villager { npc: n, goal: p, out: s.outside() && s != Spot::Home },
                AnimCtl::default(),
                DespawnOnExit(AppState::Playing),
            ))
            .id();
        spawn_visual(&mut commands, &server, &fa, root, model, scale, Look { show: parts.to_vec(), tint });
    }
    commands.insert_resource(out);
    // the notice board: two posts, a roof, a board with papers
    let mut mb = crate::world::meshgen::MeshBuf::default();
    use crate::world::meshgen::{cuboid, lin};
    for x in [-0.9, 0.9] {
        mb.add_solid(&cuboid(0.16, 2.2, 0.16), Transform::from_xyz(x, 1.1, 0.0), lin(0x6b4428));
    }
    mb.add_solid(&cuboid(2.1, 1.2, 0.1), Transform::from_xyz(0.0, 1.45, 0.0), lin(0x8a5a32));
    mb.add_solid(&cuboid(2.4, 0.1, 0.6), Transform::from_xyz(0.0, 2.25, 0.0).with_rotation(Quat::from_rotation_x(0.2)), lin(0x5a3a24));
    for (k, (x, y)) in [(-0.55, 1.6), (0.1, 1.5), (0.6, 1.65), (-0.2, 1.2)].iter().enumerate() {
        mb.add_solid(&cuboid(0.42, 0.5, 0.02), Transform::from_xyz(*x, *y, 0.07).with_rotation(Quat::from_rotation_z((k as f32 - 1.5) * 0.06)), lin(0xf0e6cc));
    }
    let h = terrain.height(BOARD_POS.x, BOARD_POS.y);
    commands.spawn((
        Mesh3d(meshes.add(mb.build())),
        MeshMaterial3d(mats.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 0.9, ..default() })),
        Transform::from_xyz(BOARD_POS.x, h, BOARD_POS.y),
        DespawnOnExit(AppState::Playing),
    ));
}

const WALK: f32 = 2.3;

/// Everyone goes where their plan says; far from the player they are simply there.
fn walk_villagers(time: Res<Time>, game: Res<Game>, terrain: Res<Terrain>, out: Option<Res<Outskirts>>, player: Query<&Transform, (With<Player>, Without<Villager>)>, mut q: Query<(&mut Transform, &mut Villager, &mut AnimCtl, &mut Visibility)>) {
    let Some(out) = out else { return };
    let dt = time.delta_secs().min(0.05);
    let pp = player.single().map(|t| flat(t.translation)).unwrap_or(Vec2::ZERO);
    for (mut tf, mut v, mut anim, mut vis) in &mut q {
        let s = game.npc_spot(v.npc);
        v.goal = spot_pos(v.npc, s, &out);
        let want_out = s.outside() && s != Spot::Home;
        let p = flat(tf.translation);
        let near_player = p.distance(pp) < 90.0 || v.goal.distance(pp) < 90.0;
        let d = v.goal - p;
        let mut np = p;
        if d.length() > 0.3 {
            if !near_player || d.length() > 160.0 {
                np = v.goal;
            } else {
                np = p + d.normalize() * (WALK * dt).min(d.length());
            }
        }
        // (they stop for the player standing in their way)
        if np.distance(pp) < 0.9 && np != v.goal {
            np = p;
        }
        let moving = np.distance(p) > 1e-3;
        anim.speed = if moving { WALK } else { 0.0 };
        let face = if pp.distance(np) < 3.2 { pp - np } else if moving { np - p } else { Vec2::ZERO };
        if face.length() > 1e-3 {
            let want = Quat::from_rotation_y(face.x.atan2(face.y));
            tf.rotation = tf.rotation.slerp(want, (dt * 8.0).min(1.0));
        }
        tf.translation = Vec3::new(np.x, ground_height(&terrain, np.x, np.y), np.y);
        // (they go in when they reach their door)
        let shown = want_out || np.distance(v.goal) > 0.5;
        v.out = shown;
        let new = if shown { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != new {
            *vis = new;
        }
    }
}

/// Who is near enough to talk to, the notice board, the village.
#[allow(clippy::too_many_arguments)]
fn reach_villagers(game: Res<Game>, door: Option<Res<crate::below::MineDoor>>, mut reach: ResMut<crate::player::Reach>, player: Query<(&Transform, &crate::player::Mover), With<Player>>, q: Query<(&Transform, &Villager)>, mut cmds: MessageWriter<PlayerCommand>) {
    let Ok((ptf, mv)) = player.single() else { return };
    let p = flat(ptf.translation);
    let f = mv.facing.normalize_or_zero();
    let mut best: Option<(Npc, f32)> = None;
    for (tf, v) in &q {
        if !v.out {
            continue;
        }
        let d = flat(tf.translation) - p;
        let l = d.length();
        if l < 2.6 && (l < 1.0 || d.normalize().dot(f) > 0.0) && best.is_none_or(|(_, b)| l < b) {
            best = Some((v.npc, l));
        }
    }
    reach.npc = best.map(|b| b.0);
    reach.board = p.distance(BOARD_POS) < 2.6;
    reach.mine_door = door.is_some_and(|d| p.distance(d.0) < 3.0);
    if !game.stats.visited_village && p.distance(VILLAGE) < VILLAGE_R * 0.7 {
        cmds.write(PlayerCommand(Cmd::Visit));
    }
}

/// Names over the heads of people near the player (with a mark when they have something for the player).
#[allow(clippy::too_many_arguments)]
fn name_tags(
    mut commands: Commands,
    ga: Res<crate::assets::GameAssets>,
    game: Res<Game>,
    cam: Query<(&Camera, &GlobalTransform), With<GameCamera>>,
    player: Query<&Transform, With<Player>>,
    q: Query<(&Transform, &Villager)>,
    mut tags: Query<(Entity, &NameTag, &mut Node, &mut Text, &mut TextColor)>,
    play: Option<Res<State<crate::states::PlayState>>>,
    (ui_scale, window): (Res<UiScale>, Query<&Window, With<bevy::window::PrimaryWindow>>),
) {
    let Ok((camera, ctf)) = cam.single() else { return };
    // (from the camera's picture to UI units: the picture may be drawn smaller, and the UI is scaled)
    let Ok(win) = window.single() else { return };
    let view = camera.logical_viewport_size().unwrap_or(win.size()).max(Vec2::ONE);
    let to_ui = win.size() / view / ui_scale.0.max(0.01);
    let Ok(ptf) = player.single() else { return };
    let in_world = play.is_some_and(|s| *s.get() == crate::states::PlayState::World);
    let p = flat(ptf.translation);
    for (tf, v) in &q {
        let near = in_world && v.out && flat(tf.translation).distance(p) < 16.0;
        let pos = near.then(|| camera.world_to_viewport(ctf, tf.translation + Vec3::Y * 2.3).ok()).flatten().map(|sp| sp * to_ui);
        let existing = tags.iter_mut().find(|t| t.1 .0 == v.npc);
        // (who is out of sight needs no words worked out)
        if pos.is_none() {
            if let Some((_, _, mut node, _, _)) = existing
                && node.display != Display::None
            {
                node.display = Display::None;
            }
            continue;
        }
        let b = game.bond(v.npc);
        let fest = game.festival_now().filter(|f| {
            use crate::game::festival::Festival;
            *f == Festival::Market || !game.joined_festival()
        });
        let fest_host = fest.is_some_and(|f| v.npc == if f == crate::game::festival::Festival::Lights { game.wichtel() } else { f.host() });
        let mark = if fest_host {
            " (Fest)"
        } else if game.can_hand_in(v.npc) {
            " !"
        } else if !b.met {
            " ?"
        } else if game.favors_open().iter().any(|i| crate::game::friends::FAVORS[*i].giver == v.npc) {
            " (Bitte)"
        } else {
            ""
        };
        let label = format!("{}{}", v.npc.name(), mark);
        match (existing, pos) {
            (Some((_, _, mut node, mut text, mut col)), Some(sp)) => {
                let (l, tp) = (px((sp.x - 60.0).round()), px((sp.y - 12.0).round()));
                if node.left != l || node.top != tp || node.display != Display::Flex {
                    node.left = l;
                    node.top = tp;
                    node.display = Display::Flex;
                }
                if text.0 != label {
                    text.0 = label;
                }
                let c = if mark.is_empty() {
                    CREAM
                } else if mark == " (Bitte)" {
                    Color::srgb(1.0, 0.68, 0.75)
                } else if mark == " (Fest)" {
                    Color::srgb(1.0, 0.82, 0.45)
                } else {
                    HONEY_HI
                };
                if col.0 != c {
                    col.0 = c;
                }
            }
            (Some((_, _, mut node, _, _)), None) => {
                if node.display != Display::None {
                    node.display = Display::None;
                }
            }
            (None, Some(sp)) => {
                commands.spawn((
                    Node { position_type: PositionType::Absolute, left: px(sp.x - 60.0), top: px(sp.y - 12.0), width: px(120), justify_content: JustifyContent::Center, ..default() },
                    Text::new(label),
                    // (centred over the head)
                    TextLayout::justify(Justify::Center),
                    font(&ga, FontKind::Bold, 15.0),
                    TextColor(CREAM),
                    over_world(),
                    NameTag(v.npc),
                    GlobalZIndex(5),
                    Pickable::IGNORE,
                    DespawnOnExit(AppState::Playing),
                ));
            }
            (None, None) => {}
        }
    }
}

pub struct NpcViewPlugin;

impl Plugin for NpcViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn_villagers.after(crate::player::spawn_player))
            .add_systems(Update, (walk_villagers.run_if(sim_running), reach_villagers).chain().run_if(in_state(AppState::Playing)).before(crate::player::PlayerSet))
            .add_systems(PostUpdate, name_tags.after(bevy::transform::TransformSystems::Propagate).run_if(in_state(AppState::Playing)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_has_a_look_and_a_door() {
        for n in Npc::ALL {
            let _ = look_of(n);
            let w = building(work_building(n)).door();
            let h = building(home_building(n)).door();
            assert!(w.distance(VILLAGE) < VILLAGE_R + 20.0, "{n:?}");
            assert!(h.distance(VILLAGE) < VILLAGE_R + 20.0, "{n:?}");
        }
    }
}
