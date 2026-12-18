//! The screens: messages that come and go (toasts, banners), the screen fade, and which panel is open.

pub mod hud;
pub mod icons;
pub mod menu;
pub mod pages;
pub mod panels;
pub mod talk;
pub mod theme;
pub mod title;
pub mod tracker;

use crate::assets::GameAssets;
use bevy::prelude::*;
use theme::*;

#[derive(Clone, Debug, PartialEq)]
pub enum ToastKind {
    Info,
    Error,
    /// big, in the middle of the screen, with a line under it
    Banner { subtitle: String },
}

#[derive(Message, Clone, Debug)]
pub struct Toast {
    pub kind: ToastKind,
    pub text: String,
}

impl Toast {
    pub fn info(s: &str) -> Self {
        Self { kind: ToastKind::Info, text: s.into() }
    }
    pub fn error(s: &str) -> Self {
        Self { kind: ToastKind::Error, text: s.into() }
    }
    pub fn progress(s: &str) -> Self {
        Self::info(s)
    }
    pub fn banner(title: &str, subtitle: &str) -> Self {
        Self { kind: ToastKind::Banner { subtitle: subtitle.into() }, text: title.into() }
    }
}

/// Which panel the game shows over the world (with its [`crate::states::PlayState`]).
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OpenPanel {
    #[default]
    None,
    /// the game menu (backpack, skills, ...)
    Menu,
    /// the shipping bin
    Bin,
    /// "go to bed?"
    Sleep,
    /// talking with someone
    Talk(crate::game::village::Npc),
    /// at a shop's counter
    Shop(crate::game::shop::ShopId),
    /// the notice board on the square
    Board,
    /// the mine's lift: which floor?
    Lift,
    /// cooking in the kitchen
    Cook,
    /// a chest on the farm
    Chest(crate::game::farm::Tile),
}

/// The whole screen going dark and light again.
#[derive(Resource, Default)]
pub struct ScreenFade {
    pub t: f32,
    pub max: f32,
}

impl ScreenFade {
    pub fn start(&mut self, dur: f32) {
        self.t = 0.0;
        self.max = dur;
    }
    pub fn alpha(&self) -> f32 {
        if self.max <= 0.0 || self.t >= self.max {
            return 0.0;
        }
        let k = self.t / self.max;
        if k < 0.5 { k * 2.0 } else { (1.0 - k) * 2.0 }
    }
}

#[derive(Component)]
struct FadeOverlay;

fn spawn_fade(mut commands: Commands) {
    commands.spawn((
        Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
        GlobalZIndex(1000),
        FadeOverlay,
        Pickable::IGNORE,
    ));
}

fn update_fade(time: Res<Time<Real>>, mut fade: ResMut<ScreenFade>, mut q: Query<&mut BackgroundColor, With<FadeOverlay>>) {
    if fade.max > 0.0 && fade.t < fade.max {
        fade.t += time.delta_secs();
    }
    let a = fade.alpha();
    for mut bg in &mut q {
        if (bg.0.alpha() - a).abs() > 1e-3 {
            bg.0 = Color::srgba(0.05, 0.03, 0.08, a);
        }
    }
}

// ---------------------------------------------------------------- toasts

#[derive(Component)]
struct ToastList;

#[derive(Component)]
struct BannerBox;

#[derive(Component)]
struct ToastLife {
    t: f32,
    max: f32,
}

fn spawn_toast_roots(mut commands: Commands) {
    // (one column: the short messages, and under them the banner, so the two never lie over each other)
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, top: px(92), width: percent(100), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(10), ..default() },
            GlobalZIndex(500),
            Pickable::IGNORE,
            ToastRoot,
        ))
        .with_children(|p| {
            p.spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(6), ..default() }, Pickable::IGNORE, ToastList));
            p.spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() }, Pickable::IGNORE, BannerBox));
        });
}

