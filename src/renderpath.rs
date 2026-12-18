//! Which way Bevy hands the world to the graphics chip ("GPU preprocessing": the draw lists built on the GPU, with or
//! without culling there, or on the CPU). Bevy decides it from the device twice: once while it sets itself up, and
//! again when rendering starts. A choice of ours has to be put in before the first and again after the second, or half
//! of the renderer works one way and half the other, and nothing is drawn.

use bevy::prelude::*;
use bevy::render::batching::gpu_preprocessing::{GpuPreprocessingMode, GpuPreprocessingSupport};
use bevy::render::{init_gpu_resource, RenderApp, RenderStartup};

/// The way chosen (in the render world).
#[derive(Resource, Clone, Copy)]
struct Forced(GpuPreprocessingMode);

fn reapply(mut commands: Commands, forced: Res<Forced>) {
    commands.insert_resource(GpuPreprocessingSupport { max_supported_mode: forced.0 });
}

/// Put in a way of our own, if one is asked for: `EMBERVILLAGE_GPU_PREPROCESS=none|only|culling` on the desktop, or the
/// one in the settings (0 compatible, 1 Bevy's own choice, 2 CPU). Call right after the default plugins are added.
pub fn apply(app: &mut App, setting: u8) {
    let mode = match std::env::var("EMBERVILLAGE_GPU_PREPROCESS").as_deref() {
        Ok("none") => Some(GpuPreprocessingMode::None),
        Ok("only") => Some(GpuPreprocessingMode::PreprocessingOnly),
        Ok("culling") => Some(GpuPreprocessingMode::Culling),
        _ => match setting {
            0 => Some(GpuPreprocessingMode::PreprocessingOnly),
            2 => Some(GpuPreprocessingMode::None),
            _ => None,
        },
    };
    let Some(m) = mode else { return };
    let name = match m {
        GpuPreprocessingMode::None => "cpu",
        GpuPreprocessingMode::PreprocessingOnly => "compatible (preprocessing only)",
        GpuPreprocessingMode::Culling => "gpu culling",
    };
    info!("render path: {name}");
    let ra = app.sub_app_mut(RenderApp);
    ra.insert_resource(GpuPreprocessingSupport { max_supported_mode: m });
    ra.insert_resource(Forced(m));
    ra.add_systems(RenderStartup, reapply.after(init_gpu_resource::<GpuPreprocessingSupport>));
}

// ---------------------------------------------------------------- what a camera lacks, on a device

/// Frames in a row in which the game's 3D camera had no view bind group (nothing of the world drawn); read by the
/// main world to start the camera afresh (see `camera_kick`).
pub static VIEW_BROKEN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

mod diag {
    use super::VIEW_BROKEN;
    use bevy::core_pipeline::tonemapping::Tonemapping;
    use bevy::pbr::{prepare_mesh_view_bind_groups, GlobalClusterableObjectMeta, LightMeta, LightProbesBuffer, MeshViewBindGroup, ViewClusterBindings, ViewFogUniformOffset, ViewLightProbesUniformOffset, ViewLightsUniformOffset, ViewShadowBindings};
    use bevy::prelude::*;
    use bevy::render::batching::gpu_preprocessing::{GpuPreprocessingMode, GpuPreprocessingSupport};
    use bevy::render::camera::ExtractedCamera;
    use bevy::render::globals::GlobalsBuffer;
    use bevy::render::renderer::{RenderAdapterInfo, RenderDevice};
    use bevy::render::view::{ExtractedView, Msaa, RenderVisibilityRanges, ViewTarget, ViewUniformOffset, ViewUniforms};
    use bevy::render::{Render, RenderSystems};
    use std::sync::atomic::Ordering;

    /// The renderer's six buffers the view bind group is made of, as they were just before it was to be made this
    /// frame (made later in the frame, they would look present afterwards and still be missing when it counted).
    #[derive(Resource, Default, Clone, Copy)]
    struct BeforeBind([bool; 6]);

