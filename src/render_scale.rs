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
    if crate::platform::is_phone() && crate::platform::android_like() {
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

pub struct RenderScalePlugin;

impl Plugin for RenderScalePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Scaled>().add_systems(Update, (apply_render_scale, dump_scaled));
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
