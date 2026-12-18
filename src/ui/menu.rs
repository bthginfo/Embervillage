//! The game menu (Start): the backpack (move things about; the first row is the hotbar), the skills, and saving.

use super::icons::Icons;
use super::theme::*;
use super::OpenPanel;
use crate::assets::GameAssets;
use crate::game::items::{Cat, Stack};
use crate::game::craft::RECIPES;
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
    /// the recipe chosen in the crafting tab
    pub craft: usize,
    /// which of two talents is marked
    pub talent: usize,
    /// the page marked in the collection book
    pub book: usize,
    /// the last tap (tab, place, when): a second tap on the same place soon after acts
    pub tapped: Option<(usize, usize, f32)>,
    pub dirty: bool,
}

const TABS: [&str; 7] = ["Rucksack", "Handwerk", "Aufgaben", "Karte", "Sammelbuch", "Fähigkeiten", "Spiel"];
const T_CRAFT: usize = 1;
const T_MAP: usize = 3;
const T_BOOK: usize = 4;
const T_SKILLS: usize = 5;
const T_SYS: usize = 6;
/// The map's size on screen.
const MAP_SIZE: f32 = 500.0;

/// M (or the pad's select button) opens the menu on the map.
fn open_map(mut controls: ResMut<Controls>, mut ms: ResMut<MenuState>, mut open: ResMut<OpenPanel>, mut next: ResMut<NextState<PlayState>>) {
    if controls.take(Btn::Select) {
        ms.tab = T_MAP;
        *open = OpenPanel::Menu;
        next.set(PlayState::Menu);
    }
}

/// The collection book: a page for every crop, find, fish, ore, gem, good and dish; the unknown ones dark.
const BOOK_COLS: usize = 16;

#[allow(clippy::too_many_arguments)]
fn book_tab(p: &mut ChildSpawnerCommands, ga: &GameAssets, icons: &mut Icons, images: &mut Assets<Image>, game: &Game, cursor: usize, device: crate::input::Device) {
    let (have, all) = game.book_progress();
    p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(16), align_items: AlignItems::Center, ..default() }).with_children(|r| {
        r.spawn(text(ga, format!("Sammelbuch: {have} von {all}"), FontKind::Bold, 20.0, HONEY_HI));
        if let Some((pct, money)) = crate::game::book::MILESTONES.get(game.book_paid as usize) {
            r.spawn(text(ga, format!("Bei {pct} %: {}", super::money(*money)), FontKind::Ui, 16.0, CREAM_DIM));
        }
    });
    let pages = crate::game::book::pages();
    let cursor = cursor.min(pages.len().saturating_sub(1));
    p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(4), ..default() }).with_children(|g| {
        for (r, row) in pages.chunks(BOOK_COLS).enumerate() {
            g.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(4), ..default() }).with_children(|rw| {
                for (c, it) in row.iter().enumerate() {
                    let idx = r * BOOK_COLS + c;
                    let known = game.seen.contains(it);
                    rw.spawn((
                        Node { width: px(40), height: px(40), padding: UiRect::all(px(2)), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(6)), ..default() },
                        BackgroundColor(if known { WOOD_DEEP } else { Color::srgba(0.1, 0.07, 0.05, 0.8) }),
                        BorderColor::all(if idx == cursor { HONEY_HI } else { Color::NONE }),
                        Tappable::Select(TapScope::Menu, idx),
                    ))
                        .with_children(|b| {
                            let mut img = ImageNode::new(icons.get(images, *it));
                            if !known {
                                img.color = Color::srgba(0.0, 0.0, 0.0, 0.75);
                            }
                            b.spawn((img, Node { width: px(32), height: px(32), ..default() }));
                        });
                }
            });
        }
    });
    // (the marked page: its name, or for an unknown one a hint where to look)
    if let Some(it) = pages.get(cursor) {
        if game.seen.contains(it) {
            p.spawn(text(ga, format!("{} – {}", it.name(), it.def().desc), FontKind::Ui, 16.0, CREAM));
        } else {
            p.spawn(text(ga, format!("??? – Tipp: {}", crate::game::book::hint(*it)), FontKind::Ui, 16.0, CREAM_DIM));
        }
    }
    p.spawn(text(ga, "Alles, was du erntest, findest, fängst, schürfst oder herstellst, kommt hinein.", FontKind::Ui, 14.0, CREAM_DIM));
    hint_row(p, ga, device, &[(Btn::B, "Schließen")]);
}