    #[allow(clippy::too_many_arguments)]
    fn buffers(view_uniforms: &ViewUniforms, light_meta: &LightMeta, clusters: &GlobalClusterableObjectMeta, globals: &GlobalsBuffer, probes: &LightProbesBuffer, ranges: &RenderVisibilityRanges) -> [bool; 6] {
        [
            view_uniforms.uniforms.binding().is_some(),
            light_meta.view_gpu_lights.binding().is_some(),
            clusters.gpu_clustered_lights.binding().is_some(),
            globals.buffer.binding().is_some(),
            probes.binding().is_some(),
            ranges.buffer().buffer().is_some(),
        ]
    }

    fn before_bind(
        mut commands: Commands,
        view_uniforms: Res<ViewUniforms>,
        light_meta: Res<LightMeta>,
        clusters: Res<GlobalClusterableObjectMeta>,
        globals: Res<GlobalsBuffer>,
        probes: Res<LightProbesBuffer>,
        ranges: Res<RenderVisibilityRanges>,
    ) {
        commands.insert_resource(BeforeBind(buffers(&view_uniforms, &light_meta, &clusters, &globals, &probes, &ranges)));
    }

    /// If the game's 3D camera has no view bind group (and so nothing of it is drawn: "InvalidViewQuery"), count the
    /// frames (for the main world to act on) and say once what it and the renderer lack and what the device is, on
    /// two lines that each fit the error box: enough to find the cause from a photo of the screen.
    #[allow(clippy::too_many_arguments, clippy::type_complexity)]
    fn diagnose(
        // (only the 3D cameras: a 2D one, as the boot screen's, never has the lights and clusters of a 3D view, and
        // while the game starts slowly on a phone it was taken for a broken one)
        views: Query<
            (&ExtractedCamera, Has<MeshViewBindGroup>, Has<ViewShadowBindings>, Has<ViewClusterBindings>, Has<ViewUniformOffset>, Has<ViewLightsUniformOffset>, Has<ViewLightProbesUniformOffset>, Has<Msaa>, Has<Tonemapping>, Has<ViewFogUniformOffset>, Has<ViewTarget>),
            (With<ExtractedView>, With<Camera3d>),
        >,
        before: Option<Res<BeforeBind>>,
        view_uniforms: Res<ViewUniforms>,
        light_meta: Res<LightMeta>,
        clusters: Res<GlobalClusterableObjectMeta>,
        globals: Res<GlobalsBuffer>,
        probes: Res<LightProbesBuffer>,
        ranges: Res<RenderVisibilityRanges>,
        adapter: Res<RenderAdapterInfo>,
        device: Res<RenderDevice>,
        support: Res<GpuPreprocessingSupport>,
        mut frames: Local<u32>,
        mut said: Local<bool>,
    ) {
        *frames += 1;
        let cams = views.iter().filter(|v| v.0.order == 0).count();
        let broken = views.iter().find(|v| v.0.order == 0 && !v.1);
        match broken {
            Some(_) => {
                VIEW_BROKEN.fetch_add(1, Ordering::SeqCst);
            }
            None => VIEW_BROKEN.store(0, Ordering::SeqCst),
        }
        let Some((_, _, shadow, cluster, view, lights, probes_off, msaa, tonemap, fog, target)) = broken else { return };
        if *said || *frames < 30 || VIEW_BROKEN.load(Ordering::SeqCst) < 20 {
            return;
        }
        *said = true;
        let b = |x: bool| if x { "ja" } else { "FEHLT" };
        let pre = before.map(|b| b.0).unwrap_or([false; 6]);
        let now = buffers(&view_uniforms, &light_meta, &clusters, &globals, &probes, &ranges);
        let both = |i: usize| match (pre[i], now[i]) {
            (true, true) => "ja",
            (false, true) => "zu spät",
            (true, false) => "weg",
            (false, false) => "FEHLT",
        };
        error!(
            "Kamera ohne View-Bindgruppe ({} 3D-Kameras). Kamera: Schatten {} Cluster {} View {} Licht {} Sonden {} MSAA {} Tonwert {} Nebel {} Ziel {} | Puffer: View {} Licht {} Cluster {} Globals {} Sonden {} Sichtweiten {}",
            cams, b(shadow), b(cluster), b(view), b(lights), b(probes_off), b(msaa), b(tonemap), b(fog), b(target),
            both(0), both(1), both(2), both(3), both(4), both(5),
        );
        let l = device.limits();
        let mode = match support.max_supported_mode {
            GpuPreprocessingMode::None => "cpu",
            GpuPreprocessingMode::PreprocessingOnly => "nur Vorbereitung",
            GpuPreprocessingMode::Culling => "culling",
        };
        error!(
            "Gerät für die Kamera: GPU {} | Treiber {} | Weg {} | Storage/Stufe {} | Uniform {} KB | Storage {} MB | Bindgruppen {} | Texturen/Stufe {}",
            adapter.name, adapter.driver_info.chars().take(40).collect::<String>(), mode,
            l.max_storage_buffers_per_shader_stage, l.max_uniform_buffer_binding_size / 1024, l.max_storage_buffer_binding_size >> 20, l.max_bind_groups, l.max_sampled_textures_per_shader_stage,
        );
    }

