//! Touch controls for the phone build.
//!
//! Touch feeds the same logical controller ([`Controls`]) that the gamepad and keyboard feed, so the game itself
//! does not know a finger from a thumbstick:
//! - in the world, a finger put down on the left of the screen becomes a floating stick (walking), one put down on
//!   the right turns the camera (two pinch to zoom), and the round buttons of the HUD use the tool, act, open the
//!   backpack and choose the hotbar's places;
//! - everywhere else (title, menus, dialogue, vendor) a tap on a list entry selects it and a second tap on it
//!   confirms, and the button hints at the bottom of each screen ("A Auswählen · B Zurück") are themselves buttons.

use crate::input::{Btn, Controls, Device, Nav};
use crate::states::{AppState, PlayState};
use bevy::input::touch::Touches;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::ui::{CalculatedClip, ComputedStackIndex, UiGlobalTransform};
use bevy::window::PrimaryWindow;

/// Which list a tap selects in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TapScope {
    /// the save slots on the title (index: slot; the last index is "Beenden")
    Title,
    /// the "Löschen" button of a save slot on the title (index: slot)
    TitleDelete,
    /// the rows of the new game's form
    Look,
    /// the tabs of the game menu
    MenuTab,
    /// the entries of the current menu tab (the backpack's places, recipes, ...)
    Menu,
    /// the answers in a dialogue
    Dialogue,
    /// the goods at a shop, or the backpack's places at the shipping bin
    Shop,
    /// the buttons of a question (0: no, 1: yes)
    Confirm,
    /// the hotbar's places
    Hotbar,
}

/// What tapping this UI node does.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum Tappable {
    /// as if this button had been pressed
    Press(Btn),
    /// select the entry; tapping it again when it is selected confirms (A)
    Select(TapScope, usize),
    /// select the entry and confirm at once
    Choose(TapScope, usize),
}

/// A tap on a list entry, for the screen that owns the list to act on (select, and maybe confirm).
#[derive(Message, Clone, Copy, Debug)]
pub struct Tap {
    pub scope: TapScope,
    pub index: usize,
    /// confirm at once (a [`Tappable::Choose`])
    pub confirm: bool,
}

/// A button of the touch HUD, held as long as a finger rests on it.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum TouchBtn {
    /// choose this place of the hotbar
    Slot(usize),
    /// press this controller button
    Press(Btn),
}

/// A UI node a finger can drag (a list to scroll, a map to pan) and pinch (a map to zoom).
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub struct Draggable;

/// What fingers did this frame to a [`Draggable`]: moved it by `delta` (physical pixels) and pinched it by `pinch`
/// (the ratio of the fingers' distance to the last frame's; 1 = none). For the screen that owns the node to apply.
#[derive(Resource, Clone, Copy, Debug)]
pub struct TouchDrag {
    pub target: Option<Entity>,
    pub delta: Vec2,
    pub pinch: f32,
}

impl Default for TouchDrag {
    fn default() -> Self {
        Self { target: None, delta: Vec2::ZERO, pinch: 1.0 }
    }
}

/// The floating stick's ring and knob (positioned by [`touch_visuals`]).
#[derive(Component)]
pub struct StickBase;
#[derive(Component)]
pub struct StickKnob;

const STICK_RADIUS: f32 = 62.0;

enum Role {
    Stick { origin: Vec2 },
    Camera,
    Button(Entity, TouchBtn),
    /// a finger that may yet tap; or, once moved far enough on a [`Draggable`], drags it
    Tap { start: Vec2, t: f32, drag: Option<Entity>, dragging: bool },
}

#[derive(Resource, Default)]
pub struct TouchState {
    roles: HashMap<u64, Role>,
    /// where the stick is (origin, finger), in logical window pixels
    pub stick: Option<(Vec2, Vec2)>,
    /// the buttons a finger is on
    pub held: Vec<Entity>,
    pinch: Option<f32>,
    drag_pinch: Option<f32>,
    /// seconds since the last touch
    pub idle: f32,
}

type HitQuery<'w, 's, T> = Query<
    'w,
    's,
    (Entity, &'static ComputedNode, &'static UiGlobalTransform, &'static InheritedVisibility, Option<&'static ComputedStackIndex>, Option<&'static CalculatedClip>, &'static T),
>;

/// The topmost visible node of this kind under a point (physical pixels).
fn hit<T: Component + Copy>(q: &HitQuery<T>, p: Vec2) -> Option<(Entity, T)> {
    let mut best: Option<(u32, Entity, T)> = None;
    for (e, node, tf, vis, stack, clip, t) in q {
        // (an entry scrolled out of its list is not there to be tapped)
        if !vis.get() || node.size().min_element() <= 0.0 || !node.contains_point(*tf, p) || clip.is_some_and(|c| !c.contains_point(p)) {
            continue;
        }
        let s = stack.map(|s| s.0).unwrap_or(0);
        if best.as_ref().is_none_or(|b| s >= b.0) {
            best = Some((s, e, *t));
        }
    }
    best.map(|(_, e, t)| (e, t))
}