/// Where a point of the island lies on the map (in pixels from its top left).
fn on_map(p: Vec2) -> Vec2 {
    let h = crate::world::layout::WORLD_HALF;
    (p + Vec2::splat(h)) / (2.0 * h) * MAP_SIZE
}

#[allow(clippy::too_many_arguments)]
fn map_tab(p: &mut ChildSpawnerCommands, ga: &GameAssets, game: &Game, map: Option<&crate::world::MapImage>, player: Option<Vec2>, out: Option<&crate::npcview::Outskirts>, device: crate::input::Device) {
    use crate::game::village::Npc;
    p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(16), ..default() }).with_children(|r| {
        r.spawn((
            Node { width: px(MAP_SIZE), height: px(MAP_SIZE), border_radius: BorderRadius::all(px(12)), overflow: Overflow::clip(), ..default() },
            BackgroundColor(Color::srgb(0.18, 0.32, 0.42)),
        ))
        .with_children(|m| {
            if let Some(map) = map {
                m.spawn((ImageNode::new(map.0.clone()), Node { position_type: PositionType::Absolute, width: px(MAP_SIZE), height: px(MAP_SIZE), ..default() }));
            }
            let mark = |m: &mut ChildSpawnerCommands, at: Vec2, size: f32, color: Color| {
                let q = on_map(at);
                m.spawn((
                    Node { position_type: PositionType::Absolute, left: px(q.x - size * 0.5), top: px(q.y - size * 0.5), width: px(size), height: px(size), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(size)), ..default() },
                    BackgroundColor(color),
                    BorderColor::all(Color::srgb(0.1, 0.07, 0.04)),
                ));
            };
            let label = |m: &mut ChildSpawnerCommands, at: Vec2, s: &str, size: f32, color: Color| {
                let q = on_map(at);
                m.spawn((text(ga, s, FontKind::Bold, size, color), Node { position_type: PositionType::Absolute, left: px(q.x + 7.0), top: px(q.y - size * 0.7), ..default() }, TextShadow { offset: Vec2::new(1.5, 1.5), color: Color::srgba(0.1, 0.06, 0.02, 0.9) }));
            };
            for l in crate::world::layout::LANDMARKS {
                mark(m, l.pos, 9.0, HONEY);
                label(m, l.pos, l.name, 13.0, CREAM);
            }
            // the people one has business with
            let story = game.quests.story_ready.then(|| crate::game::quests::STORY.get(game.quests.story).map(|s| s.giver)).flatten();
            if let Some(out) = out {
                for n in Npc::ALL {
                    let wants = story == Some(n) || game.favor_to_hand_in(n).is_some() || game.quests.board.iter().any(|q| q.accepted && q.giver == n && game.inv.count(q.item) >= q.count);
                    let met = game.bonds.get(&n).is_some_and(|b| b.met);
                    if !wants && met {
                        continue;
                    }
                    let at = crate::npcview::spot_pos(n, game.npc_spot(n), out);
                    mark(m, at, 8.0, if wants { HONEY_HI } else { CREAM_DIM });
                    if wants {
                        label(m, at, &format!("{} !", n.name()), 13.0, HONEY_HI);
                    }
                }
            }
            if let Some(pp) = player.filter(|p| p.x < crate::world::layout::UNDER_X - 400.0) {
                mark(m, pp, 14.0, Color::srgb(0.9, 0.25, 0.2));
            }
        });
        r.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(6), width: px(240), ..default() }).with_children(|c| {
            c.spawn(text(ga, "Insel Glimmbach", FontKind::Title, 22.0, HONEY_HI));
            c.spawn(text(ga, "Roter Punkt: du.", FontKind::Ui, 15.0, CREAM));
            c.spawn(text(ga, "Gelbe Namen mit „!“: dort wartet jemand auf dich.", FontKind::Ui, 15.0, CREAM));
            c.spawn(text(ga, "Graue Punkte: Leute, die du noch nicht kennst.", FontKind::Ui, 15.0, CREAM));
            if game.mine.floor > 0 {
                c.spawn(text(ga, format!("Du bist in der Mine, Ebene {}.", game.mine.floor), FontKind::Bold, 15.0, HONEY_HI));
            } else if game.inside {
                c.spawn(text(ga, "Du bist in deinem Haus.", FontKind::Bold, 15.0, HONEY_HI));
            }
        });
    });
    hint_row(p, ga, device, &[(Btn::B, "Schließen")]);
}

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
            border_radius: BorderRadius::all(px(11)),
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
        BorderColor::all(if selected { HONEY_HI } else if hotbar { HONEY.with_alpha(0.3) } else { HONEY.with_alpha(0.08) }),
        if selected { BoxShadow::new(HONEY.with_alpha(0.5), px(0), px(0), px(1), px(8)) } else { BoxShadow::new(Color::NONE, px(0), px(0), px(0), px(0)) },
        tap,
    ))
    .with_children(|s| {
        if let Some(st) = st {
            s.spawn((ImageNode::new(icons.get(images, st.item)), Node { width: px(46), height: px(46), ..default() }, Pickable::IGNORE));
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

/// What an item is, for the panel beside the backpack: its picture, its name and kind, what it is good for.
pub fn item_info(p: &mut ChildSpawnerCommands, ga: &GameAssets, icons: &mut Icons, images: &mut Assets<Image>, game: &Game, st: Option<Stack>) {
    use super::icons::Sign;
    p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(6), width: px(262), min_height: px(190), padding: UiRect::all(px(12)), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(14)), ..default() })
        .insert((BackgroundColor(PAPER), BorderColor::all(Color::srgba(0.55, 0.4, 0.2, 0.5))))
        .with_children(|c| {
            let Some(st) = st else {
                c.spawn(text(ga, "Leer", FontKind::Bold, 18.0, MUTED));
                return;
            };
            let d = st.item.def();
            let name = if st.item.is_tool() && game.tools.of(st.item) > 0 { crate::game::tool_full_name(st.item, game.tools.of(st.item)) } else { d.name.to_string() };
            let q = match st.q {
                1 => " · Silber",
                2 => " · Gold",
                _ => "",
            };
            c.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(10), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                r.spawn((
                    Node { width: px(62), height: px(62), flex_shrink: 0.0, border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(14)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                    BackgroundColor(Color::srgba(0.3, 0.19, 0.1, 0.92)),
                    BorderColor::all(HONEY.with_alpha(0.7)),
                ))
                .with_children(|b| {
                    b.spawn((ImageNode::new(icons.get(images, st.item)), Node { width: px(50), height: px(50), ..default() }));
                });
                r.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(1), ..default() }).with_children(|t| {
                    t.spawn(text(ga, name, FontKind::Bold, 20.0, INK));
                    t.spawn(text(ga, format!("{}{q}", d.cat.name()), FontKind::Ui, 14.0, Color::srgb(0.45, 0.32, 0.2)));
                });
            });
            c.spawn(text(ga, d.desc, FontKind::Body, 15.0, INK));
            let mut chip = |c: &mut ChildSpawnerCommands, sign: Option<Sign>, s: String, col: Color| {
                c.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(6), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                    if let Some(sign) = sign {
                        r.spawn((ImageNode::new(icons.sign(images, sign)), Node { width: px(18), height: px(18), ..default() }));
                    }
                    r.spawn(text(ga, s, FontKind::Ui, 14.5, col));
                });
            };
            if d.energy > 0 {
                chip(c, Some(Sign::Bolt), format!("+{} Energie", d.energy), Color::srgb(0.5, 0.36, 0.0));
            }
            if st.item.sellable() {
                let each = st.price();
                let all = if st.count > 1 { format!("  ({} zusammen)", super::money(each as u64 * st.count as u64)) } else { String::new() };
                chip(c, Some(Sign::Coin), format!("{}{all}", super::money(each as u64)), Color::srgb(0.35, 0.25, 0.1));
            }
            if d.cat == Cat::Seed
                && let Some(c0) = st.item.crop() {
                    let cd = c0.def();
                    let seasons = cd.seasons.iter().map(|s| s.name()).collect::<Vec<_>>().join(", ");
                    chip(c, None, format!("Wächst in {} Tagen · {seasons}", cd.days()), Color::srgb(0.25, 0.45, 0.15));
                }
        });
}

