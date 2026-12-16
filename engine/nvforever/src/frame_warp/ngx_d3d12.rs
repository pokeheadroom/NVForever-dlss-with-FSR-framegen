//! Pure-Rust dynamic loader and thin wrapper for NVIDIA Reflex 2 Frame Warp
//! (`nvngx_latewarp.dll`, NGX Feature ID 15) on Direct3D 12.
//!
//! Designed for NVForever (GPL-3.0): zero static linking against NVIDIA's NGX SDK.
//! Loads the driver's `_nvngx.dll` at runtime via `LoadLibraryExW` and resolves the
//! `NVSDK_NGX_D3D12_*` entry points and `NVSDK_NGX_Parameter` MSVC vtable directly
//! (verified against `chasmlol/reflex2-warp-lab` `docs/FINDINGS.md` & `latewarp.cpp`).

#![cfg(windows)]

use std::ffi::{c_char, c_void, CStr, CString, OsStr};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use bevy::math::Mat4;
use windows::core::Interface;
use windows::Win32::Graphics::Direct3D12::{ID3D12Device, ID3D12GraphicsCommandList, ID3D12Resource};
use windows_sys::Win32::System::LibraryLoader::{
    GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32,
};

/// NVIDIA public sample application ID (accepted by NGX for local development).
const NGX_APP_ID: u64 = 231_313_132;
/// `NVSDK_NGX_Feature_Reserved15` (Reflex 2 Frame Warp / Latewarp).
const NGX_FEATURE_LATEWARP: u32 = 15;
/// `NVSDK_NGX_Version_API` (0x00000015).
const NGX_VERSION_API: u32 = 0x0000_0015;
const NGX_RESULT_SUCCESS: u32 = 0x0000_0001;

fn wide_null(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}

fn ngx_ok(res: u32) -> bool {
    (res & 0xFFF0_0000) != 0xBAD0_0000 && res == NGX_RESULT_SUCCESS
}

/// Opaque NGX feature handle.
#[repr(C)]
pub struct NgxHandle {
    _private: [u8; 0],
}

/// MSVC vtable layout for `NVSDK_NGX_Parameter` (overloaded `Set` virtuals are
/// emitted in reverse declaration order by MSVC; offsets verified in `FINDINGS.md` §A).
#[repr(C)]
struct NgxParameterVtbl {
    set_void_ptr: unsafe extern "system" fn(*mut NgxParameter, *const c_char, *mut c_void), // +0
    set_d3d12_res: unsafe extern "system" fn(*mut NgxParameter, *const c_char, *mut c_void), // +8
    set_d3d11_res: unsafe extern "system" fn(*mut NgxParameter, *const c_char, *mut c_void), // +16
    set_int: unsafe extern "system" fn(*mut NgxParameter, *const c_char, i32),               // +24
    set_uint: unsafe extern "system" fn(*mut NgxParameter, *const c_char, u32),              // +32
    set_double: unsafe extern "system" fn(*mut NgxParameter, *const c_char, f64),            // +40
    set_float: unsafe extern "system" fn(*mut NgxParameter, *const c_char, f32),             // +48
    set_ull: unsafe extern "system" fn(*mut NgxParameter, *const c_char, u64),               // +56
}

#[repr(C)]
pub struct NgxParameter {
    vtbl: *const NgxParameterVtbl,
}

impl NgxParameter {
    unsafe fn set_void(&mut self, name: &CStr, val: *mut c_void) {
        ((*self.vtbl).set_void_ptr)(self, name.as_ptr(), val);
    }

    unsafe fn set_d3d12_resource(&mut self, name: &CStr, res: Option<&ID3D12Resource>) {
        let ptr = res.map_or(std::ptr::null_mut(), |r| r.as_raw());
        ((*self.vtbl).set_d3d12_res)(self, name.as_ptr(), ptr);
    }

    unsafe fn set_uint(&mut self, name: &CStr, val: u32) {
        ((*self.vtbl).set_uint)(self, name.as_ptr(), val);
    }

