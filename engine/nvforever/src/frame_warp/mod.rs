//! Experimental NVIDIA Reflex 2 Frame Warp plugin for NVForever (Windows + Vulkan).
//!
//! Opt-in via `NVF_FRAME_WARP=1`.
//!
//! **Zero-breakage guarantee for DLSS and FSR 3.1:**
//! - NEVER calls `RawVulkanInitSettings::add_create_instance_callback` (which would
//!   disable `set_vulkan_library` and bypass Streamline's `sl.interposer.dll`!).
//! - Only registers a device callback (`add_create_device_callback`) in
//!   [`FrameWarpInitPlugin`] (added before `DefaultPlugins`) to append
//!   `VK_KHR_external_memory_win32` and `VK_KHR_external_semaphore_win32` when supported.
//! - Runs in `Core3d` strictly **after** `Core3dSystems::PostProcess` and `hdr_expand`
//!   (after DLSS SR / FSR 3.1 / tonemapping / HDR expansion) and **before**
//!   `frame_gen::capture_hudless` and `ui_pass`, so `ViewTarget::main_texture()` is
//!   already HUD-less and Bevy draws the crisp HUD on top of the warped frame.

use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, AtomicU8, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

#[cfg(windows)]
use bevy::camera::CameraMainTextureUsages;
use bevy::camera::{CameraUpdateSystems, NormalizedRenderTarget};
#[cfg(windows)]
use bevy::core_pipeline::prepass::ViewPrepassTextures;
#[cfg(windows)]
use bevy::core_pipeline::{Core3d, Core3dSystems};
#[cfg(windows)]
use bevy::input::mouse::AccumulatedMouseMotion;
#[cfg(windows)]
use bevy::input::InputSystems;
use bevy::prelude::*;
#[cfg(windows)]
use bevy::render::camera::ExtractedCamera;
#[cfg(windows)]
use bevy::render::renderer::raw_vulkan_init::RawVulkanInitSettings;
#[cfg(windows)]
use bevy::render::renderer::{
    FlushCommands, RenderDevice, RenderInstance, RenderQueue, ViewQuery,
};
#[cfg(windows)]
use bevy::render::view::{
    prepare_view_targets, ExtractedView, ViewDepthStencilTexture, ViewTarget,
};
#[cfg(windows)]
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::transform::TransformSystems;
#[cfg(windows)]
use bevy::ui_render::ui_pass;
#[cfg(windows)]
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

#[cfg(windows)]
mod ngx_d3d12;
#[cfg(windows)]
mod vk_d3d12_bridge;

/// Master prototype switch: `NVF_FRAME_WARP=1`.
pub static ENABLED: LazyLock<bool> = LazyLock::new(|| {
    std::env::var("NVF_FRAME_WARP").is_ok_and(|v| matches!(v.trim(), "1" | "true" | "on"))
});

/// Optional A/B switch: `NVF_FRAME_WARP_PTR_MATS=1` passes the 4 individual camera matrix
/// pointers instead of `Latewarp.MatrixBuffer`.
static USE_PTR_MATS: LazyLock<bool> = LazyLock::new(|| {
    std::env::var("NVF_FRAME_WARP_PTR_MATS")
        .is_ok_and(|v| matches!(v.trim(), "1" | "true" | "on"))
});

/// Visual comparison modes for verifying Reflex 2 Frame Warp (`NVF_FRAME_WARP_DEBUG`,
/// Settings -> Debug, or `F4` in-game).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum FrameWarpDebugMode {
    #[default]
    Off = 0,
    /// Left half: unwarped rendered frame; right half: Reflex 2 warped output.
    SplitScreen = 1,
    /// Darkened frame overlaid with a false-color diff heatmap highlighting shifted pixels
    /// and disocclusion borders.
    Heatmap = 2,
    /// Left half: Reflex 2 warped output; right half: false-color diff heatmap.
    SplitHeatmap = 3,
}

impl FrameWarpDebugMode {
    pub const ALL: [Self; 4] = [Self::Off, Self::SplitScreen, Self::Heatmap, Self::SplitHeatmap];

    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::SplitScreen,
            2 => Self::Heatmap,
            3 => Self::SplitHeatmap,
            _ => Self::Off,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::SplitScreen => "Split screen",
            Self::Heatmap => "Diff heatmap",
            Self::SplitHeatmap => "Split + heatmap",
        }
    }

    pub fn stored(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::SplitScreen => "split",
            Self::Heatmap => "heatmap",
            Self::SplitHeatmap => "both",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        let t = text.trim();
        if t.eq_ignore_ascii_case("off") || t == "0" || t.eq_ignore_ascii_case("false") {
            return Some(Self::Off);
        }
        if t.eq_ignore_ascii_case("split") || t.eq_ignore_ascii_case("split screen") || t == "1" {
            return Some(Self::SplitScreen);
        }
        if t.eq_ignore_ascii_case("diff")
            || t.eq_ignore_ascii_case("heatmap")
            || t.eq_ignore_ascii_case("diff heatmap")
            || t.eq_ignore_ascii_case("true")
            || t.eq_ignore_ascii_case("on")
            || t == "2"
        {
            return Some(Self::Heatmap);
        }
        if t.eq_ignore_ascii_case("both")
            || t.eq_ignore_ascii_case("split-heatmap")
            || t.eq_ignore_ascii_case("split + heatmap")
            || t == "3"
        {
            return Some(Self::SplitHeatmap);
        }
        None
    }

    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::SplitScreen,
            Self::SplitScreen => Self::Heatmap,
            Self::Heatmap => Self::SplitHeatmap,
            Self::SplitHeatmap => Self::Off,
        }
    }
}

#[derive(Default)]
struct DebugShared {
    enabled: AtomicBool,
    mode: AtomicU8,
    show_stats: AtomicBool,
}

/// Shared enable toggle, debug-view mode, and stats HUD switch synchronized between the
/// main app (Settings / hotkeys) and the render thread (`frame_warp_pass`).
#[derive(Resource, Clone)]
pub struct FrameWarpDebugControl {
    inner: Arc<DebugShared>,
}