    /// `EMBERVILLAGE_TEST_BLIND=<frames>` (desktop testing): the 3D camera loses its view bind group for so many frames
    /// of play, as on the tablet, to try out the diagnosis and the camera's fresh start.
    fn test_blind(mut commands: Commands, views: Query<(Entity, &ExtractedCamera), (With<MeshViewBindGroup>, With<Camera3d>)>, mut frames: Local<u32>, limit: Local<Option<u32>>) {
        let limit = limit.unwrap_or_else(|| std::env::var("EMBERVILLAGE_TEST_BLIND").ok().and_then(|v| v.parse().ok()).unwrap_or(0));
        if limit == 0 {
            return;
        }
        for (e, cam) in &views {
            if cam.order == 0 {
                *frames += 1;
                if *frames > 200 && *frames < 200 + limit {
                    commands.entity(e).remove::<MeshViewBindGroup>();
                }
            }
        }
    }

    /// When the camera has stayed blind a while: which of the renderer's parts that Bevy makes the camera's view bind
    /// group from are missing (one missing, and Bevy's system that makes it does not run at all), and whether the
    /// bind group is there when the drawing begins. Said once, on a line of its own.
    fn probe_parts(world: &mut World, mut said: Local<bool>) {
        use bevy::core_pipeline::oit::OitBuffers;
        use bevy::core_pipeline::tonemapping::TonemappingLuts;
        use bevy::pbr::contact_shadows::ContactShadowsBuffer;
        use bevy::pbr::decal::clustered::{DecalsBuffer, RenderClusteredDecals};
        use bevy::pbr::{AreaLightLuts, Bluenoise, DfgLut, FogMeta, MeshPipeline, ScreenSpaceReflectionsBuffer, ShadowSamplers};
        use bevy::render::render_asset::RenderAssets;
        use bevy::render::render_resource::PipelineCache;
        use bevy::render::renderer::RenderAdapter;
        use bevy::render::texture::{FallbackImage, FallbackImageZero, GpuImage};
        if *said || VIEW_BROKEN.load(Ordering::SeqCst) < 25 {
            return;
        }
        *said = true;
        let mut missing: Vec<&str> = Vec::new();
        macro_rules! check {
            ($($t:ty),* $(,)?) => { $( if !world.contains_resource::<$t>() { missing.push(stringify!($t)); } )* };
        }
        check!(
            RenderDevice, PipelineCache, RenderAdapter, MeshPipeline, ShadowSamplers, LightMeta, GlobalClusterableObjectMeta, FogMeta, ViewUniforms,
            RenderAssets<GpuImage>, FallbackImage, FallbackImageZero, GlobalsBuffer, TonemappingLuts, LightProbesBuffer, RenderVisibilityRanges,
            ScreenSpaceReflectionsBuffer, ContactShadowsBuffer, OitBuffers, DecalsBuffer, RenderClusteredDecals, Bluenoise, AreaLightLuts, DfgLut,
        );
        let mut q = world.query_filtered::<(&ExtractedCamera, Has<MeshViewBindGroup>, Option<&ViewClusterBindings>, Has<bevy::pbr::ViewFogUniformOffset>, Has<bevy::pbr::ViewScreenSpaceReflectionsUniformOffset>, Has<bevy::pbr::ViewContactShadowsUniformOffset>), With<Camera3d>>();
        let cams: Vec<_> = q.iter(world).filter(|c| c.0.order == 0).map(|c| (c.1, c.2.map(|b| (b.clusterable_object_index_lists_binding().is_some(), b.offsets_and_counts_binding().is_some())), c.3, c.4, c.5)).collect();
        let at_draw = cams.iter().map(|c| if c.0 { "da" } else { "FEHLT" }).collect::<Vec<_>>().join("/");
        // (what Bevy takes with `unwrap` while it makes the bind group: one of them missing, and it panics there)
        let yn = |x: bool| if x { "ja" } else { "FEHLT" };
        let unwrapped = cams.first().map(|c| {
            let (lists, counts) = c.1.unwrap_or((false, false));
            let fog = !c.2 || world.resource::<bevy::pbr::FogMeta>().gpu_fogs.binding().is_some();
            let ssr = !c.3 || world.resource::<bevy::pbr::ScreenSpaceReflectionsBuffer>().0.binding().is_some();
            let contact = !c.4 || world.resource::<bevy::pbr::contact_shadows::ContactShadowsBuffer>().0.binding().is_some();
            format!("Cluster-Listen {} Cluster-Zähler {} Nebelpuffer {} SSR {} Kontaktschatten {}", yn(lists), yn(counts), yn(fog), yn(ssr), yn(contact))
        });
        error!(
            "Teile der Bindgruppe: {} | Bindgruppe beim Zeichnen: {} | {}",
            if missing.is_empty() { "alle da".to_string() } else { format!("FEHLT {}", missing.join(", ")) },
            if at_draw.is_empty() { "keine Kamera".to_string() } else { at_draw },
            unwrapped.unwrap_or_default(),
        );
    }