pub fn backpack(p: &mut ChildSpawnerCommands, ga: &GameAssets, icons: &mut Icons, images: &mut Assets<Image>, game: &Game, cursor: usize, held: Option<usize>, scope: TapScope) {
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
    time: Res<Time<Real>>,
    mut settings: ResMut<crate::settings::Settings>,
) {
    if *open != OpenPanel::Menu {
        return;
    }
    let now = time.elapsed_secs();
    for t in taps.read() {
        let again = ms.tapped.is_some_and(|(a, i, at)| a == ms.tab && i == t.index && now - at < 4.0);
        if t.scope == TapScope::Menu {
            ms.tapped = Some((ms.tab, t.index, now));
        }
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
                } else if ms.tab == T_SYS {
                    ms.sys = t.index;
                    controls.force(Btn::A);
                } else if ms.tab == T_CRAFT {
                    if again {
                        controls.force(Btn::A);
                    }
                    ms.craft = t.index;
                } else if ms.tab == T_BOOK {
                    ms.book = t.index;
                } else if ms.tab == T_SKILLS {
                    // (a talent is for good: a first tap only marks it, whatever was marked before)
                    if again {
                        controls.force(Btn::A);
                    }
                    ms.talent = t.index.min(1);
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
    if controls.back() || controls.take(Btn::Start) || controls.take(Btn::Select) {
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
        T_CRAFT => {
            let n = RECIPES.len();
            match nav {
                Some(Nav::Up) => ms.craft = (ms.craft + n - 2) % n,
                Some(Nav::Down) => ms.craft = (ms.craft + 2) % n,
                Some(Nav::Left) => ms.craft = (ms.craft + n - 1) % n,
                Some(Nav::Right) => ms.craft = (ms.craft + 1) % n,
                None => {}
            }
            if nav.is_some() {
                ms.dirty = true;
            }
            if controls.confirm() {
                cmds.write(PlayerCommand(Cmd::Craft(RECIPES[ms.craft].out)));
                ms.dirty = true;
            }
        }
        T_BOOK => {
            let n = crate::game::book::pages().len();
            match nav {
                Some(Nav::Up) => ms.book = (ms.book + n - BOOK_COLS.min(n)) % n,
                Some(Nav::Down) => ms.book = (ms.book + BOOK_COLS) % n,
                Some(Nav::Left) => ms.book = (ms.book + n - 1) % n,
                Some(Nav::Right) => ms.book = (ms.book + 1) % n,
                None => {}
            }
            if nav.is_some() {
                ms.dirty = true;
            }
        }
        T_SKILLS => {
            if let Some((sk, l)) = game.talent_due() {
                if nav.is_some() {
                    ms.talent = 1 - ms.talent.min(1);
                    ms.dirty = true;
                }
                let ch = crate::game::talents::Talent::choices(sk, l);
                if controls.confirm()
                    && let Some(t) = ch.get(ms.talent) {
                        cmds.write(PlayerCommand(Cmd::ChooseTalent(*t)));
                        ms.dirty = true;
                    }
            }
        }
        T_SYS => {
            match nav {
                Some(Nav::Up) => {
                    ms.sys = (ms.sys.min(2) + 2) % 3;
                    ms.dirty = true;
                }
                Some(Nav::Down) => {
                    ms.sys = (ms.sys.min(2) + 1) % 3;
                    ms.dirty = true;
                }
                _ => {}
            }
            if controls.confirm() {
                if ms.sys == 0 {
                    close(&mut open, &mut next_play);
                } else if ms.sys == 1 {
                    // (the look of the world: finer or faster; what the game eased by itself starts afresh)
                    settings.quality = settings.quality.prev();
                    settings.ease = 0;
                    settings.save();
                    toasts.write(super::Toast::info("Gras und Bäume ändern sich ganz erst nach dem nächsten Laden des Hofs."));
                    ms.dirty = true;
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
    settings: Res<crate::settings::Settings>,
    (map, player, out): (Option<Res<crate::world::MapImage>>, Query<&Transform, With<crate::player::Player>>, Option<Res<crate::npcview::Outskirts>>),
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
                            let label = if i == T_SKILLS && game.talent_due().is_some() { format!("{t} !") } else { t.to_string() };
                            b.spawn(text(&ga, label, FontKind::Bold, 18.0, if sel { INK } else if i == T_SKILLS && game.talent_due().is_some() { HONEY_HI } else { CREAM_DIM }));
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
                            item_info(r, &ga, &mut icons, &mut images, &game, game.inv.slots[ms.cursor]);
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
                    T_CRAFT => craft_tab(p, &ga, &mut icons, &mut images, &game, ms.craft, device),
                    2 => journal_tab(p, &ga, &game, device),
                    T_BOOK => book_tab(p, &ga, &mut icons, &mut images, &game, ms.book, device),
                    T_MAP => map_tab(p, &ga, &game, map.as_deref(), player.single().ok().map(|t| Vec2::new(t.translation.x, t.translation.z)), out.as_deref(), device),
                    T_SKILLS => {
                        p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(6), width: px(720), ..default() }).with_children(|c| {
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
                                    let mine: Vec<&str> = game.talents.iter().filter(|t| t.def().skill == s).map(|t| t.def().name).collect();
                                    if !mine.is_empty() {
                                        r.spawn(text(&ga, mine.join(", "), FontKind::Ui, 14.0, HONEY_HI));
                                    }
                                });
                            }
                        });
                        let due = game.talent_due();
                        if let Some((sk, l)) = due {
                            p.spawn(text(&ga, format!("Neues Talent für {} (Stufe {l}) – wähle eins:", sk.name()), FontKind::Bold, 17.0, HONEY_HI));
                            p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(12), ..default() }).with_children(|r| {
                                for (i, t) in crate::game::talents::Talent::choices(sk, l).iter().enumerate() {
                                    let sel = ms.talent == i;
                                    r.spawn((
                                        Node { flex_direction: FlexDirection::Column, row_gap: px(3), width: px(320), padding: UiRect::axes(px(12), px(8)), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(10)), ..default() },
                                        BackgroundColor(if sel { Color::srgba(0.52, 0.35, 0.16, 0.95) } else { WOOD_DEEP }),
                                        BorderColor::all(if sel { HONEY_HI } else { Color::NONE }),
                                        Tappable::Select(TapScope::Menu, i),
                                    ))
                                    .with_children(|b| {
                                        b.spawn(text(&ga, t.def().name, FontKind::Bold, 18.0, CREAM));
                                        b.spawn(text(&ga, t.def().desc, FontKind::Ui, 14.0, CREAM_DIM));
                                    });
                                }
                            });
                        }
                        p.spawn(text(&ga, format!("Geerntet: {} · Verschickt: {} · Verdient: {}", game.stats.harvested, game.stats.shipped, super::money(game.stats.earned)), FontKind::Ui, 15.0, CREAM_DIM));
                        if due.is_some() {
                            hint_row(p, &ga, device, &[(Btn::A, "Talent wählen"), (Btn::B, "Schließen")]);
                        } else {
                            hint_row(p, &ga, device, &[(Btn::B, "Schließen")]);
                        }
                    }
                    _ => {
                        p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(10), width: px(420), align_items: AlignItems::Stretch, ..default() }).with_children(|c| {
                            let look = format!("Grafik: {}", settings.quality.label());
                            for (i, label) in ["Weiterspielen", look.as_str(), "Speichern & zum Titel"].iter().enumerate() {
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
                            c.spawn(text(&ga, "Grafik: „Hoch“ ist am schönsten, „Mittel“ und „Niedrig“ laufen flüssiger und schonen den Akku.", FontKind::Ui, 14.0, CREAM_DIM));
                            c.spawn(text(&ga, "Jeden Morgen wird automatisch gespeichert.", FontKind::Ui, 14.0, CREAM_DIM));
                        });
                        hint_row(p, &ga, device, &[(Btn::A, "Auswählen"), (Btn::B, "Schließen")]);
                    }
                }
            });
        });
}

