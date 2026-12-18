//! Android-only glue: JNI gamepad bridge, rumble queue and system-back.
//!
//! gilrs (Bevy's gamepad backend) has no Android backend. `MainActivity.java` intercepts
//! gamepad key/motion events and calls the `extern "system"` functions below. We queue them
//! and replay them as regular Bevy `RawGamepadEvent`s so the rest of the game only ever talks
//! to Bevy's `Gamepad` component.

use bevy::input::gamepad::{
    GamepadAxis, GamepadButton, GamepadConnection, GamepadConnectionEvent,
    RawGamepadAxisChangedEvent, RawGamepadButtonChangedEvent, RawGamepadEvent,
};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

#[derive(Debug, Clone, Copy)]
enum PadMsg {
    Key { device: i32, code: i32, down: bool },
    Motion { device: i32, axes: [f32; 12] },
    Removed { device: i32 },
}

static QUEUE: Mutex<Vec<PadMsg>> = Mutex::new(Vec::new());
static SYSTEM_BACK: AtomicBool = AtomicBool::new(false);
/// (duration_ms << 16) | amplitude
static RUMBLE: AtomicU64 = AtomicU64::new(0);

fn push(msg: PadMsg) {
    if let Ok(mut q) = QUEUE.lock() {
        if q.len() < 4096 {
            q.push(msg);
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_embervillage_game_MainActivity_nativeKey(
    _env: *mut c_void,
    _class: *mut c_void,
    device: i32,
    code: i32,
    down: u8,
) {
    push(PadMsg::Key { device, code, down: down != 0 });
}

#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub extern "system" fn Java_com_embervillage_game_MainActivity_nativeMotion(
    _env: *mut c_void,
    _class: *mut c_void,
    device: i32,
    x: f32,
    y: f32,
    z: f32,
    rz: f32,
    rx: f32,
    ry: f32,
    hat_x: f32,
    hat_y: f32,
    lt: f32,
    rt: f32,
    brake: f32,
    gas: f32,
) {
    push(PadMsg::Motion { device, axes: [x, y, z, rz, rx, ry, hat_x, hat_y, lt, rt, brake, gas] });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_embervillage_game_MainActivity_nativeDeviceRemoved(
    _env: *mut c_void,
    _class: *mut c_void,
    device: i32,
) {
    push(PadMsg::Removed { device });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_embervillage_game_MainActivity_nativeSystemBack(
    _env: *mut c_void,
    _class: *mut c_void,
) {
    SYSTEM_BACK.store(true, Ordering::SeqCst);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_embervillage_game_MainActivity_nativePollRumble(
    _env: *mut c_void,
    _class: *mut c_void,
) -> i64 {
    RUMBLE.swap(0, Ordering::SeqCst) as i64
}

/// Request controller vibration (ignored if a stronger request is pending).
pub fn request_rumble(duration_ms: u32, strength: f32) {
    let amp = (strength.clamp(0.0, 1.0) * 255.0) as u64;
    if amp == 0 || duration_ms == 0 {
        return;
    }
    let val = ((duration_ms.min(2000) as u64) << 16) | amp;
    let cur = RUMBLE.load(Ordering::SeqCst);
    if (cur & 0xFFFF) <= amp {
        RUMBLE.store(val, Ordering::SeqCst);
    }
}

pub fn take_system_back() -> bool {
    SYSTEM_BACK.swap(false, Ordering::SeqCst)
}

// Indices into the axes array (must match MainActivity.AXES).
const AX_X: usize = 0;
const AX_Y: usize = 1;
const AX_Z: usize = 2;
const AX_RZ: usize = 3;
const AX_RX: usize = 4;
const AX_RY: usize = 5;
const AX_HAT_X: usize = 6;
const AX_HAT_Y: usize = 7;
const AX_LT: usize = 8;
const AX_RT: usize = 9;
const AX_BRAKE: usize = 10;
const AX_GAS: usize = 11;

#[derive(Default)]
struct PadState {
    entity: Option<Entity>,
    hat: (f32, f32),
    lt: f32,
    rt: f32,
    /// true if the device ever reported RX/RY movement while Z/RZ stayed still (non-Xbox layout)
    uses_rx_ry: bool,
}

#[derive(Resource, Default)]
pub struct AndroidPads {
    pads: HashMap<i32, PadState>,
}

fn key_to_button(code: i32) -> Option<GamepadButton> {
    // android.view.KeyEvent constants
    Some(match code {
        96 => GamepadButton::South,        // BUTTON_A
        97 | 4 => GamepadButton::East,     // BUTTON_B (some pads send BACK)
        99 => GamepadButton::West,         // BUTTON_X
        100 => GamepadButton::North,       // BUTTON_Y
        102 => GamepadButton::LeftTrigger, // L1
        103 => GamepadButton::RightTrigger, // R1
        104 => GamepadButton::LeftTrigger2, // L2 (digital fallback)
        105 => GamepadButton::RightTrigger2, // R2 (digital fallback)
        106 => GamepadButton::LeftThumb,
        107 => GamepadButton::RightThumb,
        108 | 82 => GamepadButton::Start, // START / MENU
        109 => GamepadButton::Select,
        110 => GamepadButton::Mode,
        19 => GamepadButton::DPadUp,
        20 => GamepadButton::DPadDown,
        21 => GamepadButton::DPadLeft,
        22 => GamepadButton::DPadRight,
        23 => GamepadButton::South, // DPAD_CENTER
        130 => GamepadButton::Select, // Xbox share button -> treat as view/map
        _ => return None,
    })
}

pub fn android_gamepad_system(
    mut commands: Commands,
    mut pads: ResMut<AndroidPads>,
    mut raw: MessageWriter<RawGamepadEvent>,
    mut connections: MessageWriter<GamepadConnectionEvent>,
) {
    let msgs: Vec<PadMsg> = match QUEUE.lock() {
        Ok(mut q) => std::mem::take(&mut *q),
        Err(_) => return,
    };
    if msgs.is_empty() {
        return;
    }
    for msg in msgs {
        let device = match msg {
            PadMsg::Key { device, .. } | PadMsg::Motion { device, .. } | PadMsg::Removed { device } => device,
        };
        if let PadMsg::Removed { .. } = msg {
            if let Some(state) = pads.pads.remove(&device) {
                if let Some(e) = state.entity {
                    let ev = GamepadConnectionEvent::new(e, GamepadConnection::Disconnected);
                    raw.write(ev.clone().into());
                    connections.write(ev);
                }
            }
            continue;
        }
        let state = pads.pads.entry(device).or_default();
        let entity = match state.entity {
            Some(e) => e,
            None => {
                let e = commands.spawn_empty().id();
                state.entity = Some(e);
                let ev = GamepadConnectionEvent::new(
                    e,
                    GamepadConnection::Connected {
                        name: format!("Android Gamepad {device}"),
                        vendor_id: None,
                        product_id: None,
                    },
                );
                raw.write(ev.clone().into());
                connections.write(ev);
                info!("Android gamepad {device} connected as {e}");
                e
            }
        };
        match msg {
            PadMsg::Key { code, down, .. } => {
                if let Some(button) = key_to_button(code) {
                    let v = if down { 1.0 } else { 0.0 };
                    raw.write(RawGamepadButtonChangedEvent::new(entity, button, v).into());
                }
            }
            PadMsg::Motion { axes, .. } => {
                let a = |i: usize| -> f32 { if axes[i].is_finite() { axes[i] } else { 0.0 } };
                raw.write(RawGamepadAxisChangedEvent::new(entity, GamepadAxis::LeftStickX, a(AX_X)).into());
                raw.write(RawGamepadAxisChangedEvent::new(entity, GamepadAxis::LeftStickY, -a(AX_Y)).into());
                // Right stick: Xbox/most pads use Z/RZ; some (e.g. older layouts) use RX/RY.
                let zr = a(AX_Z).abs() + a(AX_RZ).abs();
                let rxy = a(AX_RX).abs() + a(AX_RY).abs();
                if rxy > 0.3 && zr < 0.05 {
                    state.uses_rx_ry = true;
                }
                let (rsx, rsy) = if state.uses_rx_ry { (a(AX_RX), a(AX_RY)) } else { (a(AX_Z), a(AX_RZ)) };
                raw.write(RawGamepadAxisChangedEvent::new(entity, GamepadAxis::RightStickX, rsx).into());
                raw.write(RawGamepadAxisChangedEvent::new(entity, GamepadAxis::RightStickY, -rsy).into());
                // Triggers as analog buttons
                let lt = a(AX_LT).max(a(AX_BRAKE)).clamp(0.0, 1.0);
                let rt = a(AX_RT).max(a(AX_GAS)).clamp(0.0, 1.0);
                if (lt - state.lt).abs() > 0.01 {
                    state.lt = lt;
                    raw.write(RawGamepadButtonChangedEvent::new(entity, GamepadButton::LeftTrigger2, lt).into());
                }
                if (rt - state.rt).abs() > 0.01 {
                    state.rt = rt;
                    raw.write(RawGamepadButtonChangedEvent::new(entity, GamepadButton::RightTrigger2, rt).into());
                }
                // D-pad as hat axes -> buttons
                let hx = a(AX_HAT_X).round();
                let hy = a(AX_HAT_Y).round();
                if hx != state.hat.0 {
                    raw.write(RawGamepadButtonChangedEvent::new(entity, GamepadButton::DPadLeft, if hx < -0.5 { 1.0 } else { 0.0 }).into());
                    raw.write(RawGamepadButtonChangedEvent::new(entity, GamepadButton::DPadRight, if hx > 0.5 { 1.0 } else { 0.0 }).into());
                }
                if hy != state.hat.1 {
                    raw.write(RawGamepadButtonChangedEvent::new(entity, GamepadButton::DPadUp, if hy < -0.5 { 1.0 } else { 0.0 }).into());
                    raw.write(RawGamepadButtonChangedEvent::new(entity, GamepadButton::DPadDown, if hy > 0.5 { 1.0 } else { 0.0 }).into());
                }
                state.hat = (hx, hy);
            }
            PadMsg::Removed { .. } => {}
        }
    }
}

/// Writable per-app directory for save files.
pub fn data_dir() -> Option<std::path::PathBuf> {
    bevy::android::ANDROID_APP.get().and_then(|app| app.internal_data_path())
}

pub struct AndroidPlatformPlugin;

impl Plugin for AndroidPlatformPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AndroidPads>().add_systems(
            PreUpdate,
            android_gamepad_system.before(bevy::input::InputSystems),
        );
    }
}