    pub fn add(app: &mut App) {
        let ra = app.sub_app_mut(bevy::render::RenderApp);
        ra.add_systems(Render, probe_parts.in_set(RenderSystems::Render).before(bevy::render::renderer::render_system));
        ra.add_systems(Render, before_bind.in_set(RenderSystems::PrepareBindGroups).before(prepare_mesh_view_bind_groups))
            .add_systems(Render, diagnose.after(RenderSystems::PrepareBindGroups).before(RenderSystems::Render));
        // (EMBERVILLAGE_TEST_PANIC=1: a system of the renderer panics every frame, to see what the screen then says)
        if std::env::var("EMBERVILLAGE_TEST_PANIC").is_ok() {
            ra.add_systems(Render, (|| panic!("Testabsturz im Renderer")).in_set(RenderSystems::PrepareBindGroups));
        }
        if std::env::var("EMBERVILLAGE_TEST_BLIND").is_ok() {
            ra.add_systems(Render, test_blind.in_set(RenderSystems::PrepareBindGroups).after(prepare_mesh_view_bind_groups));
        }
    }
}

/// The check of the 3D cameras (see `diag`), for every start; and the camera started afresh when it stays blind.
pub fn add_diagnosis(app: &mut App) {
    diag::add(app);
    app.add_systems(Update, camera_kick);
}

/// What has made the camera draw again on this device, kept from one start to the next (bits): 1 drawn straight to
/// the screen (not into an image at a fraction of its resolution). (Taking the fog off is no remedy: the painted
/// shaders read it, and without it they fail.)
pub static CAMERA_FIX: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
pub const FIX_DIRECT: u8 = 1;

fn fix_path() -> std::path::PathBuf {
    crate::platform::data_dir().join("camera_fix.txt")
}

