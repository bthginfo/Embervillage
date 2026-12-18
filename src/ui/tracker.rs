//! The next thing to do, always in sight: a little board at the top left with the chapter, the goal, how it is done,
//! how far it is, and an arrow with the distance to where it is done. In the world a golden mark floats over places.

use super::hud::HudPart;
use super::theme::*;
use crate::assets::GameAssets;
use crate::game::story::{Objective, Target};
use crate::game::Game;
use crate::input::{Controls, Device};
use crate::npcview::{Outskirts, Villager};
use crate::player::Player;
use crate::states::AppState;
use crate::world::layout::*;
use crate::world::terrain::Terrain;
use bevy::prelude::*;

#[derive(Component)]
struct Board;
#[derive(Component)]
struct ChapterText;
#[derive(Component)]
struct TitleText;
#[derive(Component)]
struct HowText;
#[derive(Component)]
struct BarBox;
#[derive(Component)]
struct BarFill;
#[derive(Component)]
struct BarText;
#[derive(Component)]
struct WayRow;
#[derive(Component)]
struct Arrow;
#[derive(Component)]
struct WayText;
/// The mark floating over the place to go to.
#[derive(Component)]
struct Mark;

/// The goal as it was last shown (to flash the board when it changes), and where it leads.
#[derive(Resource, Default)]
struct Shown {
    obj: Option<Objective>,
    /// worked out once (the game has not changed since)
    fresh: bool,
    flash: f32,
    at: Option<Vec2>,
}

fn spawn(mut commands: Commands, ga: Res<GameAssets>, (mut icons, mut images): (ResMut<crate::ui::icons::Icons>, ResMut<Assets<Image>>), mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>, mut shown: ResMut<Shown>) {
    *shown = Shown::default();
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(12),
                top: px(12),
                width: px(292),
                flex_direction: FlexDirection::Column,
                row_gap: px(3),
                padding: UiRect::axes(px(14), px(10)),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(14)),
                ..default()
            },
            BackgroundColor(WOOD),
            BorderColor::all(HONEY.with_alpha(0.8)),
            BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.4), px(0), px(3), px(0), px(8)),
            UiTransform::default(),
            Pickable::IGNORE,
            HudPart,
            Board,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|p| {
            p.spawn((text(&ga, "", FontKind::Bold, 12.5, HONEY), ChapterText));
            p.spawn((text(&ga, "", FontKind::Bold, 19.0, CREAM), TitleText));
            p.spawn((text(&ga, "", FontKind::Ui, 15.0, CREAM_DIM), HowText));
            p.spawn((Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(8), margin: UiRect::top(px(3)), ..default() }, BarBox)).with_children(|r| {
                r.spawn((Node { flex_grow: 1.0, height: px(10), padding: UiRect::all(px(2)), border_radius: BorderRadius::all(px(5)), ..default() }, BackgroundColor(WOOD_DEEP))).with_children(|b| {
                    b.spawn((Node { width: percent(0), height: percent(100), border_radius: BorderRadius::all(px(3)), ..default() }, BackgroundColor(LEAF), BarFill));
                });
                r.spawn((text(&ga, "", FontKind::Bold, 14.0, CREAM), BarText));
            });
            p.spawn((Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(8), margin: UiRect::top(px(2)), ..default() }, WayRow)).with_children(|r| {
                r.spawn((
                    Node { width: px(26), height: px(26), border_radius: BorderRadius::MAX, justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                    BackgroundColor(HONEY),
                    UiTransform::default(),
                    Arrow,
                ))
                .with_children(|a| {
                    a.spawn((ImageNode::new(icons.sign(&mut images, crate::ui::icons::Sign::Arrow)), Node { width: px(20), height: px(20), ..default() }));
                });
                r.spawn((text(&ga, "", FontKind::Bold, 14.0, HONEY_HI), WayText));
            });
        });
    // (the mark in the world: a golden gem, turning)
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(0.55).mesh().ico(0).unwrap())),
        MeshMaterial3d(mats.add(StandardMaterial { base_color: Color::srgb(1.0, 0.8, 0.3), emissive: LinearRgba::rgb(2.4, 1.5, 0.3), unlit: true, ..default() })),
        Transform::from_scale(Vec3::new(0.8, 1.3, 0.8)),
        Visibility::Hidden,
        Mark,
        DespawnOnExit(AppState::Playing),
    ));
}

