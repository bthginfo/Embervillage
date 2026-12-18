//! Before playing: the boot screen while the world is made, the title with three farms to choose from, the new
//! farm's form (name, farm's name, look) and the loading screen.

use super::theme::*;
use crate::assets::GameAssets;
use crate::game::Game;
use crate::input::{Btn, Controls, Device, Nav};
use crate::models::PLAYER_LOOKS;
use crate::save::{self, Meta, SLOTS};
use crate::session::Session;
use crate::states::AppState;
use crate::touch::{Tap, TapScope, Tappable};
use crate::world::LoadingHandles;
use bevy::prelude::*;

pub const NAMES: &[&str] = &["Mila", "Jonas", "Ida", "Theo", "Lene", "Fritz", "Nora", "Emil", "Wilma", "Paul", "Greta", "Anton", "Frieda", "Karl", "Ronja", "Lotte"];
pub const FARMS: &[&str] = &["Sonnenhof", "Apfelwiese", "Kleeblatt", "Lindenhof", "Honigtal", "Morgentau", "Birkengrund", "Glutfeld", "Sternenacker", "Moosheim"];

// ---------------------------------------------------------------- boot

fn spawn_boot(mut commands: Commands) {
    commands.spawn((Camera2d, DespawnOnExit(AppState::Boot)));
    commands
        .spawn((
            Node { width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, flex_direction: FlexDirection::Column, row_gap: px(10), ..default() },
            BackgroundColor(Color::srgb(0.16, 0.11, 0.07)),
            DespawnOnExit(AppState::Boot),
        ))
        .with_children(|p| {
            p.spawn((Text::new("EMBERVILLAGE"), TextFont { font_size: FontSize::Px(46.0), ..default() }, TextColor(HONEY)));
            p.spawn((Text::new("Die Insel erwacht …"), TextFont { font_size: FontSize::Px(18.0), ..default() }, TextColor(CREAM_DIM)));
        });
}

// ---------------------------------------------------------------- title

#[derive(Resource, Default)]
struct TitleState {
    cursor: usize,
    slots: Vec<Option<Meta>>,
    /// the farm asked to be deleted (a question is open), and its chosen answer (0: no, 1: delete)
    confirm_delete: Option<usize>,
    del_choice: usize,
    dirty: bool,
    error: Option<String>,
}

#[derive(Component)]
struct TitleRoot;

fn quit_offered() -> bool {
    !crate::platform::android_like()
}

fn rows(_ts: &TitleState) -> usize {
    SLOTS + usize::from(quit_offered())
}

fn enter_title(mut commands: Commands) {
    let slots = (0..SLOTS).map(save::meta).collect::<Vec<_>>();
    let cursor = slots.iter().position(|s| s.is_some()).unwrap_or(0);
    commands.insert_resource(TitleState { cursor, slots, dirty: true, ..default() });
}

fn title_input(mut controls: ResMut<Controls>, mut ts: ResMut<TitleState>, mut commands: Commands, mut next: ResMut<NextState<AppState>>, mut exit: MessageWriter<AppExit>, mut create: ResMut<CreateState>) {
    if let Some(slot) = ts.confirm_delete {
        if let Some(n) = controls.take_nav()
            && matches!(n, Nav::Left | Nav::Right | Nav::Up | Nav::Down) {
                ts.del_choice = 1 - ts.del_choice;
                ts.dirty = true;
            }
        if controls.back() {
            ts.confirm_delete = None;
            ts.dirty = true;
        } else if controls.confirm() {
            if ts.del_choice == 1 {
                save::delete(slot);
                ts.slots[slot] = None;
            }
            ts.confirm_delete = None;
            ts.dirty = true;
        }
        return;
    }
    let n = rows(&ts);
    match controls.take_nav() {
        Some(Nav::Up) => {
            ts.cursor = (ts.cursor + n - 1) % n;
            ts.dirty = true;
        }
        Some(Nav::Down) => {
            ts.cursor = (ts.cursor + 1) % n;
            ts.dirty = true;
        }
        _ => {}
    }
    if controls.take(Btn::X) && ts.cursor < SLOTS && ts.slots[ts.cursor].is_some() {
        ts.confirm_delete = Some(ts.cursor);
        ts.del_choice = 0;
        ts.dirty = true;
        return;
    }
    if controls.confirm() {
        if ts.cursor >= SLOTS {
            exit.write(AppExit::Success);
            return;
        }
        let slot = ts.cursor;
        if ts.slots[slot].is_some() {
            match save::load(slot) {
                Ok(g) => {
                    commands.insert_resource(g);
                    commands.insert_resource(Session { slot, acc: 0.0 });
                    next.set(AppState::Loading);
                }
                Err(e) => {
                    ts.error = Some(e);
                    ts.dirty = true;
                }
            }
        } else {
            *create = CreateState::new(slot);
            next.set(AppState::CharCreate);
        }
    }
}