    unsafe fn set_subrect(&mut self, prefix: &str, w: u32, h: u32) {
        let keys = [
            (format!("{prefix}.Subrect.Base.X"), 0u32),
            (format!("{prefix}.Subrect.Base.Y"), 0u32),
            (format!("{prefix}.Subrect.Width"), w),
            (format!("{prefix}.Subrect.Height"), h),
        ];
        for (k, v) in keys {
            if let Ok(c) = CString::new(k) {
                self.set_uint(&c, v);
            }
        }
    }
}

#[repr(C)]
struct NgxPathListInfo {
    path: *const *const u16,
    length: u32,
}

#[repr(C)]
struct NgxLoggingInfo {
    logging_callback: *const c_void,
    minimum_logging_level: u32,
    disable_other_logging_sinks: bool,
}

#[repr(C)]
struct NgxFeatureCommonInfo {
    path_list_info: NgxPathListInfo,
    internal_data: *mut c_void,
    logging_info: NgxLoggingInfo,
}

type FnNgxD3d12Init = unsafe extern "C" fn(
    app_id: u64,
    app_data_path: *const u16,
    device: *mut c_void,
    sdk_version: u32,
    feature_info: *const NgxFeatureCommonInfo,
) -> u32;

type FnNgxD3d12AllocateParameters = unsafe extern "C" fn(out: *mut *mut NgxParameter) -> u32;
type FnNgxD3d12DestroyParameters = unsafe extern "C" fn(params: *mut NgxParameter) -> u32;
type FnNgxD3d12CreateFeature = unsafe extern "C" fn(
    cmd_list: *mut c_void,
    feature_id: u32,
    params: *mut NgxParameter,
    out_handle: *mut *mut NgxHandle,
) -> u32;
type FnNgxD3d12EvaluateFeature = unsafe extern "C" fn(
    cmd_list: *mut c_void,
    handle: *const NgxHandle,
    params: *const NgxParameter,
    callback: *const c_void,
) -> u32;
type FnNgxD3d12ReleaseFeature = unsafe extern "C" fn(handle: *mut NgxHandle) -> u32;
type FnNgxD3d12Shutdown1 = unsafe extern "C" fn(device: *mut c_void, out_refs: *mut u32) -> u32;

/// Inputs for one Frame Warp evaluation on D3D12.
///
/// Resource states required by `nvngx_latewarp.dll`:
/// - `hudless_color`, `depth`, `ui_color_alpha`, `no_warp_mask`: `D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE`
/// - `output`: `D3D12_RESOURCE_STATE_UNORDERED_ACCESS` (created with `ALLOW_UNORDERED_ACCESS`)
pub struct WarpEvalInputs<'a> {
    pub hudless_color: &'a ID3D12Resource,
    pub depth: &'a ID3D12Resource,
    pub output: &'a ID3D12Resource,
    pub ui_color_alpha: Option<&'a ID3D12Resource>,
    pub no_warp_mask: Option<&'a ID3D12Resource>,
    /// Optional 128-byte GPU buffer (`[M, inverse(M)]`) written just before execution.
    pub matrix_buffer: Option<&'a ID3D12Resource>,
    pub width: u32,
    pub height: u32,
    pub depth_width: u32,
    pub depth_height: u32,
    /// NVForever uses reversed-Z depth (`fsr_depth.wgsl`), so default is `true`.
    pub depth_inverted: bool,
    /// Row-major matrices (`clip = world * WorldToView * ViewToClip`).
    pub rendered_world_to_view: [f32; 16],
    pub rendered_view_to_clip: [f32; 16],
    pub target_world_to_view: [f32; 16],
    pub target_view_to_clip: [f32; 16],
}

/// Converts a Bevy column-major `Mat4` (`clip = M * v`) into the row-major
/// row-vector layout (`clip = v * M^T`) expected by `nvngx_latewarp.dll`.
#[inline]
pub fn bevy_mat4_to_ngx_row_major(m: Mat4) -> [f32; 16] {
    // Bevy's `Mat4::to_cols_array()` stores columns contiguously:
    // column-major `M` read as row-major is already `M^T`, which satisfies
    // `row_vec * M^T == (M * col_vec)^T`.
    m.to_cols_array()
}