impl Default for FrameWarpDebugControl {
    fn default() -> Self {
        let initial_mode = std::env::var("NVF_FRAME_WARP_DEBUG")
            .ok()
            .and_then(|v| FrameWarpDebugMode::parse(&v))
            .unwrap_or(FrameWarpDebugMode::Off);
        let initial_stats = std::env::var("NVF_FRAME_WARP_STATS")
            .is_ok_and(|v| matches!(v.trim(), "1" | "true" | "on"));
        Self {
            inner: Arc::new(DebugShared {
                enabled: AtomicBool::new(*ENABLED),
                mode: AtomicU8::new(initial_mode as u8),
                show_stats: AtomicBool::new(initial_stats),
            }),
        }
    }
}

impl FrameWarpDebugControl {
    pub fn enabled(&self) -> bool {
        self.inner.enabled.load(Ordering::Relaxed)
    }

    pub fn set_enabled(&self, on: bool) {
        self.inner.enabled.store(on, Ordering::Relaxed);
    }

    pub fn mode(&self) -> FrameWarpDebugMode {
        FrameWarpDebugMode::from_u8(self.inner.mode.load(Ordering::Relaxed))
    }

    pub fn set_mode(&self, mode: FrameWarpDebugMode) {
        self.inner.mode.store(mode as u8, Ordering::Relaxed);
    }

    pub fn cycle_mode(&self) -> FrameWarpDebugMode {
        let next = self.mode().next();
        self.set_mode(next);
        next
    }

    pub fn show_stats(&self) -> bool {
        self.inner.show_stats.load(Ordering::Relaxed)
    }

    pub fn set_show_stats(&self, on: bool) {
        self.inner.show_stats.store(on, Ordering::Relaxed);
    }

    pub fn toggle_stats(&self) -> bool {
        let prev = self.inner.show_stats.fetch_xor(true, Ordering::Relaxed);
        !prev
    }
}

#[derive(Default)]
struct TelemetryInner {
    active: AtomicBool,
    bridge_ready: AtomicBool,
    failed: AtomicBool,
    evaluated_frames: AtomicU64,
    warped_frames: AtomicU64,
    yaw_delta_millideg: AtomicI32,
    pitch_delta_millideg: AtomicI32,
    shift_px_x10: AtomicI32,
    last_warp_us: AtomicU32,
    size_packed: AtomicU64,
}

/// Lock-free telemetry written by `frame_warp_pass` and read by the top-left HUD overlay.
#[derive(Resource, Clone, Default)]
pub struct FrameWarpTelemetry {
    inner: Arc<TelemetryInner>,
}

impl FrameWarpTelemetry {
    fn record_frame(
        &self,
        yaw_deg: f32,
        pitch_deg: f32,
        shift_px: f32,
        warp_us: u32,
        width: u32,
        height: u32,
    ) {
        self.inner.evaluated_frames.fetch_add(1, Ordering::Relaxed);
        if yaw_deg.abs() > 0.001 || pitch_deg.abs() > 0.001 || shift_px > 0.05 {
            self.inner.warped_frames.fetch_add(1, Ordering::Relaxed);
        }
        self.inner
            .yaw_delta_millideg
            .store((yaw_deg * 1000.0).round() as i32, Ordering::Relaxed);
        self.inner
            .pitch_delta_millideg
            .store((pitch_deg * 1000.0).round() as i32, Ordering::Relaxed);
        self.inner
            .shift_px_x10
            .store((shift_px * 10.0).round() as i32, Ordering::Relaxed);
        self.inner.last_warp_us.store(warp_us, Ordering::Relaxed);
        self.inner
            .size_packed
            .store(((width as u64) << 32) | (height as u64), Ordering::Relaxed);
    }
}

/// Latest camera matrices sampled on the main thread after `TransformSystems::Propagate`
/// and early in `PreUpdate` from raw `AccumulatedMouseMotion`, shared via `Arc` with the
/// render thread so `Latewarp.MatrixBuffer` reflects the newest camera look pose even before
/// `PostUpdate` completes on the pipelined simulation frame.
#[derive(Resource, Clone, Default)]
pub struct LatestCameraMatrices {
    pub inner: Arc<Mutex<CameraPoseBuffer>>,
}

#[derive(Default, Clone, Copy)]
pub struct CameraPoseBuffer {
    pub base: Option<CameraSnapshot>,
    pub latest: Option<CameraSnapshot>,
}

#[derive(Clone, Copy)]
pub struct CameraSnapshot {
    pub view_from_world: Mat4,
    pub clip_from_view: Mat4,
}

/// Registers Vulkan external-memory / external-semaphore device extensions before
/// `DefaultPlugins` creates the renderer.
pub struct FrameWarpInitPlugin;

impl Plugin for FrameWarpInitPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(windows)]
        register_vulkan_interop_extensions(app);
        #[cfg(not(windows))]
        let _ = app;
    }
}

/// Sets up late camera sampling, debug modes, telemetry HUD, and the `Core3d` Frame Warp
/// pass on `RenderApp` (added after `DefaultPlugins`).
pub struct FrameWarpPlugin;

impl Plugin for FrameWarpPlugin {
    fn build(&self, app: &mut App) {
        let shared_cam = LatestCameraMatrices::default();
        let debug_ctrl = FrameWarpDebugControl::default();
        let telemetry = FrameWarpTelemetry::default();
        app.insert_resource(shared_cam.clone())
            .insert_resource(debug_ctrl.clone())
            .insert_resource(telemetry.clone());

        #[cfg(windows)]
        {
            app.add_systems(
                PreUpdate,
                sample_preupdate_mouse_look.after(InputSystems),
            )
            .add_systems(Update, (handle_debug_keys, update_debug_hud))
            .add_systems(
                PostUpdate,
                sample_latest_camera
                    .after(TransformSystems::Propagate)
                    .after(CameraUpdateSystems),
            );

            let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
                return;
            };
            render_app
                .init_resource::<FrameWarpState>()
                .insert_resource(shared_cam)
                .insert_resource(debug_ctrl)
                .insert_resource(telemetry)
                .add_systems(
                    Render,
                    prepare_main_texture_usages
                        .in_set(RenderSystems::PrepareViews)
                        .before(prepare_view_targets),
                )
                .add_systems(
                    Core3d,
                    (
                        ApplyDeferred
                            .after(Core3dSystems::PostProcess)
                            .after(crate::hdr::hdr_expand),
                        frame_warp_pass,
                    )
                        .chain()
                        .before(crate::frame_gen::capture_hudless)
                        .before(ui_pass),
                );
        }
    }
}