fn show_toasts(
    mut commands: Commands,
    mut toasts: MessageReader<Toast>,
    ga: Res<GameAssets>,
    list: Query<(Entity, Option<&Children>), With<ToastList>>,
    banner: Query<(Entity, Option<&Children>), With<BannerBox>>,
    texts: Query<&Children>,
    same: Query<&Text>,
) {
    let Ok((list_e, kids)) = list.single() else {
        toasts.clear();
        return;
    };
    let mut count = kids.map(|k| k.len()).unwrap_or(0);
    let mut last: Vec<String> = Vec::new();
    // (the oldest toasts still standing, removed in order when the list is full)
    let mut oldest: std::collections::VecDeque<Entity> = kids.map(|k| k.iter().collect()).unwrap_or_default();
    let mut added: std::collections::VecDeque<Entity> = Default::default();
    if let Some(k) = kids {
        for c in k.iter() {
            if let Ok(ch) = texts.get(c) {
                for t in ch.iter() {
                    if let Ok(t) = same.get(t) {
                        last.push(t.0.clone());
                    }
                }
            }
        }
    }
    for t in toasts.read() {
        match &t.kind {
            ToastKind::Banner { subtitle } => {
                let Ok((b, old)) = banner.single() else { continue };
                if let Some(old) = old {
                    for c in old.iter() {
                        commands.entity(c).despawn();
                    }
                }
                commands.entity(b).with_children(|p| {
                    p.spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            padding: UiRect::axes(px(34), px(14)),
                            border: UiRect::all(px(2.5)),
                            border_radius: BorderRadius::all(px(18)),
                            row_gap: px(4),
                            ..default()
                        },
                        BackgroundColor(WOOD),
                        BorderColor::all(HONEY),
                        ToastLife { t: 0.0, max: 3.4 },
                        Pickable::IGNORE,
                    ))
                    .with_children(|p| {
                        p.spawn(text(&ga, t.text.clone(), FontKind::Title, 30.0, HONEY_HI));
                        if !subtitle.is_empty() {
                            p.spawn(text(&ga, subtitle.clone(), FontKind::Body, 18.0, CREAM));
                        }
                    });
                });
            }
            _ => {
                // (the same words again while they still stand there are not repeated)
                if last.contains(&t.text) {
                    continue;
                }
                last.push(t.text.clone());
                if count >= 4 {
                    if let Some(first) = oldest.pop_front().or_else(|| added.pop_front()) {
                        commands.entity(first).despawn();
                    }
                    count -= 1;
                }
                count += 1;
                let (bg, col) = match t.kind {
                    ToastKind::Error => (Color::srgba(0.42, 0.12, 0.1, 0.92), Color::srgb(1.0, 0.9, 0.85)),
                    _ => (WOOD_SOFT, CREAM),
                };
                let mut new_e = None;
                commands.entity(list_e).with_children(|p| {
                    new_e = Some(p.spawn((
                        Node { padding: UiRect::axes(px(16), px(7)), border_radius: BorderRadius::all(px(12)), max_width: px(620), ..default() },
                        BackgroundColor(bg),
                        ToastLife { t: 0.0, max: if t.kind == ToastKind::Error { 3.2 } else { 2.8 } },
                        Pickable::IGNORE,
                    ))
                    .with_children(|p| {
                        p.spawn(text(&ga, t.text.clone(), FontKind::Ui, 17.0, col));
                    })
                    .id());
                });
                added.extend(new_e);
            }
        }
    }
}

/// The messages wait while a page of the tale is read (they would lie over it), and show afterwards.
#[derive(Component)]
struct ToastRoot;

fn age_toasts(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut q: Query<(Entity, &mut ToastLife, &mut UiTransform)>,
    play: Option<Res<State<crate::states::PlayState>>>,
    mut root: Query<&mut Visibility, With<ToastRoot>>,
) {
    let reading = play.is_some_and(|p| *p.get() == crate::states::PlayState::Story);
    for mut v in &mut root {
        let want = if reading { Visibility::Hidden } else { Visibility::Inherited };
        if *v != want {
            *v = want;
        }
    }
    if reading {
        return;
    }
    for (e, mut life, mut tf) in &mut q {
        life.t += time.delta_secs();
        let k = life.t / life.max;
        if k >= 1.0 {
            commands.entity(e).despawn();
            continue;
        }
        // (a little pop in, and away upward at the end)
        let s = if life.t < 0.15 { 0.85 + life.t } else { 1.0 };
        tf.scale = Vec2::splat(s);
        tf.translation = Val2::px(0.0, if k > 0.85 { -(k - 0.85) * 120.0 } else { 0.0 });
    }
}

fn clear_toasts(mut commands: Commands, q: Query<Entity, With<ToastLife>>) {
    for e in &q {
        commands.entity(e).despawn();
    }
}

/// Big panels shrink to fit a small screen, keeping their layout.
fn fit_panels(windows: Query<&Window, With<bevy::window::PrimaryWindow>>, mut q: Query<(&ComputedNode, &mut UiTransform, Has<theme::GrowPanel>), With<theme::FitPanel>>) {
    let Ok(w) = windows.single() else { return };
    let avail = w.physical_size().as_vec2() - Vec2::splat(12.0 * w.scale_factor());
    for (node, mut tf, grow) in &mut q {
        let size = node.size();
        if size.min_element() <= 0.0 {
            continue;
        }
        let s = (avail.x / size.x).min(avail.y / size.y).min(if grow { 1.6 } else { 1.0 });
        if (tf.scale.x - s).abs() > 1e-3 {
            tf.scale = Vec2::splat(s);
        }
    }
}

/// How much money, as the HUD writes it.
pub fn money(m: u64) -> String {
    let s = m.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    out + " T"
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Toast>()
            .init_resource::<ScreenFade>()
            .init_resource::<OpenPanel>()
            .init_resource::<icons::Icons>()
            .add_systems(Startup, (spawn_fade, spawn_toast_roots))
            .add_systems(Update, (update_fade, fit_panels, show_toasts.run_if(resource_exists::<GameAssets>), age_toasts).chain())
            .add_systems(OnExit(crate::states::AppState::Playing), clear_toasts)
            .add_plugins((hud::HudPlugin, menu::MenuPlugin, panels::PanelsPlugin, talk::TalkPlugin, title::TitlePlugin, pages::PagesPlugin, tracker::TrackerPlugin));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn money_has_dots() {
        assert_eq!(super::money(0), "0 T");
        assert_eq!(super::money(1500), "1.500 T");
        assert_eq!(super::money(1234567), "1.234.567 T");
    }
}