/// The fix found on an earlier start, if any (read once, at the start).
pub fn load_camera_fix() {
    let bits = std::fs::read_to_string(fix_path()).ok().and_then(|s| s.trim().parse::<u8>().ok()).unwrap_or(0);
    CAMERA_FIX.store(bits, std::sync::atomic::Ordering::SeqCst);
}

/// One remedy tried after another while the game's camera stays blind (no view bind group: only the sky and the
/// interface show), each given a moment to bring the picture back: the camera switched off and on (handed to the
/// renderer afresh), the 3D view drawn straight to the screen, a new camera put in its place. The
/// one that helps is kept for the next starts and named on the screen, so that a single run on the device both
/// mends it and tells what it was.
#[derive(Default)]
struct Kick {
    step: u8,
    /// frames since the step was taken
    t: u32,
    done: bool,
}

const KICK_NAMES: [&str; 4] = ["", "Kamera neu gestartet", "3D-Bild direkt auf den Bildschirm", "neue Kamera"];

#[allow(clippy::type_complexity)]
fn camera_kick(
    mut commands: Commands,
    mut cams: Query<(Entity, &mut Camera, &crate::player::GameCamera, &Transform, &Projection)>,
    mut k: Local<Kick>,
) {
    use std::sync::atomic::Ordering;
    if k.done {
        return;
    }
    let broken = VIEW_BROKEN.load(Ordering::SeqCst);
    let Ok((e, mut cam, gc, tf, proj)) = cams.single_mut() else { return };
    k.t += 1;
    if k.step == 0 {
        if broken > 45 {
            k.step = 1;
            k.t = 0;
            cam.is_active = false;
            crate::crashlog::push_live("→ Die Kamera zeigt nichts; ich probiere Gegenmaßnahmen aus …".into());
        }
        return;
    }
    // (the camera is switched back on the frame after it was switched off)
    if k.step == 1 && k.t == 1 {
        cam.is_active = true;
        VIEW_BROKEN.store(0, Ordering::SeqCst);
        return;
    }
    // (the picture back and staying for a while: this step helped)
    if broken == 0 && k.t > 150 {
        k.done = true;
        let keep = match k.step {
            2 => FIX_DIRECT,
            3 => CAMERA_FIX.load(Ordering::SeqCst),
            _ => 0,
        };
        if keep != 0 {
            let _ = std::fs::write(fix_path(), keep.to_string());
        }
        crate::crashlog::push_live(format!("→ Bild wieder da nach: {} (Schritt {}). Bitte ein Foto davon schicken.", KICK_NAMES[k.step as usize], k.step));
        return;
    }
    if broken < 45 || k.t < 60 {
        return;
    }
    // (still blind: the next remedy)
    k.step += 1;
    k.t = 0;
    VIEW_BROKEN.store(0, Ordering::SeqCst);
    match k.step {
        2 => {
            CAMERA_FIX.fetch_or(FIX_DIRECT, Ordering::SeqCst);
        }
        3 => {
            let (gc, tf, proj) = (gc.clone(), *tf, proj.clone());
            commands.entity(e).despawn();
            commands.spawn((
                Camera3d::default(),
                proj,
                bevy::core_pipeline::tonemapping::Tonemapping::None,
                tf,
                gc,
                DistanceFog { color: Color::srgb(0.56, 0.74, 0.96), falloff: FogFalloff::Exponential { density: 0.0036 }, ..default() },
                IsDefaultUiCamera,
                DespawnOnExit(crate::states::AppState::Playing),
            ));
        }
        _ => {
            k.done = true;
            CAMERA_FIX.store(0, Ordering::SeqCst);
            let _ = std::fs::remove_file(fix_path());
            crate::crashlog::push_live("→ Keine der Gegenmaßnahmen half. Bitte ein Foto davon schicken.".into());
        }
    }
}

