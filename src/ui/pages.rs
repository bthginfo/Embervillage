//! The tale's pages: before the first morning, and whenever a chapter is told to its end. A dark, warm screen, one
//! page at a time, turned with A or a tap.

use super::theme::*;
use crate::assets::GameAssets;
use crate::game::story::{CHAPTERS, INTRO};
use crate::game::{Cmd, Ev, Game};
use crate::input::{Btn, Controls};
use crate::session::{GameEvent, PlayerCommand};
use crate::states::{AppState, PlayState};
use bevy::prelude::*;

/// Pages waiting to be read (shown as soon as the player stands in the world again).
#[derive(Resource, Default)]
pub struct Tale {
    queue: Vec<Reading>,
    now: Option<Reading>,
    page: usize,
    /// seconds the page has been shown
    t: f32,
}

#[derive(Clone)]
struct Reading {
    over: String,
    title: String,
    pages: &'static [&'static str],
    /// what is told to the game when the last page is turned
    then: Option<Cmd>,
    /// the words on the last page's button
    last: &'static str,
}

#[derive(Component)]
struct PageRoot;
#[derive(Component)]
struct PageText;
#[derive(Component)]
struct PageDots;
#[derive(Component)]
struct PageHint;

/// A new farm begins with the tale's first pages.
fn begin(game: Res<Game>, mut tale: ResMut<Tale>) {
    *tale = Tale::default();
    // (the test bot reads the pages only where it tests them)
    let bot_skips = std::env::var("EMBERVILLAGE_AUTOTEST").is_ok_and(|s| s != "story");
    if !game.intro_seen && !bot_skips {
        tale.queue.push(Reading { over: "Eine Insel, ein Hof, ein Licht".into(), title: "Das Glutlicht".into(), pages: INTRO, then: Some(Cmd::IntroSeen), last: "Los geht's" });
    }
}

fn collect(mut events: MessageReader<GameEvent>, mut tale: ResMut<Tale>) {
    for GameEvent(e) in events.read() {
        // (the last chapter's pages are told the moment the light burns, not at the handing in after it)
        let n = match e {
            Ev::Chapter(n) if n + 1 < CHAPTERS.len() => *n,
            Ev::BeaconLit => CHAPTERS.len() - 1,
            _ => continue,
        };
        let c = &CHAPTERS[n];
        let last = n + 1 == CHAPTERS.len();
        let title = if last { "Das Glutlicht brennt".to_string() } else { c.name.to_string() };
        let over = if last { "Die Geschichte ist erzählt".to_string() } else { format!("Kapitel {} geschafft", n + 1) };
        tale.queue.push(Reading { over, title, pages: c.pages, then: None, last: if last { "Weiterspielen" } else { "Weiter" } });
    }
}

/// When the player stands in the world and pages wait, they are opened.
fn open(mut tale: ResMut<Tale>, play: Res<State<PlayState>>, mut next: ResMut<NextState<PlayState>>) {
    if *play.get() == PlayState::World && tale.now.is_none() && !tale.queue.is_empty() {
        tale.now = Some(tale.queue.remove(0));
        tale.page = 0;
        tale.t = 0.0;
        next.set(PlayState::Story);
    }
}