/// Where a goal is done, in the world (None: nowhere in particular, or not on the island's ground just now).
fn place(game: &Game, t: Target, out: Option<&Outskirts>, door: Option<&crate::below::MineDoor>, people: &Query<(&Transform, &Villager), Without<Player>>) -> Option<Vec2> {
    if game.mine.floor > 0 || game.inside {
        return None;
    }
    match t {
        Target::None => None,
        Target::Field => Some(HOUSE_DOOR + Vec2::new(0.0, 9.0)),
        Target::Bed => Some(HOUSE_DOOR),
        Target::Bin => Some(SHIP_BIN),
        Target::Village => Some(SQUARE),
        Target::Board => Some(crate::npcview::BOARD_POS),
        Target::Mine => Some(door.map_or(gate(GateId::Mine).pos, |d| d.0)),
        Target::Lighthouse => Some(LIGHTHOUSE + Vec2::new(0.0, -5.0)),
        Target::Person(n) => people.iter().find(|(_, v)| v.npc == n && v.out).map(|(tf, _)| Vec2::new(tf.translation.x, tf.translation.z)).or_else(|| out.map(|o| crate::npcview::spot_pos(n, game.npc_spot(n), o))),
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update(
    time: Res<Time<Real>>,
    game: Res<Game>,
    controls: Res<Controls>,
    mut shown: ResMut<Shown>,
    (out, door, terrain, play): (Option<Res<Outskirts>>, Option<Res<crate::below::MineDoor>>, Res<Terrain>, Option<Res<State<crate::states::PlayState>>>),
    people: Query<(&Transform, &Villager), Without<Player>>,
    player: Query<&Transform, With<Player>>,
    cam: Query<&Transform, (With<Camera3d>, Without<Player>, Without<Villager>, Without<Mark>)>,
    mut board: Query<(&mut Node, &mut UiTransform, &mut BorderColor), (With<Board>, Without<Arrow>, Without<BarFill>, Without<BarBox>, Without<WayRow>)>,
    mut texts: ParamSet<(
        Query<&mut Text, With<ChapterText>>,
        Query<&mut Text, With<TitleText>>,
        Query<&mut Text, With<HowText>>,
        Query<&mut Text, With<BarText>>,
        Query<&mut Text, With<WayText>>,
    )>,
    mut rows: ParamSet<(Query<&mut Node, (With<BarBox>, Without<Board>)>, Query<&mut Node, (With<WayRow>, Without<Board>)>, Query<&mut Node, (With<BarFill>, Without<Board>)>)>,
    mut arrow: Query<&mut UiTransform, (With<Arrow>, Without<Board>)>,
    mut mark: Query<(&mut Transform, &mut Visibility), (With<Mark>, Without<Player>, Without<Villager>, Without<Camera3d>)>,
) {
    let set = |t: &mut Text, s: &str| {
        if t.0 != s {
            t.0 = s.to_string();
        }
    };
    // (the goal is worked out anew only when something happened in the game)
    let obj = if game.is_changed() || !shown.fresh { game.objective() } else { shown.obj.clone() };
    shown.fresh = true;
    let touch = controls.device == Device::Touch || crate::platform::is_phone();
    if obj != shown.obj {
        // (a new goal, not just a step further: the board calls for a look)
        if obj.as_ref().map(|o| &o.title) != shown.obj.as_ref().map(|o| &o.title) {
            shown.flash = 1.0;
        }
        shown.obj = obj.clone();
        for mut t in &mut texts.p0() {
            set(&mut t, &obj.as_ref().map(|o| o.chapter.to_uppercase()).unwrap_or_default());
        }
        for mut t in &mut texts.p1() {
            set(&mut t, obj.as_ref().map_or("", |o| o.title.as_str()));
        }
        for mut t in &mut texts.p2() {
            set(&mut t, obj.as_ref().map_or("", |o| o.how.as_str()));
        }
        let prog = obj.as_ref().and_then(|o| o.progress);
        for mut n in &mut rows.p0() {
            n.display = if prog.is_some() { Display::Flex } else { Display::None };
        }
        if let Some((a, b)) = prog {
            for mut n in &mut rows.p2() {
                n.width = percent(a.min(b) as f32 / b.max(1) as f32 * 100.0);
            }
            for mut t in &mut texts.p3() {
                // (large sums as the purse shows them)
                set(&mut t, &if b >= 1000 { format!("{} / {}", super::money(a.min(b)), super::money(b)) } else { format!("{} / {}", a.min(b), b) });
            }
        }
    }
    shown.flash = (shown.flash - time.delta_secs() / 1.6).max(0.0);
    for (mut n, mut tf, mut rim) in &mut board {
        let d = if obj.is_some() { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
        // (under the backpack's button on a touch screen)
        let top = px(if touch { 66 } else { 12 });
        if n.top != top {
            n.top = top;
        }
        let k = shown.flash;
        let sc = Vec2::splat(1.0 + 0.06 * (k * std::f32::consts::PI).sin());
        if tf.scale != sc {
            tf.scale = sc;
            *rim = BorderColor::all(HONEY.mix(&HONEY_HI, k).with_alpha(0.8 + 0.2 * k));
        }
    }
    // ---- the way there
    let at = obj.as_ref().and_then(|o| place(&game, o.target, out.as_deref(), door.as_deref(), &people));
    shown.at = at;
    let me = player.single().ok().map(|t| Vec2::new(t.translation.x, t.translation.z));
    let way = at.zip(me).map(|(a, m)| a - m).filter(|d| d.length() > 6.0);
    for mut n in &mut rows.p1() {
        let d = if way.is_some() { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
    }
    if let Some(d) = way {
        let m = d.length();
        let s = if m >= 1000.0 { format!("{:.1} km", m / 1000.0).replace('.', ",") } else { format!("{:.0} m", (m / 5.0).round() * 5.0) };
        for mut t in &mut texts.p4() {
            set(&mut t, &s);
        }
        if let Ok(c) = cam.single() {
            // (the arrow points as the screen lies: up is where the camera looks)
            let f = c.forward();
            let f = Vec2::new(f.x, f.z).normalize_or_zero();
            let right = Vec2::new(-f.y, f.x);
            let ang = d.dot(right).atan2(d.dot(f));
            for mut tf in &mut arrow {
                tf.rotation = Rot2::radians(ang);
            }
        }
    }
    // ---- the mark over the place (not over people: they carry their own; not over the field at your feet)
    let place_mark = at.filter(|_| obj.as_ref().is_some_and(|o| !matches!(o.target, Target::Person(_) | Target::Village | Target::Field)));
    for (mut tf, mut vis) in &mut mark {
        let in_world = play.as_ref().is_some_and(|p| *p.get() == crate::states::PlayState::World);
        let show = place_mark.zip(me).filter(|(a, m)| in_world && a.distance(*m) > 6.0 && a.distance(*m) < 220.0);
        let v = if show.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != v {
            *vis = v;
        }
        if let Some((a, _)) = show {
            let t = time.elapsed_secs();
            tf.translation = Vec3::new(a.x, terrain.height(a.x, a.y).max(WATER_Y) + 3.4 + (t * 2.0).sin() * 0.25, a.y);
            tf.rotation = Quat::from_rotation_y(t * 1.5);
        }
    }
}

pub struct TrackerPlugin;

impl Plugin for TrackerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Shown>().add_systems(OnEnter(AppState::Playing), spawn).add_systems(Update, update.run_if(in_state(AppState::Playing)));
    }
}