fn title_taps(mut taps: MessageReader<Tap>, mut ts: ResMut<TitleState>, mut controls: ResMut<Controls>) {
    for t in taps.read() {
        match t.scope {
            TapScope::Confirm if ts.confirm_delete.is_some() => {
                ts.del_choice = t.index.min(1);
                controls.force(Btn::A);
            }
            TapScope::TitleDelete if ts.confirm_delete.is_none() => {
                ts.cursor = t.index;
                ts.confirm_delete = Some(t.index);
                ts.del_choice = 0;
                ts.dirty = true;
            }
            TapScope::Title if ts.confirm_delete.is_none() => {
                if ts.cursor == t.index || t.confirm {
                    ts.cursor = t.index;
                    controls.force(Btn::A);
                } else {
                    ts.cursor = t.index;
                    ts.dirty = true;
                }
            }
            _ => {}
        }
    }
}

fn draw_title(mut commands: Commands, mut ts: ResMut<TitleState>, ga: Res<GameAssets>, controls: Res<Controls>, old: Query<Entity, With<TitleRoot>>) {
    if !ts.dirty {
        return;
    }
    ts.dirty = false;
    for e in &old {
        commands.entity(e).despawn();
    }
    let device = controls.device;
    commands
        .spawn((
            Node { width: percent(100), height: percent(100), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, justify_content: JustifyContent::Center, row_gap: px(18), ..default() },
            TitleRoot,
            DespawnOnExit(AppState::Title),
        ))
        .with_children(|root| {
            root.spawn((text(&ga, "Embervillage", FontKind::Title, 64.0, HONEY_HI), TextShadow { offset: Vec2::new(3.0, 3.0), color: Color::srgba(0.2, 0.1, 0.0, 0.85) }));
            root.spawn((text(&ga, "Ein gemütliches Hofleben auf der Glutinsel", FontKind::Body, 22.0, CREAM), over_world()));
            root.spawn(panel(px(520), Val::Auto)).with_children(|p| {
                for i in 0..SLOTS {
                    let sel = ts.cursor == i;
                    p.spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            padding: UiRect::axes(px(16), px(10)),
                            border: UiRect::all(px(2)),
                            border_radius: BorderRadius::all(px(12)),
                            width: percent(100),
                            ..default()
                        },
                        BackgroundColor(if sel { Color::srgba(0.52, 0.35, 0.16, 0.95) } else { WOOD_DEEP }),
                        BorderColor::all(if sel { HONEY_HI } else { Color::NONE }),
                        Tappable::Select(TapScope::Title, i),
                    ))
                    .with_children(|r| {
                        r.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(2), ..default() }).with_children(|c| match &ts.slots[i] {
                            Some(m) => {
                                c.spawn(text(&ga, format!("{} – {}", m.farm, m.name), FontKind::Bold, 20.0, CREAM));
                                if m.broken {
                                    c.spawn(text(&ga, "A: Fehler zeigen · X: löschen".to_string(), FontKind::Ui, 15.0, CREAM_DIM));
                                } else {
                                    c.spawn(text(&ga, format!("{} · {}", m.date, super::money(m.money)), FontKind::Ui, 15.0, CREAM_DIM));
                                }
                            }
                            None => {
                                c.spawn(text(&ga, "Neuer Hof", FontKind::Bold, 20.0, LEAF));
                                c.spawn(text(&ga, "Ein Stück Land wartet auf dich.", FontKind::Ui, 15.0, CREAM_DIM));
                            }
                        });
                        if ts.slots[i].is_some() {
                            r.spawn((
                                Node { padding: UiRect::axes(px(10), px(5)), border_radius: BorderRadius::all(px(8)), ..default() },
                                BackgroundColor(Color::srgba(0.4, 0.12, 0.1, 0.8)),
                                Tappable::Choose(TapScope::TitleDelete, i),
                            ))
                            .with_children(|b| {
                                b.spawn(text(&ga, "Löschen", FontKind::Ui, 14.0, CREAM));
                            });
                        }
                    });
                }
                if quit_offered() {
                    let sel = ts.cursor == SLOTS;
                    p.spawn((
                        Node { padding: UiRect::axes(px(16), px(8)), border_radius: BorderRadius::all(px(12)), border: UiRect::all(px(2)), width: percent(100), justify_content: JustifyContent::Center, ..default() },
                        BackgroundColor(if sel { Color::srgba(0.52, 0.35, 0.16, 0.95) } else { Color::NONE }),
                        BorderColor::all(if sel { HONEY_HI } else { Color::NONE }),
                        Tappable::Select(TapScope::Title, SLOTS),
                    ))
                    .with_children(|b| {
                        b.spawn(text(&ga, "Beenden", FontKind::Bold, 18.0, CREAM_DIM));
                    });
                }
            });
            if let Some(e) = &ts.error {
                root.spawn((text(&ga, e.clone(), FontKind::Ui, 16.0, RED), over_world()));
            }
            root.spawn(Node::default()).with_children(|h| {
                hint_row(h, &ga, device, &[(Btn::A, "Spielen"), (Btn::X, "Löschen")]);
            });
            if let Some(slot) = ts.confirm_delete {
                question(root, &ga, &format!("Den Hof „{}“ wirklich löschen?", ts.slots[slot].as_ref().map(|m| m.farm.as_str()).unwrap_or("?")), "Behalten", "Löschen", ts.del_choice);
            }
            root.spawn((Node { position_type: PositionType::Absolute, bottom: px(8), right: px(12), ..default() },)).with_children(|v| {
                v.spawn((text(&ga, format!("v{}", env!("CARGO_PKG_VERSION")), FontKind::Ui, 13.0, CREAM_DIM), over_world()));
            });
        });
}

