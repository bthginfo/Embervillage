//! The game menu (Start): the backpack (move things about; the first row is the hotbar), the skills, and saving.

use super::icons::Icons;
use super::theme::*;
use super::OpenPanel;
use crate::assets::GameAssets;
use crate::game::items::{Cat, Stack};
use crate::game::skills::Skill;
use crate::game::{Cmd, Game, BACKPACK, HOTBAR};
use crate::input::{Btn, Controls, Nav};
use crate::session::{PlayerCommand, Session};
use crate::states::{AppState, PlayState};
use crate::touch::{Tap, TapScope, Tappable};
use bevy::prelude::*;

pub const COLS: usize = 10;

#[derive(Resource, Default)]
pub struct MenuState {
    pub tab: usize,
    pub cursor: usize,
    /// the place picked up to be moved
    pub held: Option<usize>,
    pub sys: usize,
    pub dirty: bool,
}

const TABS: [&str; 3] = ["Rucksack", "Fähigkeiten", "Spiel"];

#[derive(Component)]
struct MenuRoot;

/// One place of the backpack, drawn.
#[allow(clippy::too_many_arguments)]
pub fn slot_box(p: &mut ChildSpawnerCommands, ga: &GameAssets, icons: &mut Icons, images: &mut Assets<Image>, st: Option<Stack>, selected: bool, held: bool, tap: Tappable, hotbar: bool) {
    p.spawn((
        Node {
            width: px(56),
            height: px(56),
            border: UiRect::all(px(2.5)),
            border_radius: BorderRadius::all(px(9)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(if held {
            Color::srgba(0.36, 0.52, 0.22, 0.95)
        } else if hotbar {
            Color::srgba(0.24, 0.15, 0.08, 0.95)
        } else {
            Color::srgba(0.2, 0.12, 0.07, 0.9)
        }),
        BorderColor::all(if selected { HONEY_HI } else if hotbar { HONEY.with_alpha(0.25) } else { Color::NONE }),
        tap,
    ))
    .with_children(|s| {
        if let Some(st) = st {
            s.spawn((ImageNode::new(icons.get(images, st.item)), Node { width: px(44), height: px(44), ..default() }, Pickable::IGNORE));
            if st.count > 1 {
                s.spawn((Node { position_type: PositionType::Absolute, right: px(3), bottom: px(0), ..default() }, Pickable::IGNORE)).with_children(|c| {
                    c.spawn((text(ga, st.count.to_string(), FontKind::Bold, 14.0, CREAM), over_world()));
                });
            }
            if st.q > 0 {
                s.spawn((
                    Node { position_type: PositionType::Absolute, left: px(3), bottom: px(3), width: px(10), height: px(10), border_radius: BorderRadius::MAX, ..default() },
                    BackgroundColor(if st.q >= 2 { HONEY_HI } else { Color::srgb(0.8, 0.82, 0.88) }),
                    Pickable::IGNORE,
                ));
            }
        }
    });
}

/// What an item is, for the panel beside the backpack.
pub fn item_info(p: &mut ChildSpawnerCommands, ga: &GameAssets, game: &Game, st: Option<Stack>) {
    p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(5), width: px(250), min_height: px(190), padding: UiRect::all(px(12)), border_radius: BorderRadius::all(px(12)), ..default() })
        .insert(BackgroundColor(PAPER))
        .with_children(|c| {
            let Some(st) = st else {
                c.spawn(text(ga, "Leer", FontKind::Bold, 18.0, MUTED));
                return;
            };
            let d = st.item.def();
            let name = if st.item.is_tool() && game.tools.of(st.item) > 0 { format!("{} ({})", d.name, crate::game::tool_level_name(game.tools.of(st.item))) } else { d.name.to_string() };
            c.spawn(text(ga, name, FontKind::Bold, 20.0, INK));
            let q = match st.q {
                1 => " · Silberqualität",
                2 => " · Goldqualität",
                _ => "",
            };
            c.spawn(text(ga, format!("{}{q}", d.cat.name()), FontKind::Ui, 14.0, Color::srgb(0.45, 0.32, 0.2)));
            c.spawn(text(ga, d.desc, FontKind::Body, 15.0, INK));
            if d.energy > 0 {
                c.spawn(text(ga, format!("+{} Energie", d.energy), FontKind::Ui, 14.0, Color::srgb(0.55, 0.42, 0.0)));
            }
            if st.item.sellable() {
                let each = st.price();
                let all = if st.count > 1 { format!("  ({} zusammen)", super::money(each as u64 * st.count as u64)) } else { String::new() };
                c.spawn(text(ga, format!("Wert: {}{all}", super::money(each as u64)), FontKind::Ui, 14.0, Color::srgb(0.35, 0.25, 0.1)));
            }
            if d.cat == Cat::Seed {
                if let Some(c0) = st.item.crop() {
                    let cd = c0.def();
                    let seasons = cd.seasons.iter().map(|s| s.name()).collect::<Vec<_>>().join(", ");
                    c.spawn(text(ga, format!("Wächst in {} Tagen · {seasons}", cd.days()), FontKind::Ui, 14.0, Color::srgb(0.25, 0.45, 0.15)));
                }
            }
        });
}