fn draw(mut commands: Commands, tale: Res<Tale>, ga: Res<GameAssets>, controls: Res<Controls>) {
    let Some(r) = &tale.now else { return };
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            BackgroundColor(Color::srgba(0.07, 0.04, 0.03, 0.93)),
            GlobalZIndex(85),
            PageRoot,
            DespawnOnExit(PlayState::Story),
        ))
        .with_children(|bg| {
            bg.spawn((FitPanel, UiTransform::default(), Node { width: px(760), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(10), padding: UiRect::all(px(20)), ..default() })).with_children(|p| {
                p.spawn(text(&ga, r.over.to_uppercase(), FontKind::Bold, 15.0, HONEY));
                p.spawn(text(&ga, r.title.clone(), FontKind::Title, 40.0, HONEY_HI));
                // (a little flame between the title and the words)
                p.spawn((Node { width: px(120), height: px(2), margin: UiRect::axes(px(0), px(6)), ..default() }, BackgroundColor(HONEY.with_alpha(0.6))));
                p.spawn((Node { min_height: px(150), max_width: px(680), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },)).with_children(|b| {
                    b.spawn((text(&ga, r.pages[0], FontKind::Body, 24.0, CREAM), TextLayout::justify(Justify::Center), PageText));
                });
                p.spawn((Node { flex_direction: FlexDirection::Row, column_gap: px(8), margin: UiRect::top(px(6)), ..default() }, PageDots)).with_children(|d| {
                    for i in 0..r.pages.len() {
                        d.spawn((Node { width: px(10), height: px(10), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(if i == 0 { HONEY_HI } else { CREAM_DIM.with_alpha(0.3) })));
                    }
                });
                p.spawn((Node { margin: UiRect::top(px(10)), ..default() }, PageHint)).with_children(|h| {
                    hint_row(h, &ga, controls.device, &[(Btn::A, if r.pages.len() == 1 { r.last } else { "Weiter" })]);
                });
            });
        });
}

#[allow(clippy::too_many_arguments)]
fn read(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut tale: ResMut<Tale>,
    ga: Res<GameAssets>,
    mut controls: ResMut<Controls>,
    touches: Res<Touches>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut texts: Query<(&mut Text, &mut TextColor), With<PageText>>,
    dots: Query<&Children, With<PageDots>>,
    mut dot_bg: Query<&mut BackgroundColor>,
    hints: Query<Entity, With<PageHint>>,
    mut next: ResMut<NextState<PlayState>>,
    mut cmds: MessageWriter<PlayerCommand>,
) {
    tale.t += time.delta_secs();
    // (the words come in softly)
    let a = (tale.t / 0.45).min(1.0);
    for (_, mut c) in &mut texts {
        c.0 = CREAM.with_alpha(a);
    }
    let Some(r) = tale.now.clone() else {
        next.set(PlayState::World);
        return;
    };
    let bot = std::env::var("EMBERVILLAGE_AUTOTEST").is_ok() && tale.t > 1.2;
    let turn = tale.t > 0.35 && (controls.confirm() || touches.any_just_pressed() || mouse.just_pressed(MouseButton::Left) || bot);
    if !turn {
        return;
    }
    controls.consume(Btn::A);
    tale.page += 1;
    tale.t = 0.0;
    if tale.page >= r.pages.len() {
        if let Some(c) = r.then {
            cmds.write(PlayerCommand(c));
        }
        tale.now = None;
        next.set(PlayState::World);
        return;
    }
    for (mut t, mut c) in &mut texts {
        c.0 = CREAM.with_alpha(0.0);
        t.0 = r.pages[tale.page].to_string();
    }
    for kids in &dots {
        for (i, k) in kids.iter().enumerate() {
            if let Ok(mut b) = dot_bg.get_mut(k) {
                b.0 = if i == tale.page { HONEY_HI } else if i < tale.page { HONEY.with_alpha(0.6) } else { CREAM_DIM.with_alpha(0.3) };
            }
        }
    }
    if tale.page + 1 == r.pages.len() {
        for e in &hints {
            commands.entity(e).despawn_related::<Children>().with_children(|h| {
                hint_row(h, &ga, controls.device, &[(Btn::A, r.last)]);
            });
        }
    }
}

pub struct PagesPlugin;

impl Plugin for PagesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Tale>()
            .add_systems(OnEnter(AppState::Playing), begin)
            .add_systems(OnEnter(PlayState::Story), draw)
            .add_systems(Update, (collect, open).chain().run_if(in_state(AppState::Playing)).after(crate::session::SessionSet))
            .add_systems(Update, read.run_if(in_state(PlayState::Story)));
    }
}