/// A question with two answers over everything (0: the first, 1: the second).
pub fn question(root: &mut ChildSpawnerCommands, ga: &GameAssets, q: &str, no: &str, yes: &str, choice: usize) {
    root.spawn((
        Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
        BackgroundColor(Color::srgba(0.05, 0.03, 0.02, 0.55)),
        GlobalZIndex(60),
    ))
    .with_children(|bg| {
        bg.spawn(panel(px(460), Val::Auto)).with_children(|p| {
            p.spawn(text(ga, q, FontKind::Bold, 20.0, CREAM));
            p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(14), margin: UiRect::top(px(10)), ..default() }).with_children(|r| {
                for (i, label) in [no, yes].iter().enumerate() {
                    let sel = choice == i;
                    r.spawn((
                        Node { padding: UiRect::axes(px(22), px(10)), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(12)), ..default() },
                        BackgroundColor(if sel { Color::srgba(0.55, 0.36, 0.14, 0.95) } else { WOOD_DEEP }),
                        BorderColor::all(if sel { HONEY_HI } else { Color::NONE }),
                        Tappable::Choose(TapScope::Confirm, i),
                    ))
                    .with_children(|b| {
                        b.spawn(text(ga, *label, FontKind::Bold, 18.0, if sel { HONEY_HI } else { CREAM }));
                    });
                }
            });
        });
    });
}

// ---------------------------------------------------------------- the new farm's form

#[derive(Resource, Default)]
pub struct CreateState {
    pub slot: usize,
    pub row: usize,
    pub name: usize,
    pub farm: usize,
    pub look: usize,
    dirty: bool,
}

impl CreateState {
    fn new(slot: usize) -> Self {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) as usize;
        CreateState { slot, row: 3, name: t % NAMES.len(), farm: (t / 7) % FARMS.len(), look: 0, dirty: true }
    }
}

#[derive(Component)]
struct CreateRoot;

/// Start the new farm in its slot.
pub fn start_new(commands: &mut Commands, cs: &CreateState, next: &mut NextState<AppState>) {
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(7);
    let seed = if std::env::var("EMBERVILLAGE_AUTOTEST").is_ok() { 42 } else { seed };
    let g = Game::new(seed, NAMES[cs.name], FARMS[cs.farm], cs.look as u8);
    let _ = save::save(cs.slot, &g);
    commands.insert_resource(g);
    commands.insert_resource(Session { slot: cs.slot, acc: 0.0 });
    next.set(AppState::Loading);
}

