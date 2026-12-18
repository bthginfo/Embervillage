//! The small panels over the world: the shipping bin, "go to bed?", and the night with the day's report.

use super::icons::Icons;
use super::menu::{grid_nav, item_info, slot_box, COLS};
use super::theme::*;
use super::{OpenPanel, ScreenFade};
use crate::assets::GameAssets;
use crate::game::{Cmd, Game, BACKPACK, HOTBAR};
use crate::input::{Btn, Controls, Nav};
use crate::session::{Night, PlayerCommand, Session};
use crate::states::{AppState, PlayState};
use crate::touch::{Tap, TapScope, Tappable};
use bevy::prelude::*;

#[derive(Resource, Default)]
struct PanelState {
    cursor: usize,
    choice: usize,
    dirty: bool,
}

#[derive(Component)]
struct PanelRoot;

fn open_panel(mut ps: ResMut<PanelState>, game: Res<Game>) {
    ps.dirty = true;
    ps.choice = 1;
    // (start on the first thing that can be sold)
    ps.cursor = game.inv.slots.iter().position(|s| s.is_some_and(|s| s.item.sellable())).unwrap_or(0);
}

fn close(open: &mut OpenPanel, next: &mut NextState<PlayState>) {
    *open = OpenPanel::None;
    next.set(PlayState::World);
}