/// Applies fresh `PreUpdate` mouse movement on top of the previous frame's camera pose
/// so `RenderApp` receives newest mouse look immediately without waiting for `PostUpdate`.
#[cfg(windows)]
fn sample_preupdate_mouse_look(
    ctrl: Res<FrameWarpDebugControl>,
    motion: Res<AccumulatedMouseMotion>,
    play_state: Option<Res<State<nvf_play::PlayState>>>,
    bindings: Option<Res<nvf_play::bindings::Bindings>>,
    cursor: Query<&CursorOptions, With<PrimaryWindow>>,
    latest: Res<LatestCameraMatrices>,
) {
    if !ctrl.enabled() || motion.delta == Vec2::ZERO {
        return;
    }
    let playing = play_state.is_none_or(|s| *s.get() == nvf_play::PlayState::Playing);
    let grabbed = cursor
        .single()
        .is_ok_and(|c| c.grab_mode != CursorGrabMode::None);
    if !playing || !grabbed {
        return;
    }
    let sens = bindings.as_ref().map_or(0.002, |b| b.mouse_sensitivity);
    let vert = bindings
        .as_ref()
        .map_or(1.0, |b| b.vertical_sensitivity());
    let inv = bindings.as_ref().is_some_and(|b| b.invert_y);
    let dyaw = motion.delta.x * sens;
    let dpitch = -motion.delta.y * sens * vert * if inv { -1.0 } else { 1.0 };
    if let Ok(mut guard) = latest.inner.lock() {
        if let Some(base) = guard.base {
            let rot = Mat4::from_rotation_x(-dpitch) * Mat4::from_rotation_y(dyaw);
            guard.latest = Some(CameraSnapshot {
                view_from_world: rot * base.view_from_world,
                clip_from_view: base.clip_from_view,
            });
        }
    }
}

/// Samples the main gameplay camera's world-to-view and projection matrices on the main
/// thread after `TransformSystems::Propagate`.
#[cfg(windows)]
fn sample_latest_camera(
    cams: Query<(&GlobalTransform, &Camera), crate::fly::WorldCamera>,
    latest: Res<LatestCameraMatrices>,
) {
    let Ok((transform, camera)) = cams.single() else {
        return;
    };
    if !camera.is_active {
        return;
    }
    let snapshot = CameraSnapshot {
        view_from_world: transform.to_matrix().inverse(),
        clip_from_view: camera.clip_from_view(),
    };
    if let Ok(mut guard) = latest.inner.lock() {
        guard.base = Some(snapshot);
        guard.latest = Some(snapshot);
    }
}

/// Ensures the main window view's `ViewTarget` main textures include `COPY_SRC | COPY_DST`
/// so Vulkan can copy HUD-less color out to D3D12 and copy the warped output back.
#[cfg(windows)]
fn prepare_main_texture_usages(
    mut views: Query<(&ExtractedCamera, &mut CameraMainTextureUsages)>,
) {
    for (camera, mut usages) in &mut views {
        if matches!(camera.target, Some(NormalizedRenderTarget::Window(_))) {
            usages.0 |= wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST;
        }
    }
}

/// Appends `VK_KHR_external_memory_win32` and `VK_KHR_external_semaphore_win32`
/// via `add_create_device_callback` ONLY — keeping `set_vulkan_library` (Streamline
/// DLSS/Reflex interposer) completely untouched.
#[cfg(windows)]
fn register_vulkan_interop_extensions(app: &mut App) {
    let mut settings = app.world_mut().get_resource_or_init::<RawVulkanInitSettings>();
    // SAFETY: We only append extensions that the physical device actually supports
    // and never remove any feature or extension requested by wgpu/Streamline.
    unsafe {
        settings.add_create_device_callback(|args, adapter, _additional| {
            let wanted = [
                ash::khr::external_memory_win32::NAME,
                ash::khr::external_semaphore_win32::NAME,
            ];
            let caps = adapter.physical_device_capabilities();
            for ext in wanted {
                if caps.supports_extension(ext) && !args.extensions.contains(&ext) {
                    args.extensions.push(ext);
                }
            }
        });
    }
}

#[cfg(windows)]
const DEPTH_TO_R32F_WGSL: &str = "
@group(0) @binding(0) var source: texture_depth_2d;
@group(0) @binding(1) var<uniform> dst_size: vec4<u32>;

const FIRST_PERSON_DEPTH_SHARE: f32 = 0.015625;

@vertex fn vertex(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

@fragment fn fragment(@builtin(position) p: vec4<f32>) -> @location(0) f32 {
    let src_dims = vec2<f32>(textureDimensions(source));
    let dst_dims = max(vec2<f32>(dst_size.xy), vec2<f32>(1.0, 1.0));
    let at = min(
        vec2<i32>(p.xy * src_dims / dst_dims),
        max(vec2<i32>(textureDimensions(source)) - vec2<i32>(1, 1), vec2<i32>(0, 0)),
    );
    let z = textureLoad(source, at, 0);
    if z > 1.0 - FIRST_PERSON_DEPTH_SHARE {
        return clamp(1.0 - (1.0 - z) / FIRST_PERSON_DEPTH_SHARE, 0.0, 1.0);
    }
    return z;
}
";

#[cfg(windows)]
struct DepthCopyResources {
    layout: wgpu::BindGroupLayout,
    pipeline: wgpu::RenderPipeline,
    size_buf: wgpu::Buffer,
    r32f_tex: wgpu::Texture,
    r32f_view: wgpu::TextureView,
    extent: (u32, u32),
}

#[cfg(windows)]
impl DepthCopyResources {
    fn new(device: &wgpu::Device, width: u32, height: u32) -> Self {
        use wgpu::util::DeviceExt as _;

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("frame_warp_depth_to_r32f"),
            source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Borrowed(DEPTH_TO_R32F_WGSL)),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("frame_warp_depth_layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("frame_warp_depth_pipeline_layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let targets = [Some(wgpu::ColorTargetState {
            format: wgpu::TextureFormat::R32Float,
            blend: None,
            write_mask: wgpu::ColorWrites::ALL,
        })];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("frame_warp_depth_to_r32f"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vertex"),
                compilation_options: default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fragment"),
                compilation_options: default(),
                targets: &targets,
            }),
            primitive: default(),
            depth_stencil: None,
            multisample: default(),
            multiview_mask: None,
            cache: None,
        });
        let bytes: Vec<u8> = [width, height, 0u32, 0u32]
            .into_iter()
            .flat_map(u32::to_ne_bytes)
            .collect();
        let size_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("frame_warp_depth_dst_size"),
            contents: &bytes,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let (r32f_tex, r32f_view) = create_r32f_depth_tex(device, width, height);
        Self { layout, pipeline, size_buf, r32f_tex, r32f_view, extent: (width, height) }
    }

    fn ensure_size(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, width: u32, height: u32) {
        if self.extent == (width, height) {
            return;
        }
        let (tex, view) = create_r32f_depth_tex(device, width, height);
        self.r32f_tex = tex;
        self.r32f_view = view;
        self.extent = (width, height);
        let bytes: Vec<u8> = [width, height, 0u32, 0u32]
            .into_iter()
            .flat_map(u32::to_ne_bytes)
            .collect();
        queue.write_buffer(&self.size_buf, 0, &bytes);
    }

    fn encode(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        depth_view: &wgpu::TextureView,
    ) {
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("frame_warp_depth_group"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(depth_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: self.size_buf.as_entire_binding(),
                },
            ],
        });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("frame_warp_depth_to_r32f"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.r32f_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(windows)]