fn backpack(p: &mut ChildSpawnerCommands, ga: &GameAssets, icons: &mut Icons, images: &mut Assets<Image>, game: &Game, cursor: usize, held: Option<usize>, scope: TapScope) {
    p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(4), ..default() }).with_children(|g| {
        for r in 0..BACKPACK / COLS {
            g.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(4), margin: UiRect::bottom(px(if r == 0 { 8 } else { 0 })), ..default() }).with_children(|row| {
                for c in 0..COLS {
                    let i = r * COLS + c;
                    slot_box(row, ga, icons, images, game.inv.slots[i], i == cursor, held == Some(i), Tappable::Select(scope, i), i < HOTBAR);
                }
            });
        }
    });
}

pub fn grid_nav(cursor: usize, n: Nav) -> usize {
    let rows = BACKPACK / COLS;
    let (r, c) = (cursor / COLS, cursor % COLS);
    let (r, c) = match n {
        Nav::Up => ((r + rows - 1) % rows, c),
        Nav::Down => ((r + 1) % rows, c),
        Nav::Left => (r, (c + COLS - 1) % COLS),
        Nav::Right => (r, (c + 1) % COLS),
    };
    r * COLS + c
}

fn open_menu(mut ms: ResMut<MenuState>, game: Res<Game>) {
    ms.dirty = true;
    ms.held = None;
    if ms.tab == 0 {
        ms.cursor = game.selected;
    }
}

