//! Render scale: on the tablet the painted 3D view is drawn at a fraction of the screen's resolution and laid over
//! the screen stretched (the painterly look loses next to nothing by it), while the menus and the HUD are drawn at
//! full resolution on top. The 3D image keeps the window's logical size, so nameplates line up unchanged.

use crate::settings::{Quality, Settings};
use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::window::PrimaryWindow;

/// The fraction of the screen's resolution the 3D view is drawn at.
pub fn render_scale(settings: &Settings) -> f32 {
    // (on a device where the 3D view drew nothing into an image, it is drawn straight to the screen: see
    // `renderpath::camera_kick`)
    if crate::renderpath::CAMERA_FIX.load(std::sync::atomic::Ordering::SeqCst) & crate::renderpath::FIX_DIRECT != 0 {
        return 1.0;
    }
    static FORCED: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    if let Some(f) = *FORCED.get_or_init(|| std::env::var("EMBERVILLAGE_RENDER_SCALE").ok().and_then(|v| v.parse::<f32>().ok())) {
        return f.clamp(0.3, 1.0);
    }
    let eased = EASE_SCALE[settings.ease.min(2) as usize];
    eased * if crate::platform::is_phone() && crate::platform::android_like() {
        match settings.quality {
            Quality::Low => 0.55,
            Quality::Medium => 0.68,
            Quality::High => 0.8,
        }
    } else if crate::platform::android_like() {
        match settings.quality {
            Quality::Low => 0.6,
            Quality::Medium => 0.72,
            Quality::High => 0.9,
        }
    } else {
        1.0
    }
}

#[derive(Resource, Default)]
pub struct Scaled {
    image: Option<Handle<Image>>,
    size: UVec2,
    display: Option<(Entity, Entity)>,
}

#[derive(Component)]
struct SceneDisplay;

#[allow(clippy::too_many_arguments)]
fn apply_render_scale(
    mut commands: Commands,
    settings: Res<Settings>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut st: ResMut<Scaled>,
    cams: Query<(Entity, &RenderTarget, Has<IsDefaultUiCamera>), With<Camera3d>>,
    mut images: ResMut<Assets<Image>>,
    mut display_nodes: Query<&mut ImageNode, With<SceneDisplay>>,
) {
    let Ok(window) = windows.single() else { return };
    let f = render_scale(&settings);
    let have_cam = !cams.is_empty();
    // (two at one screen: both views are drawn into one picture, and the menus over all of it; the second player's
    // companion, or their own hero in a game for two)
    let two = false;
    // (and each half a little coarser: two views cost nearly twice one)
    let f = if two { (f * 0.8).max(0.4) } else { f };
    if (f >= 0.999 && !two) || !have_cam {
        // drawn straight to the screen
        if let Some((c, n)) = st.display.take() {
            commands.entity(c).despawn();
            commands.entity(n).despawn();
        }
        for (e, t, _) in &cams {
            if !matches!(t, RenderTarget::Window(_)) {
                commands.entity(e).insert((RenderTarget::default(), IsDefaultUiCamera));
            }
        }
        if f >= 0.999 {
            st.image = None;
        }
        return;
    }
    let phys = window.physical_size();
    let size = (phys.as_vec2() * f).round().as_uvec2().max(UVec2::ONE);
    if st.image.is_none() || st.size != size {
        let mut img = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
        img.sampler = bevy::image::ImageSampler::linear();
        let h = images.add(img);
        st.image = Some(h.clone());
        st.size = size;
        for mut n in &mut display_nodes {
            n.image = h.clone();
        }
    }
    let Some(handle) = st.image.clone() else { return };
    let target = RenderTarget::Image(ImageRenderTarget { handle: handle.clone(), scale_factor: window.scale_factor() * f });
    for (e, t, is_ui) in &cams {
        let same = matches!(t, RenderTarget::Image(i) if i.handle == handle);
        if !same {
            commands.entity(e).insert(target.clone());
        }
        if is_ui {
            commands.entity(e).remove::<IsDefaultUiCamera>();
        }
    }
    if st.display.is_none() {
        let cam = commands.spawn((Camera2d, Camera { order: 2, ..default() }, IsDefaultUiCamera)).id();
        let node = commands
            .spawn((
                ImageNode::new(handle.clone()),
                Node { position_type: PositionType::Absolute, left: px(0), top: px(0), width: percent(100), height: percent(100), ..default() },
                GlobalZIndex(-1000),
                Pickable::IGNORE,
                SceneDisplay,
                UiTargetCamera(cam),
            ))
            .id();
        st.display = Some((cam, node));
    }
}

/// How much coarser the 3D view is drawn at each step of easing.
const EASE_SCALE: [f32; 3] = [1.0, 0.86, 0.74];