/// Builds the 128-byte (32-float) `Latewarp.MatrixBuffer`:
/// - `[0..16]`: `M` mapping target clip space -> rendered clip space
/// - `[16..32]`: `inverse(M)` mapping rendered clip space -> target clip space
pub fn build_matrix_buffer(
    target_view_from_world: Mat4,
    target_clip_from_view: Mat4,
    rendered_view_from_world: Mat4,
    rendered_clip_from_view: Mat4,
) -> [f32; 32] {
    // Column-vector math:
    //   world = inv(VP_target) * clip_target
    //   clip_rendered = VP_rendered * world = (VP_rendered * inv(VP_target)) * clip_target
    let vp_target = target_clip_from_view.as_dmat4() * target_view_from_world.as_dmat4();
    let vp_rendered = rendered_clip_from_view.as_dmat4() * rendered_view_from_world.as_dmat4();
    let m = (vp_rendered * vp_target.inverse()).as_mat4();
    let inv_m = m.inverse();

    let mut out = [0.0f32; 32];
    out[0..16].copy_from_slice(&bevy_mat4_to_ngx_row_major(m));
    out[16..32].copy_from_slice(&bevy_mat4_to_ngx_row_major(inv_m));
    out
}

pub struct NgxLatewarp {
    _nvngx_module: *mut c_void,
    device: ID3D12Device,
    params: *mut NgxParameter,
    feature: *mut NgxHandle,
    width: u32,
    height: u32,
    frame_id: u32,
    fn_create: FnNgxD3d12CreateFeature,
    fn_evaluate: FnNgxD3d12EvaluateFeature,
    fn_release: FnNgxD3d12ReleaseFeature,
    fn_destroy_params: FnNgxD3d12DestroyParameters,
    fn_shutdown: FnNgxD3d12Shutdown1,
}

// SAFETY: Accessed exclusively from the Bevy render thread behind a Mutex / render resource.
unsafe impl Send for NgxLatewarp {}