#[allow(clippy::too_many_arguments)]
fn menu_input(
    mut controls: ResMut<Controls>,
    mut ms: ResMut<MenuState>,
    mut taps: MessageReader<Tap>,
    mut cmds: MessageWriter<PlayerCommand>,
    mut next_play: ResMut<NextState<PlayState>>,
    mut next_app: ResMut<NextState<AppState>>,
    mut open: ResMut<OpenPanel>,
    game: Res<Game>,
    session: Res<Session>,
    mut toasts: MessageWriter<super::Toast>,
) {
    if *open != OpenPanel::Menu {
        return;
    }
    for t in taps.read() {
        match t.scope {
            TapScope::MenuTab => {
                ms.tab = t.index.min(TABS.len() - 1);
                ms.dirty = true;
            }
            TapScope::Menu => {
                if ms.tab == 0 {
                    if ms.cursor == t.index || t.confirm {
                        ms.cursor = t.index;
                        controls.force(Btn::A);
                    } else {
                        ms.cursor = t.index;
                    }
                } else if ms.tab == 2 {
                    ms.sys = t.index;
                    controls.force(Btn::A);
                }
                ms.dirty = true;
            }
            _ => {}
        }
    }
    let close = |open: &mut OpenPanel, next: &mut NextState<PlayState>| {
        *open = OpenPanel::None;
        next.set(PlayState::World);
    };
    if controls.back() || controls.take(Btn::Start) {
        close(&mut open, &mut next_play);
        return;
    }
    if controls.take(Btn::RB) || controls.take(Btn::RT) {
        ms.tab = (ms.tab + 1) % TABS.len();
        ms.dirty = true;
    }
    if controls.take(Btn::LB) || controls.take(Btn::LT) {
        ms.tab = (ms.tab + TABS.len() - 1) % TABS.len();
        ms.dirty = true;
    }
    let nav = controls.take_nav();
    match ms.tab {
        0 => {
            if let Some(n) = nav {
                ms.cursor = grid_nav(ms.cursor, n);
                ms.dirty = true;
            }
            if controls.confirm() {
                match ms.held {
                    None => {
                        if game.inv.slots[ms.cursor].is_some() {
                            ms.held = Some(ms.cursor);
                        }
                    }
                    Some(h) => {
                        if h != ms.cursor {
                            cmds.write(PlayerCommand(Cmd::Swap(h, ms.cursor)));
                        }
                        ms.held = None;
                    }
                }
                ms.dirty = true;
            }
            // (X: into the hand – to the hotbar's chosen place)
            if controls.take(Btn::X) && ms.cursor >= HOTBAR && game.inv.slots[ms.cursor].is_some() {
                cmds.write(PlayerCommand(Cmd::Swap(ms.cursor, game.selected)));
                ms.dirty = true;
            }
            if controls.take(Btn::Y) && ms.cursor < HOTBAR {
                cmds.write(PlayerCommand(Cmd::Select(ms.cursor)));
                if game.inv.slots[ms.cursor].is_some_and(|s| s.item.edible()) {
                    cmds.write(PlayerCommand(Cmd::Eat));
                }
                ms.dirty = true;
            }
        }
        2 => {
            if let Some(Nav::Up | Nav::Down) = nav {
                ms.sys = 1 - ms.sys.min(1);
                ms.dirty = true;
            }
            if controls.confirm() {
                if ms.sys == 0 {
                    close(&mut open, &mut next_play);
                } else {
                    crate::session::save_now(&game, &session, &mut toasts);
                    *open = OpenPanel::None;
                    next_app.set(AppState::Title);
                }
            }
        }
        _ => {}
    }
}