/// The recipes: what can be made, from what; what is not learnt yet says how to learn it.
fn craft_tab(p: &mut ChildSpawnerCommands, ga: &GameAssets, icons: &mut Icons, images: &mut Assets<Image>, game: &Game, cursor: usize, device: crate::input::Device) {
    p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(14), ..default() }).with_children(|r| {
        r.spawn(Node { display: Display::Grid, grid_template_columns: vec![RepeatedGridTrack::px(2, 290.0)], column_gap: px(6), row_gap: px(5), ..default() }).with_children(|g| {
            for (i, rc) in RECIPES.iter().enumerate() {
                let sel = cursor == i;
                let known = rc.known(game);
                let ok = known && rc.affordable(game);
                g.spawn((
                    Node { flex_direction: FlexDirection::Row, column_gap: px(8), align_items: AlignItems::Center, padding: UiRect::axes(px(6), px(2)), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(8)), ..default() },
                    BackgroundColor(if sel { Color::srgba(0.52, 0.35, 0.16, 0.95) } else { WOOD_DEEP }),
                    BorderColor::all(if sel { HONEY_HI } else { Color::NONE }),
                    Tappable::Select(TapScope::Menu, i),
                ))
                .with_children(|row| {
                    let mut img = ImageNode::new(icons.get(images, rc.out));
                    if !known {
                        img.color = Color::srgba(0.2, 0.2, 0.2, 0.7);
                    }
                    row.spawn((img, Node { width: px(30), height: px(30), ..default() }, Pickable::IGNORE));
                    let name = if known { rc.out.name().to_string() } else { "???".to_string() };
                    row.spawn(text(ga, name, FontKind::Bold, 15.0, if ok { CREAM } else if known { CREAM_DIM } else { MUTED }));
                });
            }
        });
        let rc = &RECIPES[cursor.min(RECIPES.len() - 1)];
        r.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(5), width: px(260), padding: UiRect::all(px(12)), border_radius: BorderRadius::all(px(12)), ..default() }).insert(BackgroundColor(PAPER)).with_children(|c| {
            if !rc.known(game) {
                let (s, l) = rc.learn.expect("learn");
                c.spawn(text(ga, "Noch nicht gelernt", FontKind::Bold, 18.0, INK));
                c.spawn(text(ga, format!("Kommt mit {} Stufe {}.", s.name(), l), FontKind::Body, 15.0, INK));
                return;
            }
            let title = if rc.count > 1 { format!("{}× {}", rc.count, rc.out.name()) } else { rc.out.name().to_string() };
            c.spawn(text(ga, title, FontKind::Bold, 19.0, INK));
            c.spawn(text(ga, rc.out.def().desc, FontKind::Body, 14.0, INK));
            c.spawn(text(ga, "Du brauchst:", FontKind::Bold, 15.0, Color::srgb(0.45, 0.32, 0.2)));
            for (it, n) in &rc.needs_for(game) {
                let have = game.inv.count(*it);
                c.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(6), align_items: AlignItems::Center, ..default() }).with_children(|l| {
                    l.spawn((ImageNode::new(icons.get(images, *it)), Node { width: px(24), height: px(24), ..default() }));
                    l.spawn(text(ga, format!("{} {}/{}", it.name(), have.min(*n), n), FontKind::Ui, 15.0, if have >= *n { Color::srgb(0.2, 0.45, 0.12) } else { Color::srgb(0.7, 0.2, 0.2) }));
                });
            }
        });
    });
    hint_row(p, ga, device, &[(Btn::A, "Herstellen"), (Btn::B, "Schließen")]);
}

