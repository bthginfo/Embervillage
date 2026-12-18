//! What stands over the world while playing: the clock and the date (top right), the money, the energy bar, the
//! hotbar (bottom middle), what the buttons would do now, the name of the place. On a touch screen the buttons are
//! big round buttons themselves (and the hotbar's places are tapped).

use super::icons::Icons;
use super::theme::*;
use crate::assets::GameAssets;
use crate::game::{Game, Weather, HOTBAR};
use crate::input::{Btn, Controls, Device};
use crate::player::Prompt;
use crate::states::{AppState, PlayState};
use crate::touch::TouchBtn;
use crate::world::CurrentZone;
use bevy::prelude::*;

/// Part of the HUD: hidden while a panel is open.
#[derive(Component)]
pub struct HudPart;

#[derive(Component)]
struct ClockText;
#[derive(Component)]
struct DateText;
#[derive(Component)]
struct WeatherText;
#[derive(Component)]
struct MoneyText;
/// the story step being worked on, under the money
#[derive(Component)]
struct GoalText;
#[derive(Component)]
struct EnergyFill;
#[derive(Component)]
struct EnergyLabel;

#[derive(Component)]
struct HealthBox;

#[derive(Component)]
struct HealthFill;

fn health_bar(game: Res<Game>, mut boxes: Query<&mut Node, (With<HealthBox>, Without<HealthFill>)>, mut fills: Query<&mut Node, With<HealthFill>>) {
    if !game.is_changed() {
        return;
    }
    let show = game.mine.floor > 0 || game.health < game.max_health - 0.5;
    for mut n in &mut boxes {
        let d = if show { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
    }
    let k = (game.health / game.max_health.max(1.0)).clamp(0.0, 1.0) * 100.0;
    for mut n in &mut fills {
        if n.width != percent(k) {
            n.width = percent(k);
        }
    }
}
#[derive(Component)]
struct SlotFrame(usize);
#[derive(Component)]
struct SlotIcon(usize);
#[derive(Component)]
struct SlotCount(usize);
#[derive(Component)]
struct HandName;
#[derive(Component)]
struct ZoneLabel {
    t: f32,
}
/// A hint of what a button does now (A, X, Y): shown only when it does something.
#[derive(Component)]
struct Hint(Btn);
#[derive(Component)]
struct HintText(Btn);
/// Shown only with a touch screen / only without one.
#[derive(Component)]
struct TouchOnly;
#[derive(Component)]
struct PadOnly;

/// The device the HUD was last laid out for.
#[derive(Resource, Default)]
struct HudDevice(Option<bool>);

fn touch_mode(controls: &Controls) -> bool {
    controls.device == Device::Touch || crate::platform::is_phone()
}

fn spawn_hud(mut commands: Commands, ga: Res<GameAssets>) {
    let root = commands
        .spawn((
            Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
            HudPart,
        ))
        .id();
    commands.entity(root).with_children(|root| {
        crate::touch::spawn_stick(root);
        // ---- top right: date, clock, weather, money
        root.spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(12),
                right: px(12),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::End,
                padding: UiRect::axes(px(16), px(10)),
                row_gap: px(2),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(14)),
                min_width: px(190),
                ..default()
            },
            BackgroundColor(WOOD),
            BorderColor::all(HONEY.with_alpha(0.8)),
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            p.spawn((text(&ga, "", FontKind::Ui, 16.0, CREAM_DIM), DateText));
            p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(10), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                r.spawn((text(&ga, "", FontKind::Ui, 15.0, SKY), WeatherText));
                r.spawn((text(&ga, "", FontKind::Title, 28.0, CREAM), ClockText));
            });
            p.spawn((
                Node { margin: UiRect::top(px(4)), padding: UiRect::axes(px(10), px(2)), border_radius: BorderRadius::all(px(8)), ..default() },
                BackgroundColor(WOOD_DEEP),
            ))
            .with_children(|m| {
                m.spawn((text(&ga, "", FontKind::Bold, 19.0, HONEY_HI), MoneyText));
            });
            p.spawn((text(&ga, "", FontKind::Ui, 14.0, CREAM_DIM), Node { max_width: px(260), margin: UiRect::top(px(2)), ..default() }, GoalText));
        });
        // ---- the name of the place, top middle
        root.spawn((Node { position_type: PositionType::Absolute, top: px(16), width: percent(100), justify_content: JustifyContent::Center, ..default() }, Pickable::IGNORE))
            .with_children(|p| {
                p.spawn((text(&ga, "", FontKind::Title, 24.0, CREAM), over_world(), ZoneLabel { t: 0.0 }));
            });
        // ---- energy, right edge
        root.spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(16),
                bottom: px(108),
                width: px(26),
                height: px(170),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(10)),
                flex_direction: FlexDirection::ColumnReverse,
                padding: UiRect::all(px(3)),
                ..default()
            },
            BackgroundColor(WOOD_DEEP),
            BorderColor::all(HONEY.with_alpha(0.8)),
            Pickable::IGNORE,
            PadOnly,
        ))
        .with_children(|p| {
            p.spawn((Node { width: percent(100), height: percent(100), border_radius: BorderRadius::all(px(6)), ..default() }, BackgroundColor(ENERGY), EnergyFill));
        });
        // ---- health: only shown when hurt or below the earth
        root.spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(16),
                top: px(132),
                width: px(180),
                height: px(16),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(8)),
                padding: UiRect::all(px(2)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(WOOD_DEEP),
            BorderColor::all(BERRY.with_alpha(0.8)),
            Pickable::IGNORE,
            HealthBox,
        ))
        .with_children(|p| {
            p.spawn((Node { width: percent(100), height: percent(100), border_radius: BorderRadius::all(px(5)), ..default() }, BackgroundColor(HP_FILL), HealthFill));
        });
        root.spawn((Node { position_type: PositionType::Absolute, right: px(8), bottom: px(84), width: px(44), justify_content: JustifyContent::Center, ..default() }, Pickable::IGNORE, PadOnly))
            .with_children(|p| {
                p.spawn((text(&ga, "E", FontKind::Bold, 15.0, ENERGY), over_world(), EnergyLabel));
            });
        // ---- the hotbar, bottom middle
        root.spawn((
            Node { position_type: PositionType::Absolute, bottom: px(10), width: percent(100), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(4), ..default() },
            Pickable::IGNORE,
        ))
        .with_children(|col| {
            col.spawn((text(&ga, "", FontKind::Bold, 17.0, CREAM), over_world(), HandName));
            col.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: px(4),
                    padding: UiRect::all(px(5)),
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::all(px(14)),
                    ..default()
                },
                BackgroundColor(WOOD),
                BorderColor::all(HONEY.with_alpha(0.75)),
            ))
            .with_children(|bar| {
                for i in 0..HOTBAR {
                    bar.spawn((
                        Node {
                            width: px(54),
                            height: px(54),
                            border: UiRect::all(px(2)),
                            border_radius: BorderRadius::all(px(9)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(WOOD_DEEP),
                        BorderColor::all(Color::NONE),
                        UiTransform::default(),
                        SlotFrame(i),
                        TouchBtn::Slot(i),
                    ))
                    .with_children(|s| {
                        s.spawn((ImageNode::default(), Node { width: px(44), height: px(44), ..default() }, Visibility::Hidden, SlotIcon(i), Pickable::IGNORE));
                        s.spawn((
                            Node { position_type: PositionType::Absolute, right: px(3), bottom: px(0), ..default() },
                            Pickable::IGNORE,
                        ))
                        .with_children(|c| {
                            c.spawn((text(&ga, "", FontKind::Bold, 14.0, CREAM), over_world(), SlotCount(i)));
                        });
                        s.spawn((Node { position_type: PositionType::Absolute, left: px(4), top: px(1), ..default() }, Pickable::IGNORE, PadOnly)).with_children(|c| {
                            c.spawn(text(&ga, if i == 9 { "0".to_string() } else { (i + 1).to_string() }, FontKind::Ui, 11.0, CREAM_DIM.with_alpha(0.7)));
                        });
                    });
                }
            });
        });
        // ---- what the buttons do (controller / keyboard), bottom right
        root.spawn((
            Node { position_type: PositionType::Absolute, right: px(58), bottom: px(112), flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: px(6), ..default() },
            Pickable::IGNORE,
            PadOnly,
        ))
        .with_children(|p| {
            for b in [Btn::Y, Btn::A, Btn::X] {
                p.spawn((Node { flex_direction: FlexDirection::Row, column_gap: px(8), align_items: AlignItems::Center, ..default() }, Visibility::Hidden, Hint(b)))
                    .with_children(|h| {
                        h.spawn((text(&ga, "", FontKind::Bold, 17.0, CREAM), over_world(), HintText(b)));
                        badge(h, &ga, b, Device::Gamepad, 28.0);
                    });
            }
        });
        // ---- touch: the big round buttons, bottom right, and the backpack's button top left
        root.spawn((Node { position_type: PositionType::Absolute, right: px(18), bottom: px(96), width: px(230), height: px(230), ..default() }, Pickable::IGNORE, TouchOnly))
            .with_children(|p| {
                for (b, x, y, size, col) in [(Btn::X, 120.0, 110.0, 104.0, LEAF), (Btn::A, 18.0, 118.0, 84.0, HONEY), (Btn::Y, 130.0, 6.0, 72.0, BERRY)] {
                    p.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(x),
                            top: px(y),
                            width: px(size),
                            height: px(size),
                            border: UiRect::all(px(3)),
                            border_radius: BorderRadius::MAX,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(col.with_alpha(0.55)),
                        BorderColor::all(CREAM.with_alpha(0.7)),
                        UiTransform::default(),
                        TouchBtn::Press(b),
                        Hint(b),
                    ))
                    .with_children(|c| {
                        c.spawn((text(&ga, "", FontKind::Bold, 15.0, Color::WHITE), over_world(), HintText(b), Pickable::IGNORE));
                    });
                }
            });
        root.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(14),
                top: px(12),
                padding: UiRect::axes(px(18), px(10)),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(14)),
                ..default()
            },
            BackgroundColor(WOOD),
            BorderColor::all(HONEY.with_alpha(0.8)),
            UiTransform::default(),
            TouchBtn::Press(Btn::Start),
            TouchOnly,
        ))
        .with_children(|p| {
            p.spawn((text(&ga, "Rucksack", FontKind::Bold, 18.0, CREAM), Pickable::IGNORE));
        });
        // (the energy for touch: a slim bar under the clock is enough)
        root.spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(12),
                top: px(132),
                width: px(190),
                height: px(16),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(8)),
                padding: UiRect::all(px(2)),
                ..default()
            },
            BackgroundColor(WOOD_DEEP),
            BorderColor::all(HONEY.with_alpha(0.8)),
            Pickable::IGNORE,
            TouchOnly,
        ))
        .with_children(|p| {
            p.spawn((Node { width: percent(100), height: percent(100), border_radius: BorderRadius::all(px(5)), ..default() }, BackgroundColor(ENERGY), EnergyFill));
        });
    });
    commands.insert_resource(HudDevice(None));
}