/// Is the game too slow for its display? `avg` is the mean frame time of some seconds of play, `period` the
/// display's interval if one was made out. Slow is under 45 pictures a second, but a display that itself runs at 30
/// (a power saver) is not the game's fault.
pub fn too_slow(avg: f32, period: Option<f32>) -> bool {
    avg > (1.0 / 45.0f32).max(period.unwrap_or(0.0) * 1.25)
}

/// What to do after two slow stretches in a row: first the picture coarser, then coarser again and no glow, then
/// the next lower look (grass and trees thin out at the next loading) and the easing starts afresh.
pub fn ease_more(s: &mut Settings) -> Option<&'static str> {
    use crate::settings::Quality;
    if s.ease < 2 {
        s.ease += 1;
        None
    } else if s.quality != Quality::Low {
        s.quality = s.quality.prev();
        s.ease = 0;
        Some(s.quality.label())
    } else {
        None
    }
}

/// On a device that cannot keep up, the game eases its picture by itself (and says so when the look changes), so
/// that nobody has to find a setting to get a smooth game. It never eases back by itself: the menu does that.
fn ease(
    clock: Res<crate::pacing::FrameClock>,
    play: Option<Res<State<crate::states::PlayState>>>,
    mut settings: ResMut<Settings>,
    mut toasts: MessageWriter<crate::ui::Toast>,
    mut acc: Local<(f32, u32, u8, f32)>,
) {
    let on = crate::platform::android_like() || std::env::var_os("EMBERVILLAGE_EASE").is_some();
    if !on || !play.is_some_and(|p| *p.get() == crate::states::PlayState::World) {
        *acc = (0.0, 0, 0, 0.0);
        return;
    }
    // (the first seconds after coming into the world, and after a step, things are still being built)
    acc.3 += clock.raw;
    if acc.3 < 8.0 {
        return;
    }
    acc.0 += clock.raw;
    acc.1 += 1;
    if acc.0 < 6.0 {
        return;
    }
    let slow = too_slow(acc.0 / acc.1 as f32, clock.period);
    acc.0 = 0.0;
    acc.1 = 0;
    acc.2 = if slow { acc.2 + 1 } else { 0 };
    if acc.2 >= 2 {
        *acc = (0.0, 0, 0, 0.0);
        let before = (settings.ease, settings.quality);
        if let Some(label) = ease_more(&mut settings) {
            toasts.write(crate::ui::Toast::info(&format!("Grafik auf „{label}“ gestellt, damit es flüssig läuft (Menü → Spiel).")));
        }
        if before != (settings.ease, settings.quality) {
            settings.save();
        }
    }
}

pub struct RenderScalePlugin;

impl Plugin for RenderScalePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Scaled>().add_systems(Update, (ease.run_if(in_state(crate::states::AppState::Playing)), apply_render_scale, dump_scaled).chain());
    }
}

/// (testing: `EMBERVILLAGE_DUMP_SCALED=<dir>` saves the scaled 3D image every few seconds)
pub fn dump_scaled(mut commands: Commands, st: Res<Scaled>, time: Res<Time<Real>>, mut last: Local<f32>) {
    let Ok(dir) = std::env::var("EMBERVILLAGE_DUMP_SCALED") else { return };
    let Some(h) = st.image.clone() else { return };
    if time.elapsed_secs() - *last < 4.0 {
        return;
    }
    *last = time.elapsed_secs();
    let path = format!("{dir}/scaled_{:03}.png", time.elapsed_secs() as u32);
    commands.spawn(bevy::render::view::window::screenshot::Screenshot::image(h)).observe(bevy::render::view::window::screenshot::save_to_disk(path));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Quality;

    #[test]
    fn a_slow_device_is_eased_step_by_step_and_a_30_hz_display_is_left_alone() {
        assert!(!too_slow(1.0 / 60.0, Some(1.0 / 60.0)));
        assert!(too_slow(1.0 / 38.0, Some(1.0 / 60.0)));
        assert!(too_slow(1.0 / 20.0, None));
        // (a display that runs at 30 by itself)
        assert!(!too_slow(1.0 / 30.0, Some(1.0 / 30.0)));
        assert!(too_slow(1.0 / 20.0, Some(1.0 / 30.0)));

        let mut s = Settings { quality: Quality::High, ease: 0, ..Settings::default() };
        assert_eq!(ease_more(&mut s), None);
        assert_eq!(ease_more(&mut s), None);
        assert_eq!((s.ease, s.quality), (2, Quality::High));
        assert_eq!(ease_more(&mut s), Some("Mittel"));
        assert_eq!((s.ease, s.quality), (0, Quality::Medium));
        for _ in 0..3 {
            ease_more(&mut s);
        }
        assert_eq!(s.quality, Quality::Low);
        // (at the bottom it stays there)
        for _ in 0..5 {
            ease_more(&mut s);
        }
        assert_eq!((s.ease, s.quality), (2, Quality::Low));
        assert!(EASE_SCALE.windows(2).all(|w| w[1] < w[0]));
    }
}