/// What the game does not ask of the graphics chip on Android: arrays of textures and buffers in one binding ("bindless").
/// The Mali-G68's driver (r38p1) answers a descriptor set allocated from the pools those need with
/// VK_ERROR_FRAGMENTED_POOL, which wgpu holds to be impossible and panics on; Bevy catches the panic and goes on
/// without the camera's view bind group, and nothing of the world is drawn. Without these features Bevy takes its
/// plain path (one texture per binding), which every device can do and which draws the same picture.
/// `EMBERVILLAGE_BINDLESS=1` keeps them on Android; `EMBERVILLAGE_ANDROID=1` turns them off on the desktop too.
pub fn disabled_features() -> Option<bevy::render::settings::WgpuFeatures> {
    use bevy::render::settings::WgpuFeatures as F;
    if !crate::platform::android_like() || std::env::var("EMBERVILLAGE_BINDLESS").is_ok_and(|v| v == "1") {
        return None;
    }
    Some(
        F::TEXTURE_BINDING_ARRAY
            | F::BUFFER_BINDING_ARRAY
            | F::STORAGE_RESOURCE_BINDING_ARRAY
            | F::SAMPLED_TEXTURE_AND_STORAGE_BUFFER_ARRAY_NON_UNIFORM_INDEXING
            | F::STORAGE_TEXTURE_ARRAY_NON_UNIFORM_INDEXING
            | F::PARTIALLY_BOUND_BINDING_ARRAY,
    )
}

/// `EMBERVILLAGE_LIMITS=key=value,...` (desktop testing): the device's limits made no better than these, to see what
/// a weaker GPU does. Keys: storage (storage buffers per stage), uniform (uniform binding size), storage_size
/// (storage binding size), textures (sampled textures per stage), samplers, groups (bind groups), varyings
/// (inter-stage variables), attributes (vertex attributes), invocations (compute invocations per workgroup).
pub fn test_limits() -> Option<bevy::render::settings::WgpuLimits> {
    let spec = std::env::var("EMBERVILLAGE_LIMITS").ok()?;
    let mut l = bevy::render::settings::WgpuLimits { ..bevy::render::settings::WgpuLimits::default() };
    // (start from "no limit" for everything, then lower what is asked)
    let big = bevy::render::settings::WgpuLimits {
        max_storage_buffers_per_shader_stage: u32::MAX,
        max_uniform_buffer_binding_size: u32::MAX as _,
        max_storage_buffer_binding_size: u32::MAX as _,
        max_sampled_textures_per_shader_stage: u32::MAX,
        max_samplers_per_shader_stage: u32::MAX,
        max_bind_groups: u32::MAX,
        max_inter_stage_shader_variables: u32::MAX,
        max_vertex_attributes: u32::MAX,
        max_compute_invocations_per_workgroup: u32::MAX,
        max_storage_textures_per_shader_stage: u32::MAX,
        max_uniform_buffers_per_shader_stage: u32::MAX,
        max_dynamic_storage_buffers_per_pipeline_layout: u32::MAX,
        max_dynamic_uniform_buffers_per_pipeline_layout: u32::MAX,
        ..l.clone()
    };
    l = big;
    for kv in spec.split(',') {
        let Some((k, v)) = kv.split_once('=') else { continue };
        let Ok(v) = v.trim().parse::<u64>() else { continue };
        match k.trim() {
            "storage" => l.max_storage_buffers_per_shader_stage = v as u32,
            "uniform" => l.max_uniform_buffer_binding_size = v as _,
            "storage_size" => l.max_storage_buffer_binding_size = v as _,
            "textures" => l.max_sampled_textures_per_shader_stage = v as u32,
            "samplers" => l.max_samplers_per_shader_stage = v as u32,
            "groups" => l.max_bind_groups = v as u32,
            "varyings" => l.max_inter_stage_shader_variables = v as u32,
            "attributes" => l.max_vertex_attributes = v as u32,
            "invocations" => l.max_compute_invocations_per_workgroup = v as u32,
            "storage_textures" => l.max_storage_textures_per_shader_stage = v as u32,
            "uniforms" => l.max_uniform_buffers_per_shader_stage = v as u32,
            "dyn_storage" => l.max_dynamic_storage_buffers_per_pipeline_layout = v as u32,
            _ => {}
        }
    }
    info!("test limits: {spec}");
    Some(l)
}