fn create_input(mut controls: ResMut<Controls>, mut cs: ResMut<CreateState>, mut commands: Commands, mut next: ResMut<NextState<AppState>>) {
    if controls.back() {
        next.set(AppState::Title);
        return;
    }
    let step = |v: &mut usize, n: usize, d: i32| *v = ((*v as i32 + d).rem_euclid(n as i32)) as usize;
    match controls.take_nav() {
        Some(Nav::Up) => step(&mut cs.row, 4, -1),
        Some(Nav::Down) => step(&mut cs.row, 4, 1),
        Some(d) => {
            let d = if d == Nav::Left { -1 } else { 1 };
            match cs.row {
                0 => step(&mut cs.name, NAMES.len(), d),
                1 => step(&mut cs.farm, FARMS.len(), d),
                2 => step(&mut cs.look, PLAYER_LOOKS.len(), d),
                _ => {}
            }
        }
        None => {
            if !controls.confirm() {
                return;
            }
            if cs.row == 3 {
                start_new(&mut commands, &cs, &mut next);
                return;
            }
            cs.row += 1;
        }
    }
    cs.dirty = true;
}

fn create_taps(mut taps: MessageReader<Tap>, mut cs: ResMut<CreateState>, mut controls: ResMut<Controls>) {
    for t in taps.read() {
        if t.scope != TapScope::Look {
            continue;
        }
        if t.index >= 100 {
            let r = (t.index - 100) / 2;
            cs.row = r;
            controls.nav = Some(if (t.index - 100) % 2 == 0 { Nav::Left } else { Nav::Right });
        } else if cs.row == t.index || t.confirm {
            cs.row = t.index;
            controls.force(Btn::A);
        } else {
            cs.row = t.index;
        }
        cs.dirty = true;
    }
}

fn draw_create(mut commands: Commands, mut cs: ResMut<CreateState>, ga: Res<GameAssets>, controls: Res<Controls>, old: Query<Entity, With<CreateRoot>>) {
    if !cs.dirty {
        return;
    }
    cs.dirty = false;
    for e in &old {
        commands.entity(e).despawn();
    }
    let device = controls.device;
    let vals = [NAMES[cs.name].to_string(), FARMS[cs.farm].to_string(), PLAYER_LOOKS[cs.look].1.to_string()];
    let labels = ["Dein Name", "Name des Hofs", "Aussehen"];
    commands
        .spawn((
            Node { width: percent(100), height: percent(100), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, justify_content: JustifyContent::Center, row_gap: px(14), ..default() },
            CreateRoot,
            DespawnOnExit(AppState::CharCreate),
        ))
        .with_children(|root| {
            root.spawn(panel(px(540), Val::Auto)).with_children(|p| {
                p.spawn(text(&ga, "Ein neuer Hof", FontKind::Title, 34.0, HONEY_HI));
                p.spawn(text(&ga, "Deine Großtante hat dir ihren alten Hof am Rand von Glimmbach vermacht. Das Land ist verwildert – aber es ist deins.", FontKind::Body, 16.0, CREAM_DIM));
                for (i, (l, v)) in labels.iter().zip(vals.iter()).enumerate() {
                    let sel = cs.row == i;
                    p.spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            padding: UiRect::axes(px(14), px(8)),
                            border: UiRect::all(px(2)),
                            border_radius: BorderRadius::all(px(12)),
                            width: percent(100),
                            ..default()
                        },
                        BackgroundColor(if sel { Color::srgba(0.52, 0.35, 0.16, 0.95) } else { WOOD_DEEP }),
                        BorderColor::all(if sel { HONEY_HI } else { Color::NONE }),
                        Tappable::Select(TapScope::Look, i),
                    ))
                    .with_children(|r| {
                        r.spawn(text(&ga, *l, FontKind::Ui, 16.0, CREAM_DIM));
                        r.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(10), align_items: AlignItems::Center, ..default() }).with_children(|c| {
                            for (d, arrow) in [(0, "◀"), (1, "▶")] {
                                if d == 1 {
                                    c.spawn(text(&ga, v.clone(), FontKind::Bold, 20.0, CREAM));
                                }
                                c.spawn((
                                    Node { width: px(36), height: px(36), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border_radius: BorderRadius::MAX, ..default() },
                                    BackgroundColor(WOOD_SOFT),
                                    Tappable::Choose(TapScope::Look, 100 + i * 2 + d),
                                ))
                                .with_children(|b| {
                                    b.spawn(text(&ga, arrow, FontKind::Bold, 16.0, HONEY_HI));
                                });
                            }
                        });
                    });
                }
                let sel = cs.row == 3;
                p.spawn((
                    Node { padding: UiRect::axes(px(26), px(12)), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(14)), margin: UiRect::top(px(8)), ..default() },
                    BackgroundColor(if sel { Color::srgba(0.36, 0.55, 0.2, 0.95) } else { WOOD_DEEP }),
                    BorderColor::all(if sel { HONEY_HI } else { Color::NONE }),
                    Tappable::Select(TapScope::Look, 3),
                ))
                .with_children(|b| {
                    b.spawn(text(&ga, "Los geht's!", FontKind::Bold, 22.0, CREAM));
                });
            });
            root.spawn(Node::default()).with_children(|h| {
                hint_row(h, &ga, device, &[(Btn::Left, "Ändern"), (Btn::A, "Weiter"), (Btn::B, "Zurück")]);
            });
        });
}