impl NgxLatewarp {
    /// Initializes NGX on the auxiliary D3D12 device and verifies `nvngx_latewarp.dll`
    /// is present in `feature_dir` (e.g. `<exe_dir>/dlss/`).
    pub fn init(device: ID3D12Device, feature_dir: &Path, log_dir: &Path) -> Result<Self, String> {
        let dll_path = feature_dir.join("nvngx_latewarp.dll");
        if !dll_path.is_file() {
            return Err(format!("missing {}", dll_path.display()));
        }
        let _ = std::fs::create_dir_all(log_dir);

        // Load NVIDIA's driver-installed `_nvngx.dll` from System32.
        let nvngx_name = wide_null(OsStr::new("_nvngx.dll"));
        let module = unsafe { LoadLibraryExW(nvngx_name.as_ptr(), std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32) };
        if module.is_null() {
            return Err("failed to load _nvngx.dll from System32 (is an NVIDIA RTX driver installed?)".into());
        }

        unsafe fn load_sym<T>(module: *mut c_void, name: &CStr) -> Result<T, String> {
            let p = GetProcAddress(module, name.as_ptr().cast());
            if p.is_none() {
                return Err(format!("_nvngx.dll missing export {:?}", name));
            }
            Ok(std::mem::transmute_copy(&p))
        }

        let (fn_init, fn_alloc, fn_destroy, fn_create, fn_eval, fn_release, fn_shutdown) = unsafe {
            (
                load_sym::<FnNgxD3d12Init>(module, c"NVSDK_NGX_D3D12_Init_Ext")?,
                load_sym::<FnNgxD3d12AllocateParameters>(module, c"NVSDK_NGX_D3D12_AllocateParameters")?,
                load_sym::<FnNgxD3d12DestroyParameters>(module, c"NVSDK_NGX_D3D12_DestroyParameters")?,
                load_sym::<FnNgxD3d12CreateFeature>(module, c"NVSDK_NGX_D3D12_CreateFeature")?,
                load_sym::<FnNgxD3d12EvaluateFeature>(module, c"NVSDK_NGX_D3D12_EvaluateFeature")?,
                load_sym::<FnNgxD3d12ReleaseFeature>(module, c"NVSDK_NGX_D3D12_ReleaseFeature")?,
                load_sym::<FnNgxD3d12Shutdown1>(module, c"NVSDK_NGX_D3D12_Shutdown1")?,
            )
        };

        let feature_dir_w = wide_null(feature_dir.as_os_str());
        let log_dir_w = wide_null(log_dir.as_os_str());
        let paths = [feature_dir_w.as_ptr()];
        let common = NgxFeatureCommonInfo {
            path_list_info: NgxPathListInfo { path: paths.as_ptr(), length: 1 },
            internal_data: std::ptr::null_mut(),
            logging_info: NgxLoggingInfo {
                logging_callback: std::ptr::null(),
                minimum_logging_level: 1, // NVSDK_NGX_LOGGING_LEVEL_ON
                disable_other_logging_sinks: false,
            },
        };

        let init_res = unsafe { fn_init(NGX_APP_ID, log_dir_w.as_ptr(), device.as_raw(), NGX_VERSION_API, &common) };
        if !ngx_ok(init_res) {
            return Err(format!("NVSDK_NGX_D3D12_Init_Ext failed: 0x{init_res:08X}"));
        }

        let mut params = std::ptr::null_mut();
        let alloc_res = unsafe { fn_alloc(&mut params) };
        if !ngx_ok(alloc_res) || params.is_null() {
            return Err(format!("NVSDK_NGX_D3D12_AllocateParameters failed: 0x{alloc_res:08X}"));
        }

        Ok(Self {
            _nvngx_module: module,
            device,
            params,
            feature: std::ptr::null_mut(),
            width: 0,
            height: 0,
            frame_id: 0,
            fn_create,
            fn_evaluate: fn_eval,
            fn_release,
            fn_destroy_params: fn_destroy,
            fn_shutdown,
        })
    }