fn create_r32f_depth_tex(
    device: &wgpu::Device,
    width: u32,
    height: u32,
) -> (wgpu::Texture, wgpu::TextureView) {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("frame_warp_depth_r32f"),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::R32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    (tex, view)
}

#[cfg(windows)]
#[derive(Resource, Default)]
struct FrameWarpState {
    bridge: Option<Mutex<vk_d3d12_bridge::VkD3d12Bridge>>,
    depth_copy: Option<DepthCopyResources>,
    debug_composite: Option<DebugCompositeResources>,
    failed_once: bool,
    warned_no_depth: bool,
    warned_format: bool,
    last_rendered: Option<CameraSnapshot>,
    last_log: Option<Instant>,
}

#[cfg(windows)]
const DEBUG_COMPOSITE_WGSL: &str = "
@group(0) @binding(0) var pre_tex: texture_2d<f32>;
@group(0) @binding(1) var post_tex: texture_2d<f32>;
@group(0) @binding(2) var<uniform> params: vec4<u32>; // x=width, y=height, z=mode

@vertex fn vertex(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

fn heatmap_color(pre_rgb: vec3<f32>, post_rgb: vec3<f32>) -> vec3<f32> {
    let delta = abs(post_rgb - pre_rgb);
    let lum_diff = dot(delta, vec3<f32>(0.2126, 0.7152, 0.0722));
    let max_diff = max(max(delta.r, delta.g), delta.b);
    let m = max(lum_diff, max_diff);
    let lum = dot(clamp(post_rgb, vec3<f32>(0.0), vec3<f32>(4.0)), vec3<f32>(0.2126, 0.7152, 0.0722));
    let base = vec3<f32>(0.02, 0.03, 0.06) + lum * vec3<f32>(0.06, 0.08, 0.14);
    if m < 0.0005 {
        return base;
    }
    let t = clamp(sqrt(m * 12.0), 0.0, 1.0);
    var heat: vec3<f32>;
    if t < 0.5 {
        let u = t * 2.0;
        heat = mix(vec3<f32>(0.0, 0.90, 1.0), vec3<f32>(1.0, 0.95, 0.1), u);
    } else {
        let u = (t - 0.5) * 2.0;
        heat = mix(vec3<f32>(1.0, 0.95, 0.1), vec3<f32>(1.0, 0.1, 0.65), u);
    }
    return base + heat * (0.65 + 1.15 * t);
}

@fragment fn fragment(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    let dims = vec2<i32>(max(vec2<u32>(params.xy), vec2<u32>(1u, 1u)));
    let xy = clamp(vec2<i32>(p.xy), vec2<i32>(0, 0), dims - vec2<i32>(1, 1));
    let pre = textureLoad(pre_tex, xy, 0);
    let post = textureLoad(post_tex, xy, 0);
    let mode = params.z;
    let half_x = f32(dims.x) * 0.5;
    let on_divider = abs(p.x - half_x) < 2.0;
    let on_border = xy.x < 3 || xy.x > dims.x - 4 || xy.y < 3 || xy.y > dims.y - 4;

    if mode == 1u {
        if on_divider {
            return vec4<f32>(1.0, 0.80, 0.15, 1.0);
        }
        if xy.y < 5 {
            if p.x < half_x {
                return vec4<f32>(0.15, 0.55, 1.0, 1.0);
            }
            return vec4<f32>(0.15, 1.0, 0.45, 1.0);
        }
        if p.x < half_x {
            return vec4<f32>(pre.rgb * vec3<f32>(0.92, 0.97, 1.06), pre.a);
        }
        return post;
    }
    if mode == 2u {
        if on_border {
            return vec4<f32>(0.0, 0.90, 1.0, 1.0);
        }
        return vec4<f32>(heatmap_color(pre.rgb, post.rgb), post.a);
    }
    if mode == 3u {
        if on_divider {
            return vec4<f32>(1.0, 0.80, 0.15, 1.0);
        }
        if xy.y < 5 {
            if p.x < half_x {
                return vec4<f32>(0.15, 1.0, 0.45, 1.0);
            }
            return vec4<f32>(1.0, 0.15, 0.65, 1.0);
        }
        if p.x < half_x {
            return post;
        }
        return vec4<f32>(heatmap_color(pre.rgb, post.rgb), post.a);
    }
    return post;
}
";

#[cfg(windows)]
struct DebugCompositeResources {
    layout: wgpu::BindGroupLayout,
    pipeline: wgpu::RenderPipeline,
    params_buf: wgpu::Buffer,
    pre_tex: wgpu::Texture,
    pre_view: wgpu::TextureView,
    post_tex: wgpu::Texture,
    post_view: wgpu::TextureView,
    extent: (u32, u32),
    format: wgpu::TextureFormat,
    mode: u32,
}

#[cfg(windows)]
fn create_debug_snap_tex(
    device: &wgpu::Device,
    label: &str,
    width: u32,
    height: u32,
    format: wgpu::TextureFormat,
) -> (wgpu::Texture, wgpu::TextureView) {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    (tex, view)
}

#[cfg(windows)]
impl DebugCompositeResources {
    fn new(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
        mode: FrameWarpDebugMode,
    ) -> Self {
        use wgpu::util::DeviceExt as _;

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("frame_warp_debug_composite"),
            source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Borrowed(DEBUG_COMPOSITE_WGSL)),
        });
        let tex_entry = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: false },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("frame_warp_debug_layout"),
            entries: &[
                tex_entry(0),
                tex_entry(1),
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("frame_warp_debug_pipeline_layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let targets = [Some(wgpu::ColorTargetState {
            format,
            blend: None,
            write_mask: wgpu::ColorWrites::ALL,
        })];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("frame_warp_debug_composite"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vertex"),
                compilation_options: default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fragment"),
                compilation_options: default(),
                targets: &targets,
            }),
            primitive: default(),
            depth_stencil: None,
            multisample: default(),
            multiview_mask: None,
            cache: None,
        });
        let mode_u = mode as u32;
        let bytes: Vec<u8> = [width, height, mode_u, 0u32]
            .into_iter()
            .flat_map(u32::to_ne_bytes)
            .collect();
        let params_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("frame_warp_debug_params"),
            contents: &bytes,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let (pre_tex, pre_view) =
            create_debug_snap_tex(device, "frame_warp_debug_pre", width, height, format);
        let (post_tex, post_view) =
            create_debug_snap_tex(device, "frame_warp_debug_post", width, height, format);
        Self {
            layout,
            pipeline,
            params_buf,
            pre_tex,
            pre_view,
            post_tex,
            post_view,
            extent: (width, height),
            format,
            mode: mode_u,
        }
    }

    fn sync_params(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
        mode: FrameWarpDebugMode,
    ) {
        if self.extent != (width, height) {
            let (pre_tex, pre_view) =
                create_debug_snap_tex(device, "frame_warp_debug_pre", width, height, self.format);
            let (post_tex, post_view) =
                create_debug_snap_tex(device, "frame_warp_debug_post", width, height, self.format);
            self.pre_tex = pre_tex;
            self.pre_view = pre_view;
            self.post_tex = post_tex;
            self.post_view = post_view;
            self.extent = (width, height);
        }
        let mode_u = mode as u32;
        if self.mode != mode_u || self.extent == (width, height) {
            self.mode = mode_u;
            let bytes: Vec<u8> = [width, height, mode_u, 0u32]
                .into_iter()
                .flat_map(u32::to_ne_bytes)
                .collect();
            queue.write_buffer(&self.params_buf, 0, &bytes);
        }
    }

    fn encode(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        dst_view: &wgpu::TextureView,
    ) {
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("frame_warp_debug_group"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&self.pre_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&self.post_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: self.params_buf.as_entire_binding(),
                },
            ],
        });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("frame_warp_debug_composite"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: dst_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
    }
}