fn draw_menu(
    mut commands: Commands,
    mut ms: ResMut<MenuState>,
    ga: Res<GameAssets>,
    game: Res<Game>,
    controls: Res<Controls>,
    open: Res<OpenPanel>,
    mut icons: ResMut<Icons>,
    mut images: ResMut<Assets<Image>>,
    old: Query<Entity, With<MenuRoot>>,
) {
    let want = *open == OpenPanel::Menu;
    if !want {
        if !old.is_empty() {
            for e in &old {
                commands.entity(e).despawn();
            }
        }
        return;
    }
    if !ms.dirty && !game.is_changed() && !old.is_empty() {
        return;
    }
    ms.dirty = false;
    for e in &old {
        commands.entity(e).despawn();
    }
    let device = controls.device;
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            BackgroundColor(Color::srgba(0.05, 0.03, 0.02, 0.45)),
            GlobalZIndex(40),
            MenuRoot,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|bg| {
            bg.spawn((panel(Val::Auto, Val::Auto), GrowPanel)).with_children(|p| {
                // the tabs
                p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(8), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                    if device != crate::input::Device::Touch {
                        badge(r, &ga, Btn::LB, device, 24.0);
                    }
                    for (i, t) in TABS.iter().enumerate() {
                        let sel = ms.tab == i;
                        r.spawn((
                            Node { padding: UiRect::axes(px(16), px(6)), border_radius: BorderRadius::all(px(10)), ..default() },
                            BackgroundColor(if sel { HONEY } else { WOOD_DEEP }),
                            Tappable::Choose(TapScope::MenuTab, i),
                        ))
                        .with_children(|b| {
                            b.spawn(text(&ga, *t, FontKind::Bold, 18.0, if sel { INK } else { CREAM_DIM }));
                        });
                    }
                    if device != crate::input::Device::Touch {
                        badge(r, &ga, Btn::RB, device, 24.0);
                    }
                    r.spawn(Node { flex_grow: 1.0, ..default() });
                    r.spawn(text(&ga, format!("{} · {}", game.farm_name, super::money(game.money)), FontKind::Bold, 17.0, HONEY_HI));
                });
                match ms.tab {
                    0 => {
                        p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(14), ..default() }).with_children(|r| {
                            backpack(r, &ga, &mut icons, &mut images, &game, ms.cursor, ms.held, TapScope::Menu);
                            item_info(r, &ga, &game, game.inv.slots[ms.cursor]);
                        });
                        p.spawn(text(&ga, "Die obere Reihe ist deine Werkzeugleiste.", FontKind::Ui, 14.0, CREAM_DIM));
                        let mut hints = vec![(Btn::A, if ms.held.is_some() { "Ablegen" } else { "Aufnehmen" })];
                        if ms.cursor >= HOTBAR {
                            hints.push((Btn::X, "In die Hand"));
                        }
                        if ms.cursor < HOTBAR && game.inv.slots[ms.cursor].is_some_and(|s| s.item.edible()) {
                            hints.push((Btn::Y, "Essen"));
                        }
                        hints.push((Btn::B, "Schließen"));
                        hint_row(p, &ga, device, &hints);
                    }
                    1 => {
                        p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(8), width: px(600), ..default() }).with_children(|c| {
                            for s in Skill::ALL {
                                let l = game.skills.level(s);
                                let k = game.skills.progress(s);
                                c.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(12), ..default() }).with_children(|r| {
                                    r.spawn(Node { width: px(190), ..default() }).with_children(|n| {
                                        n.spawn(text(&ga, s.name(), FontKind::Bold, 18.0, CREAM));
                                    });
                                    r.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(3), ..default() }).with_children(|stars| {
                                        for i in 0..10 {
                                            stars.spawn((
                                                Node { width: px(16), height: px(16), border_radius: BorderRadius::all(px(4)), ..default() },
                                                BackgroundColor(if i < l { HONEY } else if i == l { HONEY.with_alpha(0.2 + 0.6 * k) } else { WOOD_DEEP }),
                                            ));
                                        }
                                    });
                                    r.spawn(text(&ga, format!("Stufe {l}"), FontKind::Ui, 16.0, CREAM_DIM));
                                });
                            }
                        });
                        p.spawn(text(&ga, format!("Geerntet: {} · Verschickt: {} · Verdient: {}", game.stats.harvested, game.stats.shipped, super::money(game.stats.earned)), FontKind::Ui, 15.0, CREAM_DIM));
                        hint_row(p, &ga, device, &[(Btn::B, "Schließen")]);
                    }
                    _ => {
                        p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(10), width: px(420), align_items: AlignItems::Stretch, ..default() }).with_children(|c| {
                            for (i, label) in ["Weiterspielen", "Speichern & zum Titel"].iter().enumerate() {
                                let sel = ms.sys == i;
                                c.spawn((
                                    Node { padding: UiRect::axes(px(18), px(12)), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(12)), justify_content: JustifyContent::Center, ..default() },
                                    BackgroundColor(if sel { Color::srgba(0.52, 0.35, 0.16, 0.95) } else { WOOD_DEEP }),
                                    BorderColor::all(if sel { HONEY_HI } else { Color::NONE }),
                                    Tappable::Choose(TapScope::Menu, i),
                                ))
                                .with_children(|b| {
                                    b.spawn(text(&ga, *label, FontKind::Bold, 19.0, CREAM));
                                });
                            }
                            c.spawn(text(&ga, "Jeden Morgen wird automatisch gespeichert.", FontKind::Ui, 14.0, CREAM_DIM));
                        });
                        hint_row(p, &ga, device, &[(Btn::A, "Auswählen"), (Btn::B, "Schließen")]);
                    }
                }
            });
        });
}

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MenuState>()
            .add_systems(OnEnter(PlayState::Menu), open_menu)
            .add_systems(Update, (menu_input.run_if(in_state(PlayState::Menu)), draw_menu).chain().run_if(in_state(AppState::Playing)));
    }
}