    /// Records one Frame Warp evaluation into `cmd_list`.
    /// Caller must re-bind descriptor heaps / PSOs if recording more D3D12 work after this.
    pub fn evaluate(&mut self, cmd_list: &ID3D12GraphicsCommandList, input: &WarpEvalInputs<'_>) -> Result<(), String> {
        let p = unsafe { &mut *self.params };

        if self.feature.is_null() || self.width != input.width || self.height != input.height {
            self.release_feature();
            unsafe {
                p.set_uint(c"Latewarp.Output.Width", input.width);
                p.set_uint(c"Latewarp.Output.Height", input.height);
            }
            let res = unsafe { (self.fn_create)(cmd_list.as_raw(), NGX_FEATURE_LATEWARP, self.params, &mut self.feature) };
            if !ngx_ok(res) || self.feature.is_null() {
                self.feature = std::ptr::null_mut();
                return Err(format!("NVSDK_NGX_D3D12_CreateFeature(15) failed: 0x{res:08X}"));
            }
            self.width = input.width;
            self.height = input.height;
        }

        self.frame_id = self.frame_id.wrapping_add(1);
        let mut t_w2v = input.target_world_to_view;
        let mut t_v2c = input.target_view_to_clip;
        let mut r_w2v = input.rendered_world_to_view;
        let mut r_v2c = input.rendered_view_to_clip;

        unsafe {
            p.set_d3d12_resource(c"Latewarp.HudlessColor", Some(input.hudless_color));
            p.set_d3d12_resource(c"Depth", Some(input.depth));
            p.set_d3d12_resource(c"Output", Some(input.output));
            p.set_d3d12_resource(c"Latewarp.Backbuffer", None);
            p.set_d3d12_resource(c"Latewarp.UIColorAlpha", input.ui_color_alpha);
            p.set_d3d12_resource(c"MotionVectors", None);
            p.set_d3d12_resource(c"Latewarp.NoWarpMask", input.no_warp_mask);

            p.set_subrect("Latewarp.HudlessColor", input.width, input.height);
            p.set_subrect("Latewarp.Depth", input.depth_width, input.depth_height);
            p.set_subrect("Latewarp.Output", input.width, input.height);

            if let Some(mb) = input.matrix_buffer {
                p.set_void(c"Latewarp.MatrixBuffer", mb.as_raw());
            } else {
                p.set_void(c"Latewarp.MatrixBuffer", std::ptr::null_mut());
                p.set_void(c"Latewarp.WorldToViewMatrix", t_w2v.as_mut_ptr().cast());
                p.set_void(c"Latewarp.ViewToClipMatrix", t_v2c.as_mut_ptr().cast());
                p.set_void(c"Latewarp.PrevRenderedWorldToViewMatrix", r_w2v.as_mut_ptr().cast());
                p.set_void(c"Latewarp.PrevRenderedViewToClipMatrix", r_v2c.as_mut_ptr().cast());
            }

            p.set_uint(c"Latewarp.DepthInverted", u32::from(input.depth_inverted));
            p.set_uint(c"Latewarp.EvalFlags", 0);
            p.set_uint(c"Latewarp.UsePremultiplyUIAlpha", 1);
            p.set_uint(c"Latewarp.IsRenderedFrame", 0);
            p.set_uint(c"Latewarp.FrameID", self.frame_id);

            let res = (self.fn_evaluate)(cmd_list.as_raw(), self.feature, self.params, std::ptr::null());
            if !ngx_ok(res) {
                return Err(format!("NVSDK_NGX_D3D12_EvaluateFeature(15) failed: 0x{res:08X}"));
            }
        }
        Ok(())
    }

    pub fn release_feature(&mut self) {
        if !self.feature.is_null() {
            unsafe { (self.fn_release)(self.feature) };
            self.feature = std::ptr::null_mut();
        }
        self.width = 0;
        self.height = 0;
    }
}

impl Drop for NgxLatewarp {
    fn drop(&mut self) {
        self.release_feature();
        if !self.params.is_null() {
            unsafe { (self.fn_destroy_params)(self.params) };
            self.params = std::ptr::null_mut();
        }
        let mut refs = 0u32;
        unsafe { (self.fn_shutdown)(self.device.as_raw(), &mut refs) };
    }
}

#[cfg(test)]
#[allow(deprecated)]
mod tests {
    use super::*;
    use bevy::math::Vec3;

    #[test]
    fn identity_warp_when_matrices_match() {
        let view = Mat4::look_at_rh(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y);
        let proj = Mat4::perspective_infinite_reverse_rh(1.0, 16.0 / 9.0, 0.1);
        let buf = build_matrix_buffer(view, proj, view, proj);
        let m = Mat4::from_cols_array(&buf[0..16].try_into().unwrap());
        let inv_m = Mat4::from_cols_array(&buf[16..32].try_into().unwrap());
        assert!(m.abs_diff_eq(Mat4::IDENTITY, 1e-4));
        assert!(inv_m.abs_diff_eq(Mat4::IDENTITY, 1e-4));
    }

    #[test]
    fn matrix_buffer_inverts_cleanly_under_yaw_delta() {
        let proj = Mat4::perspective_infinite_reverse_rh(1.0, 16.0 / 9.0, 0.1);
        let rendered = Mat4::look_at_rh(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y);
        let target = Mat4::from_rotation_y(0.1) * rendered;
        let buf = build_matrix_buffer(target, proj, rendered, proj);
        let m = Mat4::from_cols_array(&buf[0..16].try_into().unwrap());
        let inv_m = Mat4::from_cols_array(&buf[16..32].try_into().unwrap());
        assert!((m * inv_m).abs_diff_eq(Mat4::IDENTITY, 1e-4));
    }
}