/// Computes `(yaw_deg, pitch_deg, estimated_shift_px)` between `rendered` and `target` cameras.
fn camera_pose_delta(
    rendered: &CameraSnapshot,
    target: &CameraSnapshot,
    width: u32,
    height: u32,
) -> (f32, f32, f32) {
    let rel = target.view_from_world * rendered.view_from_world.inverse();
    let fwd = rel.transform_vector3(Vec3::NEG_Z);
    let dyaw = (-fwd.x).atan2(-fwd.z);
    let dpitch = fwd.y.atan2((-fwd.z).hypot(fwd.x));
    let fx = 0.5 * (width as f32) * rendered.clip_from_view.x_axis.x.abs();
    let fy = 0.5 * (height as f32) * rendered.clip_from_view.y_axis.y.abs();
    let shift_px = (dyaw * fx).hypot(dpitch * fy);
    (dyaw.to_degrees(), dpitch.to_degrees(), shift_px)
}

#[cfg(windows)]
fn resolve_feature_dir() -> std::path::PathBuf {
    if let Some(dir) = std::env::var_os("NVF_DLSS_DIR").filter(|s| !s.is_empty()) {
        return std::path::PathBuf::from(dir);
    }
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    exe_dir.join("dlss")
}

/// Runs Frame Warp on the main 3D window view right before `ui_pass`.
#[cfg(windows)]
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn frame_warp_pass(
    view: ViewQuery<(
        &ExtractedCamera,
        &ExtractedView,
        &ViewTarget,
        Option<&ViewPrepassTextures>,
        Option<&ViewDepthStencilTexture>,
    )>,
    mut state: ResMut<FrameWarpState>,
    latest_cam: Res<LatestCameraMatrices>,
    debug_ctrl: Res<FrameWarpDebugControl>,
    telemetry: Res<FrameWarpTelemetry>,
    render_instance: Res<RenderInstance>,
    render_device: Res<RenderDevice>,
    render_queue: Res<RenderQueue>,
    mut flush: FlushCommands,
) {
    if !debug_ctrl.enabled() {
        telemetry.inner.active.store(false, Ordering::Relaxed);
        if state.debug_composite.is_some() {
            state.debug_composite = None;
        }
        return;
    }
    telemetry.inner.active.store(true, Ordering::Relaxed);

    if state.failed_once {
        telemetry.inner.failed.store(true, Ordering::Relaxed);
        return;
    }

    let (camera, extracted_view, view_target, prepass, main_depth) = view.into_inner();
    if !matches!(camera.target, Some(NormalizedRenderTarget::Window(_))) {
        return;
    }

    let main_tex = view_target.main_texture();
    let size = main_tex.size();
    if size.width == 0 || size.height == 0 {
        return;
    }

    let hdr = match main_tex.format() {
        wgpu::TextureFormat::Rgba16Float => true,
        wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Rgba8UnormSrgb => false,
        other => {
            if !state.warned_format {
                warn!("frame_warp: unsupported main_texture format {other:?}; skipping");
                state.warned_format = true;
            }
            return;
        }
    };

    let depth_view: &wgpu::TextureView =
        if let Some(prepass_depth) = prepass.and_then(|p| p.depth.as_ref()) {
            &prepass_depth.texture.default_view
        } else if let Some(main_d) = main_depth.filter(|d| {
            d.texture().usage().contains(wgpu::TextureUsages::TEXTURE_BINDING)
                && d.texture().sample_count() == 1
        }) {
            let Some(v) = main_d.attachment.depth_stencil_views().depth_only_view() else {
                return;
            };
            v
        } else {
            if !state.warned_no_depth {
                warn!("frame_warp: no readable depth texture on view; skipping");
                state.warned_no_depth = true;
            }
            return;
        };

    let rendered = CameraSnapshot {
        view_from_world: extracted_view.world_from_view.to_matrix().inverse(),
        clip_from_view: extracted_view.clip_from_view,
    };
    let target = latest_cam
        .inner
        .lock()
        .ok()
        .and_then(|g| g.latest)
        .unwrap_or(rendered);

    let wgpu_dev = render_device.wgpu_device();
    let wgpu_inst: &wgpu::Instance = &render_instance;
    let wgpu_queue: &wgpu::Queue = &render_queue;
    let main_wgpu: &wgpu::Texture = main_tex;

    let debug_mode = debug_ctrl.mode();
    let use_debug_composite = debug_mode != FrameWarpDebugMode::Off
        && main_wgpu.usage().contains(wgpu::TextureUsages::RENDER_ATTACHMENT);

    if use_debug_composite {
        let fmt = main_wgpu.format();
        let recreate = state
            .debug_composite
            .as_ref()
            .is_none_or(|c| c.format != fmt);
        if recreate {
            info!(
                "frame_warp: debug composite active ({}x{}, format={fmt:?})",
                size.width, size.height
            );
            state.debug_composite = Some(DebugCompositeResources::new(
                wgpu_dev,
                size.width,
                size.height,
                fmt,
                debug_mode,
            ));
        }
        if let Some(comp) = state.debug_composite.as_mut() {
            comp.sync_params(wgpu_dev, wgpu_queue, size.width, size.height, debug_mode);
        }
    } else {
        if debug_mode != FrameWarpDebugMode::Off {
            warn!(
                "frame_warp: main_texture lacks RENDER_ATTACHMENT usage ({:?}); debug view unavailable",
                main_wgpu.usage()
            );
        }
        if state.debug_composite.is_some() {
            state.debug_composite = None;
        }
    }

    // Prepare depth -> R32Float helper on wgpu.
    let pre_tex_copy = if use_debug_composite {
        state.debug_composite.as_ref().map(|c| c.pre_tex.clone())
    } else {
        None
    };
    let depth_copy = state
        .depth_copy
        .get_or_insert_with(|| DepthCopyResources::new(wgpu_dev, size.width, size.height));
    depth_copy.ensure_size(wgpu_dev, wgpu_queue, size.width, size.height);

    // 1. Flush all prior `Core3d` encoders (MainPass, DLSS/FSR, PostProcess, hdr_expand)
    //    so their GPU work is submitted before our raw Vulkan interop commands.
    flush.flush();

    // 2. Convert depth to R32Float, optionally snapshot the unwarped `main_tex` for debug
    //    visualization, and transition `main_tex` & `r32f_tex` to `COPY_SRC`.
    {
        let mut encoder = wgpu_dev.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("frame_warp_prepare_copies"),
        });
        depth_copy.encode(wgpu_dev, &mut encoder, depth_view);
        if let Some(pre_tex) = pre_tex_copy.as_ref() {
            encoder.copy_texture_to_texture(
                main_wgpu.as_image_copy(),
                pre_tex.as_image_copy(),
                size,
            );
        }
        encoder.transition_resources(
            std::iter::empty(),
            [
                wgpu::TextureTransition {
                    texture: main_wgpu,
                    selector: None,
                    state: wgpu::TextureUses::COPY_SRC,
                },
                wgpu::TextureTransition {
                    texture: &depth_copy.r32f_tex,
                    selector: None,
                    state: wgpu::TextureUses::COPY_SRC,
                },
            ]
            .into_iter(),
        );
        wgpu_queue.submit([encoder.finish()]);
    }

    let src_depth = {
        let Some(r32f_tex) = state.depth_copy.as_ref().map(|d| &d.r32f_tex) else {
            return;
        };
        let Some(hal_depth) = (unsafe { r32f_tex.as_hal::<wgpu::hal::api::Vulkan>() }) else {
            return;
        };
        unsafe { hal_depth.raw_handle() }
    };

    unsafe {
        let Some(hal_inst) = wgpu_inst.as_hal::<wgpu::hal::api::Vulkan>() else {
            return;
        };
        let Some(hal_dev) = wgpu_dev.as_hal::<wgpu::hal::api::Vulkan>() else {
            return;
        };
        let Some(hal_color) = main_tex.as_hal::<wgpu::hal::api::Vulkan>() else {
            return;
        };

        let vk_instance = hal_inst.shared_instance().raw_instance();
        let vk_phys = hal_dev.raw_physical_device();
        let vk_device = hal_dev.raw_device();
        let vk_queue_family = hal_dev.queue_family_index();
        let src_color = hal_color.raw_handle();

        // Lazy-init the D3D12 bridge on the first 3D frame.
        if state.bridge.is_none() {
            let mut id_props = ash::vk::PhysicalDeviceIDProperties::default();
            let mut props2 = ash::vk::PhysicalDeviceProperties2::default().push_next(&mut id_props);
            vk_instance.get_physical_device_properties2(vk_phys, &mut props2);

            if id_props.device_luid_valid == 0 {
                warn!("frame_warp: Vulkan physical device has no valid Windows LUID; disabling");
                state.failed_once = true;
                return;
            }

            let feature_dir = resolve_feature_dir();
            let exe_dir = std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| d.to_path_buf()))
                .unwrap_or_else(|| std::path::PathBuf::from("."));
            let log_dir = exe_dir.join("logs").join("ngx_latewarp");

            match vk_d3d12_bridge::VkD3d12Bridge::new(
                vk_instance,
                vk_device,
                vk_queue_family,
                id_props.device_luid,
                &feature_dir,
                &log_dir,
            ) {
                Ok(bridge) => {
                    info!(
                        "frame_warp: Vulkan<->D3D12 bridge initialized from {}",
                        feature_dir.display()
                    );
                    telemetry.inner.bridge_ready.store(true, Ordering::Relaxed);
                    state.bridge = Some(Mutex::new(bridge));
                }
                Err(why) => {
                    warn!("frame_warp: disabled ({why})");
                    telemetry.inner.failed.store(true, Ordering::Relaxed);
                    state.failed_once = true;
                    return;
                }
            }
        }

        let mut failed = false;
        let mut log_sample: Option<(f32, f32, f32, u32)> = None;
        if let Some(bridge_mtx) = state.bridge.as_ref() {
            if let Ok(mut bridge) = bridge_mtx.lock() {
                if let Err(why) = bridge
                    .ensure_textures(vk_instance, vk_phys, vk_device, size.width, size.height, hdr)
                {
                    warn!("frame_warp: shared texture allocation failed ({why})");
                    failed = true;
                } else {
                    let t_warp = Instant::now();
                    if let Err(why) = bridge.wait_d3d12_idle() {
                        warn!("frame_warp: D3D12 idle wait failed ({why})");
                        failed = true;
                    } else {
                        // Compute row-major [M, inverse(M)] and write to the persistently mapped D3D12 upload buffer.
                        let mats = ngx_d3d12::build_matrix_buffer(
                            target.view_from_world,
                            target.clip_from_view,
                            rendered.view_from_world,
                            rendered.clip_from_view,
                        );
                        bridge.write_matrix_buffer(&mats);

                        let v = bridge.sync.value;
                        bridge.sync.value = v + 2;

                        // 3. Copy `main_tex` and `depth_r32f` -> D3D12 shared images, signal `v + 1`.
                        if let Err(why) =
                            bridge.submit_copy_in(wgpu_queue, src_color, src_depth, v + 1)
                        {
                            warn!("frame_warp: Vulkan copy-in failed ({why})");
                            failed = true;
                        } else if let Err(why) = bridge.execute_d3d12_warp(
                            v + 1,
                            v + 2,
                            ngx_d3d12::bevy_mat4_to_ngx_row_major(rendered.view_from_world),
                            ngx_d3d12::bevy_mat4_to_ngx_row_major(rendered.clip_from_view),
                            ngx_d3d12::bevy_mat4_to_ngx_row_major(target.view_from_world),
                            ngx_d3d12::bevy_mat4_to_ngx_row_major(target.clip_from_view),
                            !*USE_PTR_MATS,
                        ) {
                            // 4. D3D12 waits for `v + 1`, runs `nvngx_latewarp.dll`, signals `v + 2`.
                            warn!("frame_warp: D3D12 evaluate failed ({why})");
                            failed = true;
                        } else if let Err(why) =
                            bridge.submit_copy_out(wgpu_queue, src_color, v + 2)
                        {
                            // 5. Vulkan waits for `v + 2` and copies `color_out` back into `main_tex`.
                            warn!("frame_warp: Vulkan copy-out failed ({why})");
                            failed = true;
                        } else {
                            let (yaw_deg, pitch_deg, shift_px) =
                                camera_pose_delta(&rendered, &target, size.width, size.height);
                            let warp_us = t_warp.elapsed().as_micros().min(u32::MAX as u128) as u32;
                            telemetry.record_frame(
                                yaw_deg,
                                pitch_deg,
                                shift_px,
                                warp_us,
                                size.width,
                                size.height,
                            );
                            log_sample = Some((yaw_deg, pitch_deg, shift_px, warp_us));
                        }
                    }
                }
            }
        }
        if let Some((yaw_deg, pitch_deg, shift_px, warp_us)) = log_sample {
            let now = Instant::now();
            if state.last_log.is_none_or(|prev| now.duration_since(prev) >= Duration::from_secs(2)) {
                state.last_log = Some(now);
                let eval = telemetry.inner.evaluated_frames.load(Ordering::Relaxed);
                let warped = telemetry.inner.warped_frames.load(Ordering::Relaxed);
                info!(
                    "frame_warp: eval={eval} warped={warped} yaw={yaw_deg:+.3}deg pitch={pitch_deg:+.3}deg shift={shift_px:.1}px pass={:.2}ms mode={}",
                    warp_us as f32 / 1000.0,
                    debug_mode.label()
                );
            }
        }
        if failed {
            telemetry.inner.failed.store(true, Ordering::Relaxed);
            state.failed_once = true;
            return;
        }
    }

    // 6. Optional visual debug composite (Split screen / Diff heatmap / Split + heatmap).
    if use_debug_composite {
        if let Some(comp) = state.debug_composite.as_ref() {
            let mut encoder = wgpu_dev.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("frame_warp_debug_composite"),
            });
            encoder.copy_texture_to_texture(
                main_wgpu.as_image_copy(),
                comp.post_tex.as_image_copy(),
                size,
            );
            let dst_view = main_wgpu.create_view(&wgpu::TextureViewDescriptor::default());
            comp.encode(wgpu_dev, &mut encoder, &dst_view);
            encoder.transition_resources(
                std::iter::empty(),
                [wgpu::TextureTransition {
                    texture: main_wgpu,
                    selector: None,
                    state: wgpu::TextureUses::COPY_SRC,
                }]
                .into_iter(),
            );
            wgpu_queue.submit([encoder.finish()]);
        }
    }

    state.last_rendered = Some(rendered);
}