#[allow(clippy::too_many_arguments)]
pub fn touch_input(
    touches: Res<Touches>,
    time: Res<Time<Real>>,
    mut controls: ResMut<Controls>,
    mut st: ResMut<TouchState>,
    windows: Query<&Window, With<PrimaryWindow>>,
    buttons: HitQuery<TouchBtn>,
    tappables: HitQuery<Tappable>,
    draggables: HitQuery<Draggable>,
    app: Res<State<AppState>>,
    play: Option<Res<State<PlayState>>>,
    mut taps: MessageWriter<Tap>,
    mut drag: ResMut<TouchDrag>,
) {
    *drag = TouchDrag::default();
    let Ok(window) = windows.single() else { return };
    let sf = window.scale_factor();
    let dt = time.delta_secs().max(1.0 / 240.0);
    st.idle += dt;
    let in_world = *app.get() == AppState::Playing && play.as_ref().is_some_and(|p| matches!(p.get(), PlayState::World));

    for t in touches.iter_just_pressed() {
        let p = t.position();
        let pp = p * sf;
        controls.device = Device::Touch;
        st.idle = 0.0;
        let role = if in_world {
            if let Some((e, b)) = hit(&buttons, pp) {
                match b {
                    TouchBtn::Slot(i) => controls.key_slot = Some(i),
                    TouchBtn::Press(btn) => controls.force(btn),
                }
                Role::Button(e, b)
            } else if hit(&tappables, pp).is_some() {
                Role::Tap { start: p, t: 0.0, drag: None, dragging: false }
            } else if p.x < window.width() * 0.42 {
                Role::Stick { origin: p }
            } else {
                Role::Camera
            }
        } else {
            Role::Tap { start: p, t: 0.0, drag: hit(&draggables, pp).map(|(e, _)| e), dragging: false }
        };
        st.roles.insert(t.id(), role);
    }

    let mut mv = Vec2::ZERO;
    let mut look = Vec2::ZERO;
    let mut stick = None;
    let mut held = Vec::new();
    let mut cams: Vec<Vec2> = Vec::new();
    let mut drags: Vec<(Entity, Vec2)> = Vec::new();
    for t in touches.iter() {
        let Some(role) = st.roles.get_mut(&t.id()) else { continue };
        match role {
            Role::Stick { origin } => {
                let mut d = t.position() - *origin;
                // (a stick dragged past its rim follows the finger)
                if d.length() > STICK_RADIUS {
                    *origin = t.position() - d.normalize() * STICK_RADIUS;
                    d = t.position() - *origin;
                }
                let v = Vec2::new(d.x, -d.y) / STICK_RADIUS;
                mv = if v.length() < 0.12 { Vec2::ZERO } else { v.clamp_length_max(1.0) };
                stick = Some((*origin, t.position()));
            }
            Role::Camera => {
                let d = t.delta();
                // (the camera turns by so much per pixel dragged, whatever the frame rate)
                look += Vec2::new(d.x * 0.0062 / (2.6 * dt), -d.y * 0.0042 / (2.6 * 0.6 * dt));
                cams.push(t.position());
            }
            Role::Button(e, b) => {
                if let TouchBtn::Press(btn) = b {
                    controls.force(*btn);
                }
                held.push(*e);
            }
            Role::Tap { start, t: tt, drag: target, dragging } => {
                // (a long frame counts as a short one: a menu built anew, or the phone catching its breath, must not
                // make a quick tap a long press that does nothing)
                *tt += dt.min(0.1);
                // (a page built anew under the finger: drag what now lies where it went down)
                if target.is_some_and(|e| !draggables.contains(e)) {
                    *target = hit(&draggables, *start * sf).map(|(e, _)| e);
                }
                if let Some(e) = *target {
                    if !*dragging && start.distance(t.position()) > 14.0 {
                        *dragging = true;
                    }
                    if *dragging {
                        drag.target = Some(e);
                        drag.delta += t.delta() * sf;
                        drags.push((e, t.position()));
                    }
                }
            }
        }
    }
    // two fingers dragging the same thing pinch it
    if drags.len() >= 2 && drags[0].0 == drags[1].0 {
        let d = drags[0].1.distance(drags[1].1);
        if let Some(prev) = st.drag_pinch.filter(|p| *p > 1.0) {
            drag.pinch = d / prev;
        }
        st.drag_pinch = Some(d);
        drag.delta *= 0.5;
    } else {
        st.drag_pinch = None;
    }
    // two fingers on the camera side pinch to zoom
    if cams.len() >= 2 {
        let d = cams[0].distance(cams[1]);
        if let Some(prev) = st.pinch {
            controls.zoom = (prev - d) * 0.05;
        }
        st.pinch = Some(d);
        look = Vec2::ZERO;
    } else {
        st.pinch = None;
    }

    for t in touches.iter_just_released() {
        if let Some(Role::Tap { start, t: dur, dragging, .. }) = st.roles.remove(&t.id()) {
            // (a slow frame, as when a menu is built anew, must not turn a tap into a long press)
            if !dragging && start.distance(t.position()) < 26.0 && dur < 1.5
                && let Some((_, tap)) = hit(&tappables, t.position() * sf) {
                    match tap {
                        Tappable::Press(b) => {
                            controls.force(b);
                            // (menus read steps, not buttons, and the steps are counted before this: a tapped ◀ ▶ is
                            // one step, or the arrows by a setting did nothing on a touch screen)
                            controls.nav = match b {
                                Btn::Up => Some(Nav::Up),
                                Btn::Down => Some(Nav::Down),
                                Btn::Left => Some(Nav::Left),
                                Btn::Right => Some(Nav::Right),
                                _ => controls.nav,
                            };
                        }
                        Tappable::Select(scope, index) => {
                            taps.write(Tap { scope, index, confirm: false });
                        }
                        Tappable::Choose(scope, index) => {
                            taps.write(Tap { scope, index, confirm: true });
                        }
                    }
                }
        }
    }
    for t in touches.iter_just_canceled() {
        st.roles.remove(&t.id());
    }
    // (fingers lifted without a release event)
    let live: Vec<u64> = touches.iter().map(|t| t.id()).collect();
    st.roles.retain(|id, _| live.contains(id) || touches.just_released(*id));

    if in_world && controls.device == Device::Touch {
        if mv != Vec2::ZERO {
            controls.move_axis = mv;
        }
        if look != Vec2::ZERO {
            controls.look_axis = look;
        }
    }
    st.stick = stick;
    st.held = held;
}

