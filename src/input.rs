//! Unified input layer.
//!
//! Every frame we fold gamepad (desktop gilrs or the Android JNI bridge), keyboard and mouse
//! into one [`Controls`] resource of *logical pad buttons*. Gameplay and UI systems only read
//! `Controls`, so the game behaves identically on every device and button prompts can follow the
//! last used device.

use bevy::input::gamepad::{GamepadRumbleIntensity, GamepadRumbleRequest};
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::prelude::*;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Btn {
    A,
    B,
    X,
    Y,
    LB,
    RB,
    LT,
    RT,
    L3,
    R3,
    Start,
    Select,
    Up,
    Down,
    Left,
    Right,
}

pub const ALL_BTNS: [Btn; 16] = [
    Btn::A,
    Btn::B,
    Btn::X,
    Btn::Y,
    Btn::LB,
    Btn::RB,
    Btn::LT,
    Btn::RT,
    Btn::L3,
    Btn::R3,
    Btn::Start,
    Btn::Select,
    Btn::Up,
    Btn::Down,
    Btn::Left,
    Btn::Right,
];

fn idx(b: Btn) -> usize {
    ALL_BTNS.iter().position(|x| *x == b).unwrap()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Device {
    #[default]
    Gamepad,
    Keyboard,
    /// a finger on the phone's screen (see `touch.rs`)
    Touch,
}

/// Menu navigation direction (with key-repeat).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Nav {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Resource, Default)]
pub struct Controls {
    down: [bool; 16],
    prev: [bool; 16],
    held_time: [f32; 16],
    /// Consumed presses are hidden from later readers this frame.
    consumed: [bool; 16],
    pub move_axis: Vec2,
    pub look_axis: Vec2,
    pub zoom: f32,
    pub device: Device,
    pub nav: Option<Nav>,
    nav_timer: f32,
    nav_dir: Option<Nav>,
    /// Keyboard number keys pressed this frame (ability slot 0..12: 1–9, 0, ß/-, ´/=) – desktop fallback.
    pub key_slot: Option<usize>,
    pub system_back: bool,
    pub any_pressed: bool,
    /// RB held as the shift to the third cluster of the bar (slots 9–12) since it went down: its release then neither
    /// picks a target nor lets one go
    pub rb_chord: bool,
    /// change to the next (1) or the one before (-1) of the three bars, asked this frame (the key ^, the touch button)
    pub bar_cycle: i32,
}

impl Controls {
    pub fn pressed(&self, b: Btn) -> bool {
        self.down[idx(b)]
    }
    pub fn just_pressed(&self, b: Btn) -> bool {
        let i = idx(b);
        self.down[i] && !self.prev[i] && !self.consumed[i]
    }
    pub fn just_released(&self, b: Btn) -> bool {
        let i = idx(b);
        !self.down[i] && self.prev[i]
    }
    pub fn held_for(&self, b: Btn) -> f32 {
        self.held_time[idx(b)]
    }
    /// Virtual press (autotest / touch).
    pub fn force(&mut self, b: Btn) {
        self.down[idx(b)] = true;
    }
    /// A fresh press this frame (the second player's hero, left to itself, presses its buttons so).
    pub fn tap(&mut self, b: Btn) {
        let i = idx(b);
        self.down[i] = true;
        self.prev[i] = false;
        self.consumed[i] = false;
    }
    pub fn consume(&mut self, b: Btn) {
        self.consumed[idx(b)] = true;
    }
    pub fn take(&mut self, b: Btn) -> bool {
        if self.just_pressed(b) {
            self.consume(b);
            true
        } else {
            false
        }
    }
    pub fn take_nav(&mut self) -> Option<Nav> {
        self.nav.take()
    }
    /// "Confirm" in menus.
    pub fn confirm(&mut self) -> bool {
        self.take(Btn::A)
    }
    /// "Back" in menus (B, Esc, Android back gesture).
    pub fn back(&mut self) -> bool {
        if self.system_back {
            self.system_back = false;
            return true;
        }
        self.take(Btn::B)
    }
}

/// Request a rumble on all pads (desktop) / last used pad (Android).
#[derive(Message, Clone, Copy)]
pub struct Rumble {
    pub ms: u32,
    pub strength: f32,
}

/// One frame of what a player holds: the game's buttons, the sticks (past their dead zones), and the keyboard's arrows
/// for the menus.
#[derive(Clone, Copy, Default, Debug)]
pub struct Frame {
    pub down: [bool; 16],
    pub mv: Vec2,
    pub look: Vec2,
    /// the menus' arrows held besides the d-pad and the stick (the keyboard's): up, down, left, right
    pub nav_keys: [bool; 4],
}

impl Frame {
    pub fn press(&mut self, b: Btn) {
        self.down[idx(b)] = true;
    }
}

/// Read one controller into a frame by the game's mapping (A B X Y, the shoulders and triggers, the sticks' clicks,
/// Start and Select, the d-pad). Whether it was in use this frame.
pub fn read_pad(pad: &Gamepad, f: &mut Frame) -> bool {
    let l = pad.left_stick();
    let r = pad.right_stick();
    if l.length() > 0.15 {
        f.mv = l;
    }
    if r.length() > 0.12 {
        f.look = r;
    }
    let map = [
        (GamepadButton::South, Btn::A),
        (GamepadButton::East, Btn::B),
        (GamepadButton::West, Btn::X),
        (GamepadButton::North, Btn::Y),
        (GamepadButton::LeftTrigger, Btn::LB),
        (GamepadButton::RightTrigger, Btn::RB),
        (GamepadButton::LeftThumb, Btn::L3),
        (GamepadButton::RightThumb, Btn::R3),
        (GamepadButton::Start, Btn::Start),
        (GamepadButton::Select, Btn::Select),
        (GamepadButton::DPadUp, Btn::Up),
        (GamepadButton::DPadDown, Btn::Down),
        (GamepadButton::DPadLeft, Btn::Left),
        (GamepadButton::DPadRight, Btn::Right),
    ];
    for (gb, b) in map {
        if pad.pressed(gb) {
            f.press(b);
        }
    }
    let lt = pad.get(GamepadButton::LeftTrigger2).unwrap_or(0.0);
    let rt = pad.get(GamepadButton::RightTrigger2).unwrap_or(0.0);
    if lt > 0.35 || pad.pressed(GamepadButton::LeftTrigger2) {
        f.press(Btn::LT);
    }
    if rt > 0.35 || pad.pressed(GamepadButton::RightTrigger2) {
        f.press(Btn::RT);
    }
    pad.get_pressed().next().is_some() || l.length() > 0.3 || r.length() > 0.3
}

impl Controls {
    /// Take in this frame: what is newly pressed (nothing consumed yet), how long each button is held, the sticks, and
    /// the menus' arrows with their repeat (a first step at once, then after a pause one every few hundredths).
    pub fn advance(&mut self, f: &Frame, dt: f32) {
        self.prev = self.down;
        self.consumed = [false; 16];
        for i in 0..16 {
            if f.down[i] {
                self.held_time[i] += dt;
            } else {
                self.held_time[i] = 0.0;
            }
        }
        self.down = f.down;
        self.move_axis = f.mv.clamp_length_max(1.0);
        self.look_axis = f.look;
        self.any_pressed = (0..16).any(|i| self.down[i] && !self.prev[i]);
        let now = &f.down;
        let mv = f.mv;
        let mut dir = None;
        let up = now[idx(Btn::Up)] || f.nav_keys[0] || mv.y > 0.6;
        let down = now[idx(Btn::Down)] || f.nav_keys[1] || mv.y < -0.6;
        let left = now[idx(Btn::Left)] || f.nav_keys[2] || mv.x < -0.6;
        let right = now[idx(Btn::Right)] || f.nav_keys[3] || mv.x > 0.6;
        if up {
            dir = Some(Nav::Up);
        } else if down {
            dir = Some(Nav::Down);
        } else if left {
            dir = Some(Nav::Left);
        } else if right {
            dir = Some(Nav::Right);
        }
        self.nav = None;
        if dir != self.nav_dir {
            self.nav_dir = dir;
            self.nav = dir;
            self.nav_timer = 0.38;
        } else if dir.is_some() {
            self.nav_timer -= dt;
            if self.nav_timer <= 0.0 {
                self.nav = dir;
                self.nav_timer = 0.085;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn gather_input(
    mut c: ResMut<Controls>,
    // (the clock that runs on in menus: on the game's own, which stands still there, a held direction never repeated)
    time: Res<Time<Real>>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    mouse_scroll: Res<AccumulatedMouseScroll>,
    gamepads: Query<(Entity, &Gamepad)>,
) {
    let dt = time.delta_secs();
    let mut f = Frame::default();
    let mut pad_active = false;

    let menu2 = false;
    for (_pe, pad) in &gamepads {
        if read_pad(pad, &mut f) {
            pad_active = true;
        }
    }

    // Keyboard / mouse fallback (desktop development & testing).
    let mut kb_active = false;
    let mut look_extra = Vec2::ZERO;
    if !menu2 {
        let k = |code: KeyCode, b: Btn, f: &mut Frame| {
            if keys.pressed(code) {
                f.press(b);
            }
        };
        k(KeyCode::Space, Btn::A, &mut f);
        k(KeyCode::KeyE, Btn::A, &mut f);
        k(KeyCode::Enter, Btn::A, &mut f);
        k(KeyCode::ShiftLeft, Btn::LB, &mut f);
        k(KeyCode::Tab, Btn::RB, &mut f);
        k(KeyCode::KeyQ, Btn::LB, &mut f);
        k(KeyCode::KeyR, Btn::RB, &mut f);
        k(KeyCode::KeyM, Btn::Select, &mut f);
        k(KeyCode::KeyC, Btn::Start, &mut f);
        k(KeyCode::KeyI, Btn::Start, &mut f);
        k(KeyCode::ArrowUp, Btn::Up, &mut f);
        k(KeyCode::ArrowDown, Btn::Down, &mut f);
        k(KeyCode::ArrowLeft, Btn::Left, &mut f);
        k(KeyCode::ArrowRight, Btn::Right, &mut f);
        k(KeyCode::KeyF, Btn::L3, &mut f);
        k(KeyCode::KeyV, Btn::R3, &mut f);
        k(KeyCode::KeyZ, Btn::LT, &mut f);
        k(KeyCode::KeyX, Btn::RT, &mut f);
        k(KeyCode::KeyJ, Btn::X, &mut f);
        k(KeyCode::KeyK, Btn::Y, &mut f);
        k(KeyCode::KeyB, Btn::B, &mut f);
        if mouse.pressed(MouseButton::Left) {
            f.press(Btn::X);
        }
        if keys.get_pressed().next().is_some() || mouse.get_pressed().next().is_some() {
            kb_active = true;
        }
        let mut kmv = Vec2::ZERO;
        if keys.pressed(KeyCode::KeyW) {
            kmv.y += 1.0;
        }
        if keys.pressed(KeyCode::KeyS) {
            kmv.y -= 1.0;
        }
        if keys.pressed(KeyCode::KeyA) {
            kmv.x -= 1.0;
        }
        if keys.pressed(KeyCode::KeyD) {
            kmv.x += 1.0;
        }
        if kmv != Vec2::ZERO {
            f.mv = kmv.normalize();
        }
        f.nav_keys = [keys.pressed(KeyCode::KeyW), keys.pressed(KeyCode::KeyS), keys.pressed(KeyCode::KeyA), keys.pressed(KeyCode::KeyD)];
        if mouse.pressed(MouseButton::Right) {
            look_extra = Vec2::new(mouse_motion.delta.x, -mouse_motion.delta.y) * 0.12;
        }
    }
    f.look += look_extra;
    c.zoom = if menu2 { 0.0 } else { -mouse_scroll.delta.y };

    c.key_slot = None;
    c.bar_cycle = 0;
    let slot_keys = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
        KeyCode::Digit0,
        KeyCode::Minus,
        KeyCode::Equal,
    ];
    if !menu2 {
        for (i, kc) in slot_keys.iter().enumerate() {
            if keys.just_pressed(*kc) {
                c.key_slot = Some(i);
            }
        }
        // (^ left of the 1: the next of the three bars)
        if keys.just_pressed(KeyCode::Backquote) {
            c.bar_cycle = 1;
        }
    }

    if pad_active {
        c.device = Device::Gamepad;
    } else if kb_active {
        c.device = Device::Keyboard;
    }

    c.advance(&f, dt);
    c.any_pressed |= !menu2 && keys.get_just_pressed().next().is_some();
    c.system_back = crate::platform::take_system_back() || (!menu2 && (keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::Backspace)));
}

fn rumble_system(
    mut reader: MessageReader<Rumble>,
    gamepads: Query<Entity, With<Gamepad>>,
    mut writer: MessageWriter<GamepadRumbleRequest>,
    settings: Res<crate::settings::Settings>,
) {
    for r in reader.read() {
        if !settings.rumble {
            continue;
        }
        crate::platform::rumble(r.ms, r.strength);
        for gp in &gamepads {
            writer.write(GamepadRumbleRequest::Add {
                gamepad: gp,
                duration: Duration::from_millis(r.ms as u64),
                intensity: GamepadRumbleIntensity {
                    strong_motor: r.strength,
                    weak_motor: r.strength * 0.6,
                },
            });
        }
    }
}

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Controls>()
            .add_message::<Rumble>()
            .add_systems(PreUpdate, gather_input.after(bevy::input::InputSystems))
            .add_systems(PostUpdate, rumble_system);
    }
}

/// Text label for a button glyph according to the active device.
pub fn glyph(b: Btn, device: Device) -> &'static str {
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
            Btn::Start => "■",
            Btn::Select => "□",
            Btn::Up => "▲",
            Btn::Down => "▼",
            Btn::Left => "◀",
            Btn::Right => "▶",
        },
        Device::Keyboard => match b {
            Btn::A => "E",
            Btn::B => "Esc",
            Btn::X => "2",
            Btn::Y => "3",
            Btn::LB => "Shift",
            Btn::RB => "Tab",
            Btn::LT => "Z",
            Btn::RT => "1",
            Btn::L3 => "F",
            Btn::R3 => "V",
            Btn::Start => "C",
            Btn::Select => "M",
            Btn::Up => "↑",
            Btn::Down => "↓",
            Btn::Left => "←",
            Btn::Right => "→",
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(buttons: &[Btn], mv: Vec2) -> Frame {
        let mut f = Frame { mv, ..default() };
        for b in buttons {
            f.press(*b);
        }
        f
    }

    /// A press is new for one frame only, its holding is timed, and a button taken by one reader is hidden from the
    /// next in the same frame.
    #[test]
    fn presses_are_fresh_once_and_held_after() {
        let mut c = Controls::default();
        c.advance(&frame(&[Btn::X], Vec2::ZERO), 0.1);
        assert!(c.just_pressed(Btn::X));
        assert!(c.take(Btn::X));
        assert!(!c.just_pressed(Btn::X), "taken");
        c.advance(&frame(&[Btn::X], Vec2::ZERO), 0.1);
        assert!(c.pressed(Btn::X) && !c.just_pressed(Btn::X), "held, not new");
        assert!((c.held_for(Btn::X) - 0.2).abs() < 1e-5);
        c.advance(&frame(&[], Vec2::ZERO), 0.1);
        assert!(c.just_released(Btn::X));
        assert_eq!(c.held_for(Btn::X), 0.0);
    }

    /// The menus' arrows: one step at once, then (held) after a pause, then quickly; the stick pushed far counts as an
    /// arrow, and the stick's push is never more than one.
    #[test]
    fn menu_arrows_repeat_after_a_pause() {
        let mut c = Controls::default();
        c.advance(&frame(&[Btn::Down], Vec2::ZERO), 0.05);
        assert_eq!(c.take_nav(), Some(Nav::Down));
        let mut steps = 0;
        for _ in 0..7 {
            c.advance(&frame(&[Btn::Down], Vec2::ZERO), 0.05);
            steps += c.take_nav().is_some() as u32;
        }
        assert_eq!(steps, 0, "no repeat in the first 0.38 s");
        for _ in 0..10 {
            c.advance(&frame(&[Btn::Down], Vec2::ZERO), 0.05);
            steps += c.take_nav().is_some() as u32;
        }
        assert!(steps >= 5, "then quickly: {steps}");
        c.advance(&frame(&[], Vec2::new(0.0, 0.9)), 0.05);
        assert_eq!(c.nav, Some(Nav::Up));
        c.advance(&frame(&[], Vec2::new(3.0, 4.0)), 0.05);
        assert!((c.move_axis.length() - 1.0).abs() < 1e-5);
    }

}