// ---------------------------------------------------------------- loading

#[derive(Component)]
struct LoadingBar;

#[derive(Resource, Default)]
struct LoadingTimer(f32);

const TIPS: &[&str] = &[
    "Pflanzen wachsen nur, wenn du sie gießt – außer es regnet.",
    "Was in der Versandkiste liegt, wird über Nacht verkauft.",
    "Wer um 2 Uhr nachts noch draußen ist, fällt um und verliert etwas Geld.",
    "Essen gibt Energie zurück. Beeren und Pilze findest du überall auf der Insel.",
    "Mit der Hacke lockerst du den Boden, dann säen, dann gießen.",
    "Die Sichel räumt Unkraut schnell weg – ganz ohne Energie.",
];

fn enter_loading(mut commands: Commands, ga: Res<GameAssets>, mut timer: ResMut<LoadingTimer>) {
    timer.0 = 0.0;
    let tip = TIPS[(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) % TIPS.len() as u64) as usize];
    commands.spawn((Camera2d, Camera { order: 5, ..default() }, DespawnOnExit(AppState::Loading)));
    commands
        .spawn((
            Node { width: percent(100), height: percent(100), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, justify_content: JustifyContent::Center, row_gap: px(18), ..default() },
            BackgroundColor(Color::srgb(0.16, 0.11, 0.07)),
            GlobalZIndex(100),
            DespawnOnExit(AppState::Loading),
        ))
        .with_children(|p| {
            p.spawn(text(&ga, "Der Morgen bricht an …", FontKind::Title, 32.0, HONEY_HI));
            p.spawn((Node { width: px(420), height: px(14), border_radius: BorderRadius::all(px(7)), padding: UiRect::all(px(2)), ..default() }, BackgroundColor(WOOD_DEEP)))
                .with_children(|b| {
                    b.spawn((Node { width: percent(0), height: percent(100), border_radius: BorderRadius::all(px(6)), ..default() }, BackgroundColor(HONEY), LoadingBar));
                });
            p.spawn(Node { max_width: px(560), ..default() }).with_children(|t| {
                t.spawn(text(&ga, tip, FontKind::Body, 18.0, CREAM_DIM));
            });
        });
}

fn loading_progress(handles: Option<Res<LoadingHandles>>, server: Res<AssetServer>, mut bar: Query<&mut Node, With<LoadingBar>>, mut next: ResMut<NextState<AppState>>, time: Res<Time<Real>>, mut timer: ResMut<LoadingTimer>) {
    timer.0 += time.delta_secs();
    let (done, total) = handles.map(|h| (h.0.iter().filter(|x| server.is_loaded_with_dependencies(x.id())).count(), h.0.len())).unwrap_or((0, 1));
    let k = if total == 0 { 1.0 } else { done as f32 / total as f32 };
    for mut n in &mut bar {
        n.width = percent((k * 0.9 + (timer.0 / 0.8).min(1.0) * 0.1) * 100.0);
    }
    if (k >= 1.0 && timer.0 > 0.8) || timer.0 > 30.0 {
        next.set(AppState::Playing);
    }
}

pub struct TitlePlugin;

impl Plugin for TitlePlugin {
    fn build(&self, app: &mut App) {
        let _ = Device::Gamepad;
        app.init_resource::<TitleState>()
            .init_resource::<CreateState>()
            .init_resource::<LoadingTimer>()
            .add_systems(OnEnter(AppState::Boot), spawn_boot)
            .add_systems(OnEnter(AppState::Title), enter_title)
            .add_systems(Update, (title_taps, title_input, draw_title).chain().run_if(in_state(AppState::Title)))
            .add_systems(OnEnter(AppState::CharCreate), |mut cs: ResMut<CreateState>| cs.dirty = true)
            .add_systems(Update, (create_taps, create_input, draw_create).chain().run_if(in_state(AppState::CharCreate)))
            .add_systems(OnEnter(AppState::Loading), enter_loading)
            .add_systems(Update, loading_progress.run_if(in_state(AppState::Loading)));
    }
}