/// The story step and the requests taken on.
fn journal_tab(p: &mut ChildSpawnerCommands, ga: &GameAssets, game: &Game, device: crate::input::Device) {
    p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(8), width: px(640), ..default() }).with_children(|c| {
        match crate::game::quests::STORY.get(game.quests.story) {
            Some(s) => {
                c.spawn(text(ga, format!("Geschichte {}/{}: {}", game.quests.story + 1, crate::game::quests::STORY.len(), s.title), FontKind::Bold, 20.0, HONEY_HI));
                c.spawn(text(ga, s.text, FontKind::Body, 16.0, CREAM));
                let (a, b) = game.story_progress().unwrap_or((0, 1));
                let state = if game.quests.story_ready { format!("Geschafft! Sprich mit {}.", s.giver.name()) } else { format!("Stand: {} von {}", a.min(b), b) };
                c.spawn(text(ga, state, FontKind::Ui, 15.0, LEAF));
            }
            None => {
                c.spawn(text(ga, "Die Geschichte des Hofs ist erzählt – für jetzt.", FontKind::Bold, 18.0, HONEY_HI));
            }
        }
        c.spawn(Node { height: px(6), ..default() });
        c.spawn(text(ga, "Angenommene Bitten", FontKind::Bold, 18.0, HONEY_HI));
        let mine: Vec<_> = game.quests.board.iter().filter(|r| r.accepted).collect();
        if mine.is_empty() {
            c.spawn(text(ga, "Keine. Am Aushang auf dem Dorfplatz hängen die Bitten der Leute.", FontKind::Body, 15.0, CREAM_DIM));
        }
        for r in mine {
            let have = game.inv.count(r.item);
            let left = r.until.saturating_sub(game.day) + 1;
            c.spawn(text(ga, format!("{} · {}/{} · Lohn {} · noch {}", r.text(), have.min(r.count), r.count, super::money(r.reward), if left == 1 { "1 Tag".to_string() } else { format!("{left} Tage") }), FontKind::Ui, 16.0, if have >= r.count { LEAF } else { CREAM }));
        }
        c.spawn(text(ga, format!("Erfüllte Bitten: {}", game.quests.requests_done), FontKind::Ui, 14.0, CREAM_DIM));
        // (the next festival, and in winter who gets a gift from you)
        let (f, days) = game.next_festival();
        let when = match days {
            0 => "heute, 9–22 Uhr auf dem Dorfplatz".to_string(),
            1 => "morgen".to_string(),
            d => format!("in {d} Tagen ({}. {})", f.day(), f.season().name()),
        };
        c.spawn(text(ga, format!("Nächstes Fest: {} – {when}", f.name()), FontKind::Ui, 15.0, if days == 0 { HONEY_HI } else { CREAM }));
        if days <= 7 {
            let extra = if f == crate::game::festival::Festival::Lights { format!(" Dein Wichtel: {}.", game.wichtel().name()) } else { String::new() };
            c.spawn(text(ga, format!("   {}{extra}", f.about()), FontKind::Ui, 14.0, CREAM_DIM));
        }
        let favors = game.favors_open();
        if !favors.is_empty() {
            c.spawn(Node { height: px(6), ..default() });
            c.spawn(text(ga, "Wünsche von Freunden", FontKind::Bold, 18.0, HONEY_HI));
            for i in favors {
                let f = &crate::game::friends::FAVORS[i];
                let needs: Vec<String> = f.needs.iter().map(|(it, n)| format!("{}/{} {}", game.inv.count(*it).min(*n), n, it.name())).collect();
                let ready = game.favor_ready(i);
                c.spawn(text(ga, format!("{} ({}): {}", f.title, f.giver.name(), needs.join(", ")), FontKind::Ui, 16.0, if ready { LEAF } else { CREAM }));
                c.spawn(text(ga, format!("   Lohn: {}", game.favor_reward_text(i)), FontKind::Ui, 14.0, HONEY));
            }
        } else if game.quests.favors_done.is_empty() {
            c.spawn(Node { height: px(6), ..default() });
            c.spawn(text(ga, "Ab drei Herzen bitten dich Freunde um einen Gefallen („Bitte“ über dem Kopf).", FontKind::Ui, 15.0, CREAM));
        }
    });
    hint_row(p, ga, device, &[(Btn::B, "Schließen")]);
}

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MenuState>()
            .add_systems(OnEnter(PlayState::Menu), open_menu)
            .add_systems(Update, open_map.run_if(in_state(PlayState::World)).run_if(in_state(AppState::Playing)).before(crate::player::PlayerSet))
            .add_systems(Update, (menu_input.run_if(in_state(PlayState::Menu)), draw_menu).chain().run_if(in_state(AppState::Playing)));
    }
}