#[allow(clippy::too_many_arguments)]
fn panel_input(mut controls: ResMut<Controls>, mut ps: ResMut<PanelState>, mut taps: MessageReader<Tap>, mut cmds: MessageWriter<PlayerCommand>, mut next: ResMut<NextState<PlayState>>, mut open: ResMut<OpenPanel>, game: Res<Game>) {
    match *open {
        OpenPanel::Bin => {
            for t in taps.read() {
                if t.scope == TapScope::Shop {
                    if ps.cursor == t.index || t.confirm {
                        controls.force(Btn::A);
                    }
                    ps.cursor = t.index.min(BACKPACK - 1);
                    ps.dirty = true;
                }
            }
            if controls.back() {
                close(&mut open, &mut next);
                return;
            }
            if let Some(n) = controls.take_nav() {
                ps.cursor = grid_nav(ps.cursor, n);
                ps.dirty = true;
            }
            let st = game.inv.slots[ps.cursor];
            if controls.confirm() {
                if let Some(st) = st {
                    cmds.write(PlayerCommand(Cmd::Ship { slot: ps.cursor, count: st.count }));
                }
                ps.dirty = true;
            }
            if controls.take(Btn::X) {
                if st.is_some() {
                    cmds.write(PlayerCommand(Cmd::Ship { slot: ps.cursor, count: 1 }));
                }
                ps.dirty = true;
            }
            if controls.take(Btn::Y) {
                cmds.write(PlayerCommand(Cmd::Unship));
                ps.dirty = true;
            }
        }
        OpenPanel::Sleep => {
            for t in taps.read() {
                if t.scope == TapScope::Confirm {
                    ps.choice = t.index.min(1);
                    controls.force(Btn::A);
                }
            }
            if let Some(Nav::Left | Nav::Right | Nav::Up | Nav::Down) = controls.take_nav() {
                ps.choice = 1 - ps.choice;
                ps.dirty = true;
            }
            if controls.back() {
                close(&mut open, &mut next);
                return;
            }
            if controls.confirm() {
                if ps.choice == 1 {
                    *open = OpenPanel::None;
                    cmds.write(PlayerCommand(Cmd::Sleep));
                } else {
                    close(&mut open, &mut next);
                }
            }
        }
        _ => {
            taps.clear();
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_panel(
    mut commands: Commands,
    mut ps: ResMut<PanelState>,
    ga: Res<GameAssets>,
    game: Res<Game>,
    controls: Res<Controls>,
    open: Res<OpenPanel>,
    mut icons: ResMut<Icons>,
    mut images: ResMut<Assets<Image>>,
    old: Query<Entity, With<PanelRoot>>,
    mut shown: Local<OpenPanel>,
) {
    let want = matches!(*open, OpenPanel::Bin | OpenPanel::Sleep);
    if !want {
        if *shown != OpenPanel::None {
            for e in &old {
                commands.entity(e).despawn();
            }
            *shown = OpenPanel::None;
        }
        return;
    }
    if !ps.dirty && !game.is_changed() && *shown == *open {
        return;
    }
    ps.dirty = false;
    *shown = *open;
    for e in &old {
        commands.entity(e).despawn();
    }
    let device = controls.device;
    let root = commands
        .spawn((
            Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            BackgroundColor(Color::srgba(0.05, 0.03, 0.02, 0.4)),
            GlobalZIndex(40),
            PanelRoot,
            DespawnOnExit(AppState::Playing),
        ))
        .id();
    match *open {
        OpenPanel::Bin => {
            commands.entity(root).with_children(|bg| {
                bg.spawn((panel(Val::Auto, Val::Auto), GrowPanel)).with_children(|p| {
                    p.spawn(text(&ga, "Versandkiste", FontKind::Title, 28.0, HONEY_HI));
                    p.spawn(text(&ga, "Was du hineinlegst, wird über Nacht verkauft.", FontKind::Body, 15.0, CREAM_DIM));
                    p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(14), ..default() }).with_children(|r| {
                        r.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(4), ..default() }).with_children(|g| {
                            for row in 0..BACKPACK / COLS {
                                g.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(4), margin: UiRect::bottom(px(if row == 0 { 8 } else { 0 })), ..default() }).with_children(|rr| {
                                    for c in 0..COLS {
                                        let i = row * COLS + c;
                                        slot_box(rr, &ga, &mut icons, &mut images, game.inv.slots[i], i == ps.cursor, false, Tappable::Select(TapScope::Shop, i), i < HOTBAR);
                                    }
                                });
                            }
                        });
                        item_info(r, &ga, &mut icons, &mut images, &game, game.inv.slots[ps.cursor]);
                    });
                    let value: u64 = game.bin.iter().map(|s| game.sell_price(s) as u64 * s.count as u64).sum();
                    let n: u32 = game.bin.iter().map(|s| s.count).sum();
                    p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(12), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                        r.spawn(text(&ga, format!("In der Kiste: {n} Stück · {}", super::money(value)), FontKind::Bold, 17.0, HONEY_HI));
                        if let Some(last) = game.bin.last() {
                            r.spawn(text(&ga, format!("(zuletzt: {}× {})", last.count, last.item.name()), FontKind::Ui, 14.0, CREAM_DIM));
                        }
                    });
                    let sellable = game.inv.slots[ps.cursor].is_some_and(|s| s.item.sellable());
                    let mut hints = Vec::new();
                    if sellable {
                        hints.push((Btn::A, "Alle hinein"));
                        hints.push((Btn::X, "Eins hinein"));
                    }
                    if !game.bin.is_empty() {
                        hints.push((Btn::Y, "Zurücknehmen"));
                    }
                    hints.push((Btn::B, "Fertig"));
                    hint_row(p, &ga, device, &hints);
                });
            });
        }
        OpenPanel::Sleep => {
            commands.entity(root).with_children(|bg| {
                let late = game.clock >= 22 * 60;
                let q = if late { "Ins Bett gehen? Es ist schon spät." } else { "Schon schlafen gehen und den Tag beenden?" };
                super::title::question(bg, &ga, q, "Noch nicht", "Schlafen", ps.choice);
            });
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- the night

#[derive(Component)]
struct NightRoot;

#[derive(Resource, Default)]
struct NightShown(bool);

fn enter_night(mut fade: ResMut<ScreenFade>, mut shown: ResMut<NightShown>, mut open: ResMut<OpenPanel>) {
    fade.max = 0.0;
    shown.0 = false;
    *open = OpenPanel::None;
}

#[allow(clippy::too_many_arguments)]
fn night(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut night: ResMut<Night>,
    mut shown: ResMut<NightShown>,
    ga: Res<GameAssets>,
    game: Res<Game>,
    mut controls: ResMut<Controls>,
    mut taps: MessageReader<Tap>,
    roots: Query<Entity, With<NightRoot>>,
    mut next: ResMut<NextState<PlayState>>,
    mut fade: ResMut<ScreenFade>,
    terrain: Res<crate::world::terrain::Terrain>,
    mut player: Query<(&mut Transform, &mut crate::player::Mover), With<crate::player::Player>>,
    session: Res<Session>,
    mut toasts: MessageWriter<super::Toast>,
    mut bg: Query<&mut BackgroundColor, With<NightRoot>>,
) {
    night.t += time.delta_secs();
    let a = (night.t / 1.0).min(1.0);
    for mut b in &mut bg {
        b.0 = Color::srgba(0.04, 0.03, 0.08, a);
    }
    if !shown.0 {
        shown.0 = true;
        let mut lines: Vec<(String, Color)> = Vec::new();
        if night.fainted {
            lines.push(("Du bist vor Erschöpfung umgefallen …".into(), BERRY));
        }
        if night.sale > 0 {
            lines.push((format!("Die Versandkiste hat {} eingebracht.", super::money(night.sale)), HONEY_HI));
        } else {
            lines.push(("Die Versandkiste war leer.".into(), CREAM_DIM));
        }
        for l in &night.level_ups {
            lines.push((format!("Neue Stufe: {l}"), LEAF));
        }
        lines.push((format!("Morgen: {} · {}", game.date_text(), game.weather.name()), CREAM));
        let device = controls.device;
        commands
            .spawn((
                Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                BackgroundColor(Color::srgba(0.04, 0.03, 0.08, 0.0)),
                GlobalZIndex(80),
                NightRoot,
                DespawnOnExit(PlayState::Night),
            ))
            .with_children(|bg| {
                bg.spawn(panel(px(520), Val::Auto)).with_children(|p| {
                    p.spawn(text(&ga, format!("Tag {} ist vorbei", game.day), FontKind::Title, 30.0, HONEY_HI));
                    for (l, c) in lines {
                        p.spawn(text(&ga, l, FontKind::Body, 18.0, c));
                    }
                    p.spawn(Node { margin: UiRect::top(px(8)), ..default() }).with_children(|h| {
                        hint_row(h, &ga, device, &[(Btn::A, "Guten Morgen!")]);
                    });
                });
            });
        let _ = roots;
    }
    let tapped = taps.read().count() > 0;
    if night.t > 1.0 && (controls.confirm() || tapped || std::env::var("EMBERVILLAGE_AUTOTEST").is_ok() && night.t > 2.5) {
        crate::player::wake_up(&terrain, &game, &mut player);
        crate::session::save_now(&game, &session, &mut toasts);
        fade.start(1.2);
        fade.t = 0.6;
        night.level_ups.clear();
        next.set(PlayState::World);
    }
}

pub struct PanelsPlugin;

impl Plugin for PanelsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PanelState>()
            .init_resource::<NightShown>()
            .add_systems(OnEnter(PlayState::Shop), open_panel)
            .add_systems(OnEnter(PlayState::Confirm), open_panel)
            .add_systems(OnEnter(PlayState::Night), enter_night)
            .add_systems(Update, (panel_input.run_if(in_state(PlayState::Shop).or_else(in_state(PlayState::Confirm))), draw_panel).chain().run_if(in_state(AppState::Playing)))
            .add_systems(Update, night.run_if(in_state(PlayState::Night)));
    }
}