#[cfg(windows)]
fn handle_debug_keys(keys: Res<ButtonInput<KeyCode>>, ctrl: Res<FrameWarpDebugControl>) {
    if keys.just_pressed(KeyCode::F4) {
        if keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight) {
            let on = ctrl.toggle_stats();
            info!("frame_warp: stats HUD {}", if on { "on" } else { "off" });
        } else {
            let next = ctrl.cycle_mode();
            info!("frame_warp: debug view -> {}", next.label());
        }
    }
}

#[cfg(windows)]
struct HudEntities {
    root: Entity,
    line1: Entity,
    line2: Entity,
    line3: Entity,
    line4: Entity,
}

#[cfg(windows)]
#[derive(Default)]
struct HudFpsState {
    frames: u32,
    elapsed: f32,
    fps: f32,
    frame_ms: f32,
}

#[cfg(windows)]
fn update_debug_hud(
    mut commands: Commands,
    ctrl: Res<FrameWarpDebugControl>,
    telemetry: Res<FrameWarpTelemetry>,
    time: Res<Time<Real>>,
    mut hud: Local<Option<HudEntities>>,
    mut last_refresh: Local<Option<Instant>>,
    mut fps_state: Local<HudFpsState>,
    mut texts: Query<&mut Text>,
) {
    let dt = time.delta_secs();
    if dt > 0.0 && dt < 1.0 {
        fps_state.frames += 1;
        fps_state.elapsed += dt;
        if fps_state.elapsed >= 0.5 {
            fps_state.fps = fps_state.frames as f32 / fps_state.elapsed;
            fps_state.frame_ms = (fps_state.elapsed * 1000.0) / fps_state.frames as f32;
            fps_state.frames = 0;
            fps_state.elapsed = 0.0;
        } else if fps_state.fps <= 0.0 {
            fps_state.fps = 1.0 / dt;
            fps_state.frame_ms = dt * 1000.0;
        }
    }

    let mode = ctrl.mode();
    let visible = ctrl.show_stats();
    if !visible {
        if let Some(h) = hud.take() {
            commands.entity(h.root).despawn();
        }
        *last_refresh = None;
        return;
    }

    if hud.is_none() {
        let amber_hi = Color::srgba(1.0, 0.78, 0.30, 1.0);
        let amber_mid = Color::srgba(0.96, 0.72, 0.28, 0.92);
        let amber_dim = Color::srgba(0.85, 0.62, 0.22, 0.78);
        let font = TextFont { font_size: FontSize::Px(13.0), ..default() };
        let mut l1 = Entity::PLACEHOLDER;
        let mut l2 = Entity::PLACEHOLDER;
        let mut l3 = Entity::PLACEHOLDER;
        let mut l4 = Entity::PLACEHOLDER;
        let root = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(14.0),
                    top: Val::Px(12.0),
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(7.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(2.0),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.03, 0.03, 0.04, 0.80)),
                BorderColor::all(Color::srgba(1.0, 0.72, 0.25, 0.60)),
                GlobalZIndex(202),
                Pickable::IGNORE,
            ))
            .with_children(|col| {
                l1 = col.spawn((Text::new(""), font.clone(), TextColor(amber_hi), TextLayout::no_wrap())).id();
                l2 = col.spawn((Text::new(""), font.clone(), TextColor(amber_mid), TextLayout::no_wrap())).id();
                l3 = col.spawn((Text::new(""), font.clone(), TextColor(amber_mid), TextLayout::no_wrap())).id();
                l4 = col.spawn((Text::new(""), font, TextColor(amber_dim), TextLayout::no_wrap())).id();
            })
            .id();
        *hud = Some(HudEntities { root, line1: l1, line2: l2, line3: l3, line4: l4 });
        *last_refresh = None;
        return;
    }

    let now = Instant::now();
    if let Some(prev) = *last_refresh {
        if now.duration_since(prev) < Duration::from_millis(100) {
            return;
        }
    }
    *last_refresh = Some(now);

    let Some(h) = hud.as_ref() else { return };
    let enabled = ctrl.enabled();
    let active = telemetry.inner.active.load(Ordering::Relaxed);
    let ready = telemetry.inner.bridge_ready.load(Ordering::Relaxed);
    let failed = telemetry.inner.failed.load(Ordering::Relaxed);
    let eval = telemetry.inner.evaluated_frames.load(Ordering::Relaxed);
    let warped = telemetry.inner.warped_frames.load(Ordering::Relaxed);
    let yaw = telemetry.inner.yaw_delta_millideg.load(Ordering::Relaxed) as f32 / 1000.0;
    let pitch = telemetry.inner.pitch_delta_millideg.load(Ordering::Relaxed) as f32 / 1000.0;
    let shift_px = telemetry.inner.shift_px_x10.load(Ordering::Relaxed) as f32 / 10.0;
    let warp_ms = telemetry.inner.last_warp_us.load(Ordering::Relaxed) as f32 / 1000.0;
    let packed = telemetry.inner.size_packed.load(Ordering::Relaxed);
    let w = (packed >> 32) as u32;
    let height = (packed & 0xffff_ffff) as u32;

    let status = if failed {
        "FAILED"
    } else if !enabled {
        "OFF"
    } else if !ready || !active {
        "WAITING"
    } else if shift_px > 0.05 || yaw.abs() > 0.001 || pitch.abs() > 0.001 {
        "WARPING"
    } else {
        "ACTIVE (0 DELTA)"
    };
    let pct = if eval > 0 { (warped as f64 * 100.0 / eval as f64) as u32 } else { 0 };
    let fps = fps_state.fps;
    let fms = fps_state.frame_ms;

    if let Ok(mut t) = texts.get_mut(h.line1) {
        t.0 = format!("REFLEX 2 FRAME WARP  [{status}]   {fps:.1} fps ({fms:.2} ms)");
    }
    if let Ok(mut t) = texts.get_mut(h.line2) {
        t.0 = format!(
            "View: {}   Eval: {eval}   Warped: {warped} ({pct}%)   Res: {w}x{height}",
            mode.label()
        );
    }
    if let Ok(mut t) = texts.get_mut(h.line3) {
        t.0 = format!(
            "Delta yaw: {yaw:+.3} deg   pitch: {pitch:+.3} deg   shift: ~{shift_px:.1} px   Warp pass: {warp_ms:.2} ms"
        );
    }
    if let Ok(mut t) = texts.get_mut(h.line4) {
        t.0 = "[F4] Cycle View (Split / Heatmap / Both)   [Shift+F4] Stats   [Settings > Graphics / Debug]"
            .to_string();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_mode_round_trips() {
        for m in FrameWarpDebugMode::ALL {
            assert_eq!(FrameWarpDebugMode::parse(m.label()), Some(m));
            assert_eq!(FrameWarpDebugMode::parse(m.stored()), Some(m));
        }
    }

    #[test]
    #[allow(deprecated)]
    fn pose_delta_detects_yaw_turn() {
        let proj = Mat4::perspective_infinite_reverse_rh(60f32.to_radians(), 16.0 / 9.0, 0.1);
        let r = CameraSnapshot { view_from_world: Mat4::IDENTITY, clip_from_view: proj };
        let t = CameraSnapshot {
            view_from_world: Mat4::from_rotation_y((-1.0f32).to_radians()),
            clip_from_view: proj,
        };
        let (yaw, pitch, px) = camera_pose_delta(&r, &t, 1920, 1080);
        assert!(yaw.abs() > 0.9 && yaw.abs() < 1.1, "yaw={yaw}");
        assert!(pitch.abs() < 0.05, "pitch={pitch}");
        assert!(px > 10.0, "px={px}");
    }
}
