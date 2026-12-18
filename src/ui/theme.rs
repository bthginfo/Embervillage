//! Visual language: warm wooden panels with honey rims, cream text, rounded corners, friendly serif type.

use crate::assets::GameAssets;
use crate::input::{Btn, Device};
use bevy::prelude::*;

// (cosy: warm wood panels, cream paper, soft green and honey accents)
pub const WOOD: Color = Color::srgba(0.27, 0.17, 0.10, 0.94);
pub const WOOD_SOFT: Color = Color::srgba(0.33, 0.22, 0.13, 0.86);
pub const WOOD_DEEP: Color = Color::srgba(0.17, 0.10, 0.06, 0.97);
pub const CREAM: Color = Color::srgb(0.98, 0.94, 0.84);
pub const CREAM_DIM: Color = Color::srgb(0.82, 0.76, 0.64);
pub const PAPER: Color = Color::srgba(0.96, 0.91, 0.79, 0.97);
pub const INK: Color = Color::srgb(0.24, 0.16, 0.10);
pub const MUTED: Color = Color::srgb(0.6, 0.55, 0.5);
pub const HONEY: Color = Color::srgb(0.93, 0.70, 0.27);
pub const HONEY_HI: Color = Color::srgb(1.0, 0.86, 0.52);
pub const LEAF: Color = Color::srgb(0.47, 0.76, 0.33);
pub const SKY: Color = Color::srgb(0.48, 0.74, 0.95);
pub const BERRY: Color = Color::srgb(0.88, 0.32, 0.36);
pub const RED: Color = Color::srgb(0.86, 0.24, 0.2);
pub const GREEN: Color = Color::srgb(0.4, 0.82, 0.36);
pub const ENERGY: Color = Color::srgb(0.98, 0.78, 0.2);
pub const HP_FILL: Color = Color::srgb(0.88, 0.3, 0.3);
// (the names Emberwake's code knew: the diagnosis kit uses them)
pub const GOLD: Color = HONEY;
pub const GOLD_HI: Color = HONEY_HI;
pub const PARCH: Color = CREAM;
pub const PARCH_DIM: Color = CREAM_DIM;
pub const INDIGO: Color = WOOD;

pub fn font(ga: &GameAssets, kind: FontKind, size: f32) -> TextFont {
    let f = match kind {
        FontKind::Title => ga.font_title.clone(),
        FontKind::Body => ga.font_body.clone(),
        FontKind::Ui => ga.font_ui.clone(),
        FontKind::Bold => ga.font_bold.clone(),
    };
    // (read from across the room on a TV or a projector, and on a phone's small screen: never smaller than this)
    let size = if crate::platform::is_tv() {
        size.max(16.0)
    } else if crate::platform::is_phone() {
        size.max(13.5)
    } else {
        size
    };
    TextFont { font: f.into(), font_size: FontSize::Px(size), ..default() }
}

/// A dark edge under text that stands on the world itself (no panel behind it), so that it reads on sand and sky.
pub fn over_world() -> TextShadow {
    TextShadow { offset: Vec2::new(1.5, 1.5), color: Color::srgba(0.0, 0.0, 0.0, 0.95) }
}

#[derive(Clone, Copy)]
pub enum FontKind {
    Title,
    Body,
    Ui,
    Bold,
}

pub fn text(ga: &GameAssets, s: impl Into<String>, kind: FontKind, size: f32, color: Color) -> impl Bundle {
    (Text::new(s.into()), font(ga, kind, size), TextColor(color))
}

/// A panel that shrinks to fit a small screen (see `fit_panels`).
#[derive(Component)]
pub struct FitPanel;

/// A [`FitPanel`] that also grows to fill a screen larger than it (the game menu: on the phone it is laid out small
/// and shown enlarged).
#[derive(Component)]
pub struct GrowPanel;

pub fn panel(width: Val, height: Val) -> impl Bundle {
    (
        FitPanel,
        UiTransform::default(),
        Node {
            width,
            height,
            padding: UiRect::all(px(14)),
            border: UiRect::all(px(2.5)),
            border_radius: BorderRadius::all(px(16)),
            flex_direction: FlexDirection::Column,
            ..default()
        },
        BackgroundColor(WOOD),
        BorderColor::all(HONEY.with_alpha(0.8)),
        BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.55), px(0), px(4), px(0), px(14)),
    )
}

pub fn rim(color: Color) -> BorderColor {
    BorderColor::all(color)
}

/// Xbox-style button badge colours.
pub fn btn_color(b: Btn) -> Color {
    match b {
        Btn::A => Color::srgb(0.35, 0.72, 0.2),
        Btn::B => Color::srgb(0.85, 0.2, 0.18),
        Btn::X => Color::srgb(0.2, 0.45, 0.9),
        Btn::Y => Color::srgb(0.95, 0.75, 0.15),
        _ => Color::srgb(0.25, 0.22, 0.3),
    }
}

pub fn btn_label(b: Btn, device: Device) -> &'static str {
    match device {
        Device::Gamepad | Device::Touch => match b {
            Btn::A => "A",
            Btn::B => "B",
            Btn::X => "X",
            Btn::Y => "Y",
            Btn::LB => "LB",
            Btn::RB => "RB",
            Btn::LT => "LT",
            Btn::RT => "RT",
            Btn::L3 => "L3",
            Btn::R3 => "R3",
            Btn::Start => "Menü",
            Btn::Select => "Karte",
            Btn::Up => "↑",
            Btn::Down => "↓",
            Btn::Left => "←",
            Btn::Right => "→",
        },
        Device::Keyboard => match b {
            Btn::A => "E",
            Btn::B => "Esc",
            Btn::X => "J",
            Btn::Y => "K",
            Btn::LB => "Q",
            Btn::RB => "R",
            Btn::LT => "Z",
            Btn::RT => "X",
            Btn::L3 => "F",
            Btn::R3 => "V",
            Btn::Start => "I",
            Btn::Select => "M",
            Btn::Up => "↑",
            Btn::Down => "↓",
            Btn::Left => "←",
            Btn::Right => "→",
        },
    }
}