/// The floating stick follows the finger; pressed buttons sink a little.
fn touch_visuals(
    st: Res<TouchState>,
    mut base: Query<(&mut Node, &mut BackgroundColor), (With<StickBase>, Without<StickKnob>)>,
    mut knob: Query<(&mut Node, &mut BackgroundColor), (With<StickKnob>, Without<StickBase>)>,
    mut btns: Query<(Entity, &mut UiTransform), With<TouchBtn>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    ui_scale: Res<UiScale>,
    controls: Res<Controls>,
) {
    let Ok(window) = windows.single() else { return };
    // (with a controller or keyboard the resting stick is not shown)
    let shown = controls.device == Device::Touch || crate::platform::is_phone();
    let k = 1.0 / ui_scale.0;
    // (when no finger is down, the stick rests faintly where a left thumb would find it)
    let rest = Vec2::new(window.width() * 0.13, window.height() * 0.74);
    let (origin, finger, active) = match st.stick {
        Some((o, f)) => (o, f, true),
        None => (rest, rest, false),
    };
    let r = STICK_RADIUS;
    for (mut n, mut bg) in &mut base {
        let d = if active || shown { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
        // (written only when it moved: a changed node makes the whole UI lay itself out again)
        let (l, tp) = (px((origin.x - r) * k), px((origin.y - r) * k));
        if n.left != l || n.top != tp {
            n.left = l;
            n.top = tp;
        }
        let c = Color::srgba(0.05, 0.04, 0.12, if active { 0.38 } else if shown { 0.18 } else { 0.0 });
        if bg.0 != c {
            bg.0 = c;
        }
    }
    for (mut n, mut bg) in &mut knob {
        let d = if active || shown { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
        let (l, tp) = (px((finger.x - 26.0) * k), px((finger.y - 26.0) * k));
        if n.left != l || n.top != tp {
            n.left = l;
            n.top = tp;
        }
        let c = Color::srgba(0.98, 0.9, 0.72, if active { 0.75 } else if shown { 0.3 } else { 0.0 });
        if bg.0 != c {
            bg.0 = c;
        }
    }
    for (e, mut tf) in &mut btns {
        let s = if st.held.contains(&e) { 0.9 } else { 1.0 };
        if (tf.scale.x - s).abs() > 1e-3 {
            tf.scale = Vec2::splat(s);
        }
    }
}

/// Spawn the floating stick (into the HUD root).
pub fn spawn_stick(root: &mut ChildSpawnerCommands) {
    let r = STICK_RADIUS;
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: px(r * 2.0),
            height: px(r * 2.0),
            border: UiRect::all(px(2.0)),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(Color::srgba(0.05, 0.04, 0.12, 0.2)),
        BorderColor::all(Color::srgba(0.95, 0.8, 0.5, 0.45)),
        Pickable::IGNORE,
        StickBase,
        crate::ui::hud::HudPart,
    ));
    root.spawn((
        Node { position_type: PositionType::Absolute, width: px(52.0), height: px(52.0), border_radius: BorderRadius::MAX, ..default() },
        BackgroundColor(Color::srgba(0.98, 0.9, 0.72, 0.3)),
        Pickable::IGNORE,
        StickKnob,
        crate::ui::hud::HudPart,
    ));
}

pub struct TouchPlugin;

impl Plugin for TouchPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TouchState>()
            .init_resource::<TouchDrag>()
            .add_message::<Tap>()
            .add_systems(PreUpdate, touch_input.after(crate::input::gather_input))
            .add_systems(Update, touch_visuals);
    }
}