fn weather_word(w: Weather) -> &'static str {
    match w {
        Weather::Sun => "☀ Sonnig",
        Weather::Rain => "Regen",
        Weather::Snow => "Schnee",
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_hud(
    game: Res<Game>,
    mut texts: ParamSet<(
        Query<&mut Text, With<ClockText>>,
        Query<&mut Text, With<DateText>>,
        Query<&mut Text, With<WeatherText>>,
        Query<&mut Text, With<MoneyText>>,
        Query<(&mut Text, &SlotCount)>,
        Query<&mut Text, With<HandName>>,
        Query<(&mut Text, &mut TextColor), With<EnergyLabel>>,
        Query<&mut Text, With<GoalText>>,
    )>,
) {
    if !game.is_changed() {
        return;
    }
    let set = |t: &mut Text, s: String| {
        if t.0 != s {
            t.0 = s;
        }
    };
    for mut t in &mut texts.p0() {
        set(&mut t, game.clock_text());
    }
    for mut t in &mut texts.p1() {
        set(&mut t, format!("{} · Jahr {}", game.date_text(), game.year()));
    }
    for mut t in &mut texts.p2() {
        set(&mut t, weather_word(game.weather).into());
    }
    for mut t in &mut texts.p3() {
        set(&mut t, super::money(game.money));
    }
    for (mut t, c) in &mut texts.p4() {
        let s = game.inv.slots.get(c.0).copied().flatten().filter(|s| s.count > 1 || s.item.stack() > 1).map(|s| s.count.to_string()).unwrap_or_default();
        let s = if c.0 < game.inv.slots.len() && game.inv.slots[c.0].is_some_and(|s| s.item == crate::game::items::Item::WateringCan) { format!("{}", game.water) } else { s };
        set(&mut t, s);
    }
    for mut t in &mut texts.p5() {
        let s = game.in_hand().map(|s| {
            let lvl = game.tools.of(s.item);
            if s.item.is_tool() && lvl > 0 { crate::game::tool_full_name(s.item, lvl) } else { s.item.name().to_string() }
        });
        set(&mut t, s.unwrap_or_default());
    }
    let goal = match (crate::game::quests::STORY.get(game.quests.story), game.story_progress()) {
        (Some(s), _) if game.quests.story_ready => format!("{} – zu {} gehen", s.title, s.giver.name()),
        (Some(s), Some((a, b))) if b > 1 => format!("{} ({}/{})", s.title, a.min(b), b),
        (Some(s), _) => s.title.to_string(),
        _ => String::new(),
    };
    for mut t in &mut texts.p7() {
        set(&mut t, goal.clone());
    }
    let k = (game.energy / game.max_energy.max(1.0)).clamp(0.0, 1.0);
    let col = if k < 0.15 { RED } else if k < 0.35 { HONEY } else { ENERGY };
    for (mut t, mut c) in &mut texts.p6() {
        set(&mut t, format!("{:.0}", game.energy.max(0.0)));
        c.0 = col;
    }
}

/// The energy bars: the tall one fills upward, the wide one to the right.
fn energy_bars(game: Res<Game>, mut fills: Query<(&mut Node, &mut BackgroundColor, &ChildOf), With<EnergyFill>>, parents: Query<&Node, Without<EnergyFill>>) {
    if !game.is_changed() {
        return;
    }
    let k = (game.energy / game.max_energy.max(1.0)).clamp(0.0, 1.0);
    let col = if k < 0.15 { RED } else if k < 0.35 { HONEY } else { ENERGY };
    let k = k * 100.0;
    for (mut n, mut bg, parent) in &mut fills {
        bg.0 = col;
        let tall = parents.get(parent.parent()).is_ok_and(|p| p.width == px(26));
        let (w, h) = if tall { (percent(100), percent(k)) } else { (percent(k), percent(100)) };
        if n.width != w {
            n.width = w;
        }
        if n.height != h {
            n.height = h;
        }
    }
}

fn update_slots(game: Res<Game>, mut icons: ResMut<Icons>, mut images: ResMut<Assets<Image>>, mut frames: Query<(&SlotFrame, &mut BorderColor, &mut BackgroundColor)>, mut imgs: Query<(&SlotIcon, &mut ImageNode, &mut Visibility)>) {
    if !game.is_changed() {
        return;
    }
    for (f, mut b, mut bg) in &mut frames {
        let sel = f.0 == game.selected;
        *b = BorderColor::all(if sel { HONEY_HI } else { Color::NONE });
        bg.0 = if sel { Color::srgba(0.5, 0.34, 0.16, 0.95) } else { WOOD_DEEP };
    }
    for (s, mut img, mut vis) in &mut imgs {
        match game.inv.slots.get(s.0).copied().flatten() {
            Some(st) => {
                let h = icons.get(&mut images, st.item);
                if img.image != h {
                    img.image = h;
                }
                *vis = Visibility::Inherited;
            }
            None => *vis = Visibility::Hidden,
        }
    }
}

fn update_hints(prompt: Res<Prompt>, controls: Res<Controls>, mut hints: Query<(&Hint, &mut Visibility, Has<TouchBtn>)>, mut texts: Query<(&HintText, &mut Text)>) {
    if !prompt.is_changed() && !controls.is_changed() {
        return;
    }
    let get = |b: Btn| match b {
        Btn::A => prompt.a.clone(),
        Btn::X => prompt.x.clone(),
        Btn::Y => prompt.y.clone(),
        _ => None,
    };
    for (h, mut vis, touch) in &mut hints {
        // (the touch buttons always stand there, so a thumb finds them; the others only when they do something)
        let v = if touch || get(h.0).is_some() { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != v {
            *vis = v;
        }
    }
    for (h, mut t) in &mut texts {
        let s = get(h.0).unwrap_or_else(|| match h.0 {
            Btn::X => "Benutzen".into(),
            Btn::A => "Aktion".into(),
            _ => "Essen".into(),
        });
        if t.0 != s {
            t.0 = s;
        }
    }
}

/// The HUD follows the device: round buttons for a finger, hints for a controller or keyboard.
fn device_layout(controls: Res<Controls>, mut dev: ResMut<HudDevice>, mut touch: Query<&mut Node, (With<TouchOnly>, Without<PadOnly>)>, mut pad: Query<&mut Node, (With<PadOnly>, Without<TouchOnly>)>) {
    let t = touch_mode(&controls);
    if dev.0 == Some(t) {
        return;
    }
    dev.0 = Some(t);
    for mut n in &mut touch {
        n.display = if t { Display::Flex } else { Display::None };
    }
    for mut n in &mut pad {
        n.display = if t { Display::None } else { Display::Flex };
    }
}

/// The HUD is hidden while a panel is open (and in the night).
fn hud_visibility(play: Res<State<PlayState>>, mut q: Query<&mut Visibility, (With<HudPart>, Without<crate::touch::StickBase>, Without<crate::touch::StickKnob>)>) {
    let v = if *play.get() == PlayState::World { Visibility::Inherited } else { Visibility::Hidden };
    for mut vis in &mut q {
        if *vis != v {
            *vis = v;
        }
    }
}

/// The name of a new place shows for a while when the player walks into it.
fn zone_name(time: Res<Time<Real>>, zone: Res<CurrentZone>, mut q: Query<(&mut Text, &mut TextColor, &mut ZoneLabel, &mut TextShadow)>) {
    let Ok((mut t, mut c, mut z, mut sh)) = q.single_mut() else { return };
    if zone.is_changed() {
        let name = zone.0.name();
        if t.0 != name {
            t.0 = name.to_string();
            z.t = 0.0;
        }
    }
    z.t += time.delta_secs();
    let a = if z.t < 3.0 { 1.0 } else { (1.0 - (z.t - 3.0) / 1.2).max(0.0) };
    c.0 = CREAM.with_alpha(a);
    // (the shadow fades with it: else a dark ghost of the name stays behind)
    sh.color = Color::srgba(0.0, 0.0, 0.0, 0.95 * a);
}

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HudDevice>()
            .add_systems(OnEnter(AppState::Playing), spawn_hud)
            .add_systems(Update, (device_layout, update_hud, energy_bars, health_bar, update_slots, update_hints, hud_visibility, zone_name).run_if(in_state(AppState::Playing)));
    }
}