/// Spawn a button badge as child content.
pub fn badge(parent: &mut ChildSpawnerCommands, ga: &GameAssets, b: Btn, device: Device, size: f32) {
    let round = matches!(b, Btn::A | Btn::B | Btn::X | Btn::Y) && device == Device::Gamepad;
    let label = btn_label(b, device);
    let w = if round { size } else { (size * 0.55 * label.chars().count() as f32 + size * 0.5).max(size) };
    parent
        .spawn((
            Node {
                width: px(w),
                height: px(size),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(px(1.5)),
                border_radius: if round { BorderRadius::MAX } else { BorderRadius::all(px(size * 0.3)) },
                ..default()
            },
            BackgroundColor(if device == Device::Gamepad { btn_color(b) } else { Color::srgb(0.32, 0.22, 0.14) }),
            BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.35)),
        ))
        .with_children(|p| {
            p.spawn(text(ga, label, FontKind::Bold, size * 0.58, Color::WHITE));
        });
}

/// "A Auswählen  B Zurück" style hint row. Every hint is also a button: tapping it presses that button (on the
/// phone the hints are drawn as plain buttons, without the controller's marks).
pub fn hint_row(parent: &mut ChildSpawnerCommands, ga: &GameAssets, device: Device, hints: &[(Btn, &str)]) {
    let touch = device == Device::Touch || crate::platform::is_phone();
    parent
        .spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(if touch { 10 } else { 18 }), align_items: AlignItems::Center, flex_wrap: FlexWrap::NoWrap, flex_shrink: 0.0, ..default() })
        .with_children(|row| {
            for (b, label) in hints {
                if touch {
                    let primary = *b == Btn::A;
                    let arrow = match b {
                        Btn::Left => "◀  ",
                        Btn::Right => "▶  ",
                        Btn::Up => "▲  ",
                        Btn::Down => "▼  ",
                        _ => "",
                    };
                    row.spawn((
                        Node {
                            padding: UiRect::axes(px(16), px(9)),
                            border: UiRect::all(px(1.5)),
                            border_radius: BorderRadius::all(px(20)),
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(if primary { Color::srgba(0.55, 0.36, 0.12, 0.95) } else { Color::srgba(0.22, 0.14, 0.08, 0.92) }),
                        BorderColor::all(if primary { GOLD_HI } else { GOLD.with_alpha(0.6) }),
                        crate::touch::Tappable::Press(*b),
                    ))
                    .with_children(|h| {
                        h.spawn(text(ga, format!("{arrow}{label}"), FontKind::Bold, 16.0, if primary { GOLD_HI } else { PARCH }));
                    });
                } else {
                    row.spawn((Node { flex_direction: FlexDirection::Row, column_gap: px(6), align_items: AlignItems::Center, ..default() }, crate::touch::Tappable::Press(*b)))
                        .with_children(|h| {
                            badge(h, ga, *b, device, 22.0);
                            h.spawn(text(ga, *label, FontKind::Ui, 16.0, PARCH_DIM));
                        });
                }
            }
        });
}


#[cfg(test)]
mod tests {
    /// Every character the game writes on screen is in its fonts (a missing one is just a gap, the ♥ of 0.1-3.0 was).
    /// Titles (Cinzel) only carry names and headings, so the three text fonts are checked.
    #[test]
    fn every_character_in_the_code_is_in_the_fonts() {
        let root = env!("CARGO_MANIFEST_DIR");
        let fonts: Vec<Vec<u8>> = ["Alegreya.ttf", "AlegreyaSans-Medium.ttf", "AlegreyaSans-Bold.ttf"].iter().map(|f| std::fs::read(format!("{root}/assets/fonts/{f}")).unwrap()).collect();
        let faces: Vec<ttf_parser::Face> = fonts.iter().map(|d| ttf_parser::Face::parse(d, 0).unwrap()).collect();
        let mut missing = Vec::new();
        let mut stack = vec![std::path::PathBuf::from(format!("{root}/src"))];
        while let Some(dir) = stack.pop() {
            for e in std::fs::read_dir(dir).unwrap() {
                let path = e.unwrap().path();
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                if path.extension().is_none_or(|x| x != "rs") {
                    continue;
                }
                for (i, line) in std::fs::read_to_string(&path).unwrap().lines().enumerate() {
                    let t = line.trim_start();
                    if t.starts_with("//") {
                        continue;
                    }
                    // (only what stands in quotes: a comment behind the code is not shown)
                    let mut quoted = false;
                    let mut prev = ' ';
                    for ch in line.chars() {
                        if ch == '"' && prev != '\\' {
                            quoted = !quoted;
                        } else if quoted && !ch.is_ascii() && faces.iter().any(|f| f.glyph_index(ch).is_none()) {
                            missing.push(format!("{}:{} {ch:?}", path.display(), i + 1));
                        }
                        prev = ch;
                    }
                }
            }
        }
        assert!(missing.is_empty(), "not in the fonts: {missing:?}");
    }
}
