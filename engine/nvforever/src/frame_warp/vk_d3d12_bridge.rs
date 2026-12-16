//! Vulkan <-> D3D12 shared-memory interop bridge for NVForever Frame Warp.
//!
//! Keeps NVForever's entire Vulkan / Streamline / DLSS / FSR 3.1 pipeline intact
//! while running `nvngx_latewarp.dll` on an auxiliary `ID3D12Device` bound to the
//! exact same physical GPU (matched by Windows adapter LUID).
//!
//! Data flow per frame (executed after `Core3dSystems::PostProcess`, before `ui_pass`):
//! 1. Vulkan copies `main_texture` (HUD-less color) and `depth_r32f` into D3D12-exported
//!    shared `VkImage`s, transitions them to `GENERAL`, and signals a shared timeline
//!    `VkSemaphore` (`fence_value = v + 1`).
//! 2. The auxiliary D3D12 queue executes `Wait(shared_fence, v + 1)`, transitions
//!    resources (`COMMON` -> `NON_PIXEL_SHADER_RESOURCE` / `UNORDERED_ACCESS`), runs
//!    `nvngx_latewarp.dll` into the shared `output` texture (UAV), restores `COMMON`,
//!    and executes `Signal(shared_fence, v + 2)`.
//! 3. Vulkan waits on `shared_semaphore` (`v + 2`), transitions `output` to
//!    `TRANSFER_SRC_OPTIMAL` and `main_texture` to `TRANSFER_DST_OPTIMAL`, copies
//!    `output` back into `main_texture`, and restores `main_texture` to
//!    `TRANSFER_SRC_OPTIMAL` (matching wgpu's tracked state) right before Bevy's
//!    `ui_pass` draws the un-warped HUD on top.

#![cfg(windows)]

use std::mem::ManuallyDrop;
use std::path::Path;

use ash::vk;
use windows::Win32::Foundation::{CloseHandle, GENERIC_ALL, HANDLE, LUID};
use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
use windows::Win32::Graphics::Direct3D12::{
    D3D12CreateDevice, ID3D12CommandAllocator, ID3D12CommandQueue, ID3D12Device,
    ID3D12Fence, ID3D12GraphicsCommandList, ID3D12Resource,
    D3D12_COMMAND_LIST_TYPE_DIRECT, D3D12_COMMAND_QUEUE_DESC, D3D12_FENCE_FLAG_SHARED,
    D3D12_HEAP_FLAG_NONE, D3D12_HEAP_FLAG_SHARED, D3D12_HEAP_PROPERTIES,
    D3D12_HEAP_TYPE_DEFAULT, D3D12_HEAP_TYPE_UPLOAD, D3D12_RESOURCE_BARRIER,
    D3D12_RESOURCE_BARRIER_0, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
    D3D12_RESOURCE_BARRIER_FLAG_NONE, D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
    D3D12_RESOURCE_DESC, D3D12_RESOURCE_DIMENSION_BUFFER,
    D3D12_RESOURCE_DIMENSION_TEXTURE2D, D3D12_RESOURCE_FLAGS,
    D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS, D3D12_RESOURCE_FLAG_NONE,
    D3D12_RESOURCE_STATES, D3D12_RESOURCE_STATE_COMMON,
    D3D12_RESOURCE_STATE_GENERIC_READ, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
    D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_TRANSITION_BARRIER,
    D3D12_TEXTURE_LAYOUT_ROW_MAJOR, D3D12_TEXTURE_LAYOUT_UNKNOWN,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT, DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_FORMAT_R32_FLOAT,
    DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_UNKNOWN, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIAdapter1, IDXGIFactory4};
use windows_sys::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

use super::ngx_d3d12::{NgxLatewarp, WarpEvalInputs};

const FRAMES_IN_FLIGHT: usize = 3;

/// One shared texture allocated in D3D12 (`D3D12_HEAP_FLAG_SHARED`) and imported
/// into Vulkan via `VK_KHR_external_memory_win32`.
pub struct SharedTexture {
    pub d3d12: ID3D12Resource,
    pub nt_handle: HANDLE,
    pub vk_image: vk::Image,
    pub vk_memory: vk::DeviceMemory,
}

/// Shared synchronization primitive (`ID3D12Fence` <-> Vulkan timeline `VkSemaphore`).
pub struct SharedFence {
    pub d3d12_fence: ID3D12Fence,
    pub nt_handle: HANDLE,
    pub vk_semaphore: vk::Semaphore,
    pub value: u64,
}

/// Persistently mapped 128-byte D3D12 upload buffer for `Latewarp.MatrixBuffer`
/// (`[M, inverse(M)]`) so camera matrices can be updated right before GPU execution.
pub struct MatrixUploadBuffer {
    pub d3d12: ID3D12Resource,
    pub mapped_ptr: *mut f32,
}

unsafe impl Send for MatrixUploadBuffer {}

struct VkFrameSync {
    cmd_copy_in: vk::CommandBuffer,
    cmd_copy_out: vk::CommandBuffer,
    fence_out: vk::Fence,
    fence_pending: bool,
    d3d12_alloc: ID3D12CommandAllocator,
    d3d12_list: ID3D12GraphicsCommandList,
}

pub struct VkD3d12Bridge {
    vk_device: ash::Device,
    vk_cmd_pool: vk::CommandPool,
    frames: Vec<VkFrameSync>,
    frame_cursor: usize,
    color_out_initialized: bool,
    pub d3d12_device: ID3D12Device,
    pub d3d12_queue: ID3D12CommandQueue,
    cpu_event: HANDLE,
    last_d3d12_signal: u64,
    pub ngx: NgxLatewarp,
    pub sync: SharedFence,
    pub matrix_buf: MatrixUploadBuffer,
    pub color_in: Option<SharedTexture>,
    pub depth_in: Option<SharedTexture>,
    pub color_out: Option<SharedTexture>,
    pub extent: (u32, u32),
    pub hdr_rgba16f: bool,
}

unsafe impl Send for VkD3d12Bridge {}

impl VkD3d12Bridge {
    /// Creates an auxiliary D3D12 device on the same GPU as Vulkan (matching `vk_luid`),
    /// initializes `nvngx_latewarp.dll`, and creates the shared timeline fence and
    /// Vulkan copy command pool.
    pub fn new(
        vk_instance: &ash::Instance,
        vk_device: &ash::Device,
        vk_queue_family: u32,
        vk_luid: [u8; 8],
        feature_dir: &Path,
        log_dir: &Path,
    ) -> Result<Self, String> {
        let luid = LUID {
            LowPart: u32::from_le_bytes(vk_luid[0..4].try_into().unwrap()),
            HighPart: i32::from_le_bytes(vk_luid[4..8].try_into().unwrap()),
        };

        let factory: IDXGIFactory4 = unsafe { CreateDXGIFactory1() }
            .map_err(|e| format!("CreateDXGIFactory1 failed: {e}"))?;
        let adapter: IDXGIAdapter1 = unsafe { factory.EnumAdapterByLuid(luid) }
            .map_err(|e| format!("EnumAdapterByLuid failed (GPU LUID mismatch): {e}"))?;

        let mut d3d12_device: Option<ID3D12Device> = None;
        unsafe { D3D12CreateDevice(&adapter, D3D_FEATURE_LEVEL_12_0, &mut d3d12_device) }
            .map_err(|e| format!("D3D12CreateDevice failed: {e}"))?;
        let d3d12_device = d3d12_device.ok_or("D3D12CreateDevice returned null")?;

        let d3d12_queue: ID3D12CommandQueue = unsafe {
            d3d12_device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
                Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
                ..Default::default()
            })
        }
        .map_err(|e| format!("CreateCommandQueue failed: {e}"))?;

        let raw_event = unsafe { CreateEventW(std::ptr::null(), 0, 0, std::ptr::null()) };
        if raw_event.is_null() {
            return Err("CreateEventW failed".to_string());
        }
        let cpu_event = HANDLE(raw_event as _);

        let ngx = NgxLatewarp::init(d3d12_device.clone(), feature_dir, log_dir)?;
        let sync = create_shared_fence(&d3d12_device, vk_instance, vk_device)?;
        let matrix_buf = create_matrix_upload_buffer(&d3d12_device)?;

        let pool_info = vk::CommandPoolCreateInfo::default()
            .queue_family_index(vk_queue_family)
            .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER);
        let vk_cmd_pool = unsafe { vk_device.create_command_pool(&pool_info, None) }
            .map_err(|e| format!("vkCreateCommandPool failed: {e:?}"))?;

        let alloc_info = vk::CommandBufferAllocateInfo::default()
            .command_pool(vk_cmd_pool)
            .level(vk::CommandBufferLevel::PRIMARY)
            .command_buffer_count((FRAMES_IN_FLIGHT * 2) as u32);
        let cmd_bufs = unsafe { vk_device.allocate_command_buffers(&alloc_info) }
            .map_err(|e| format!("vkAllocateCommandBuffers failed: {e:?}"))?;

        let mut frames = Vec::with_capacity(FRAMES_IN_FLIGHT);
        for i in 0..FRAMES_IN_FLIGHT {
            let fence_info = vk::FenceCreateInfo::default();
            let fence_out = unsafe { vk_device.create_fence(&fence_info, None) }
                .map_err(|e| format!("vkCreateFence failed: {e:?}"))?;
            let d3d12_alloc: ID3D12CommandAllocator =
                unsafe { d3d12_device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT) }
                    .map_err(|e| format!("CreateCommandAllocator[{i}] failed: {e}"))?;
            let d3d12_list: ID3D12GraphicsCommandList = unsafe {
                d3d12_device.CreateCommandList(
                    0,
                    D3D12_COMMAND_LIST_TYPE_DIRECT,
                    &d3d12_alloc,
                    None,
                )
            }
            .map_err(|e| format!("CreateCommandList[{i}] failed: {e}"))?;
            unsafe { d3d12_list.Close() }
                .map_err(|e| format!("CommandList::Close[{i}] failed: {e}"))?;

            frames.push(VkFrameSync {
                cmd_copy_in: cmd_bufs[i * 2],
                cmd_copy_out: cmd_bufs[i * 2 + 1],
                fence_out,
                fence_pending: false,
                d3d12_alloc,
                d3d12_list,
            });
        }

        Ok(Self {
            vk_device: vk_device.clone(),
            vk_cmd_pool,
            frames,
            frame_cursor: 0,
            color_out_initialized: false,
            d3d12_device,
            d3d12_queue,
            cpu_event,
            last_d3d12_signal: 0,
            ngx,
            sync,
            matrix_buf,
            color_in: None,
            depth_in: None,
            color_out: None,
            extent: (0, 0),
            hdr_rgba16f: true,
        })
    }

    /// (Re)allocates the three shared textures (`HudlessColor`, `Depth`, `Output`)
    /// whenever the viewport resolution or HDR format changes.
    pub fn ensure_textures(
        &mut self,
        vk_instance: &ash::Instance,
        vk_phys: vk::PhysicalDevice,
        vk_device: &ash::Device,
        width: u32,
        height: u32,
        hdr_rgba16f: bool,
    ) -> Result<(), String> {
        if self.extent == (width, height)
            && self.hdr_rgba16f == hdr_rgba16f
            && self.color_in.is_some()
        {
            return Ok(());
        }
        // Ensure prior GPU work referencing old shared textures has completed before destroying them.
        let _ = self.wait_d3d12_idle();
        self.wait_all_fences();
        self.destroy_textures(vk_device);

        let (dxgi_color, vk_color) = if hdr_rgba16f {
            (DXGI_FORMAT_R16G16B16A16_FLOAT, vk::Format::R16G16B16A16_SFLOAT)
        } else {
            (DXGI_FORMAT_R8G8B8A8_UNORM, vk::Format::R8G8B8A8_UNORM)
        };

        self.color_in = Some(create_shared_texture(
            &self.d3d12_device,
            vk_instance,
            vk_phys,
            vk_device,
            width,
            height,
            dxgi_color,
            vk_color,
            D3D12_RESOURCE_FLAG_NONE,
            vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::SAMPLED,
        )?);

        // Depth is copied from NVForever's reverse-Z depth pass as R32_FLOAT so both
        // Vulkan TRANSFER_DST and D3D12 SRV (red channel) read it identically.
        self.depth_in = Some(create_shared_texture(
            &self.d3d12_device,
            vk_instance,
            vk_phys,
            vk_device,
            width,
            height,
            DXGI_FORMAT_R32_FLOAT,
            vk::Format::R32_SFLOAT,
            D3D12_RESOURCE_FLAG_NONE,
            vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::SAMPLED,
        )?);

        self.color_out = Some(create_shared_texture(
            &self.d3d12_device,
            vk_instance,
            vk_phys,
            vk_device,
            width,
            height,
            dxgi_color,
            vk_color,
            D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
            vk::ImageUsageFlags::TRANSFER_SRC | vk::ImageUsageFlags::STORAGE,
        )?);

        self.extent = (width, height);
        self.hdr_rgba16f = hdr_rgba16f;
        self.color_out_initialized = false;
        Ok(())
    }

    /// Waits on `cpu_event` until the auxiliary D3D12 queue has completed up to
    /// `last_d3d12_signal`. Prevents resetting `d3d12_alloc` or overwriting `matrix_buf`
    /// while the previous frame's Latewarp command list is still in flight on the GPU.
    pub fn wait_d3d12_idle(&self) -> Result<(), String> {
        let target = self.last_d3d12_signal;
        if target == 0 {
            return Ok(());
        }
        unsafe {
            if self.sync.d3d12_fence.GetCompletedValue() >= target {
                return Ok(());
            }
            self.sync
                .d3d12_fence
                .SetEventOnCompletion(target, self.cpu_event)
                .map_err(|e| format!("D3D12 SetEventOnCompletion({target}) failed: {e}"))?;
            let wait_res = WaitForSingleObject(self.cpu_event.0 as _, 2000);
            if wait_res != 0 {
                let reason = self.d3d12_device.GetDeviceRemovedReason();
                return Err(format!(
                    "D3D12 WaitForSingleObject({target}) returned {wait_res:#x}, DeviceRemovedReason={reason:?}"
                ));
            }
        }
        Ok(())
    }

    /// Writes the 32-float `[M, inverse(M)]` warp matrix into the persistently mapped
    /// upload buffer right before D3D12 executes the warp.
    pub fn write_matrix_buffer(&self, mats: &[f32; 32]) {
        unsafe {
            std::ptr::copy_nonoverlapping(mats.as_ptr(), self.matrix_buf.mapped_ptr, 32);
        }
    }

    /// Copies `src_color` and `src_depth` (both expected in `TRANSFER_SRC_OPTIMAL` from wgpu)
    /// into the D3D12-shared Vulkan images, transitions them to `GENERAL`, and signals
    /// `self.sync.vk_semaphore` with `signal_value`.
    pub fn submit_copy_in(
        &mut self,
        wgpu_queue: &wgpu::Queue,
        src_color: vk::Image,
        src_depth: vk::Image,
        signal_value: u64,
    ) -> Result<(), String> {
        let color_in = self.color_in.as_ref().ok_or("color_in not allocated")?.vk_image;
        let depth_in = self.depth_in.as_ref().ok_or("depth_in not allocated")?.vk_image;
        let color_out = self.color_out.as_ref().ok_or("color_out not allocated")?.vk_image;
        let (width, height) = self.extent;

        let idx = self.frame_cursor;
        let cmd = self.frames[idx].cmd_copy_in;
        let fence = self.frames[idx].fence_out;
        let fence_pending = self.frames[idx].fence_pending;

        unsafe {
            if fence_pending {
                self.vk_device
                    .wait_for_fences(&[fence], true, u64::MAX)
                    .map_err(|e| format!("vkWaitForFences failed: {e:?}"))?;
                self.vk_device
                    .reset_fences(&[fence])
                    .map_err(|e| format!("vkResetFences failed: {e:?}"))?;
                self.frames[idx].fence_pending = false;
            }
            self.vk_device
                .reset_command_buffer(cmd, vk::CommandBufferResetFlags::empty())
                .map_err(|e| format!("vkResetCommandBuffer(in) failed: {e:?}"))?;

            let begin_info = vk::CommandBufferBeginInfo::default()
                .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
            self.vk_device
                .begin_command_buffer(cmd, &begin_info)
                .map_err(|e| format!("vkBeginCommandBuffer(in) failed: {e:?}"))?;

            let mut pre_barriers = vec![
                image_barrier(
                    src_color,
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    vk::AccessFlags::MEMORY_WRITE,
                    vk::AccessFlags::TRANSFER_READ,
                ),
                image_barrier(
                    src_depth,
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    vk::AccessFlags::MEMORY_WRITE,
                    vk::AccessFlags::TRANSFER_READ,
                ),
                image_barrier(
                    color_in,
                    vk::ImageLayout::UNDEFINED,
                    vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                    vk::AccessFlags::empty(),
                    vk::AccessFlags::TRANSFER_WRITE,
                ),
                image_barrier(
                    depth_in,
                    vk::ImageLayout::UNDEFINED,
                    vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                    vk::AccessFlags::empty(),
                    vk::AccessFlags::TRANSFER_WRITE,
                ),
            ];
            if !self.color_out_initialized {
                pre_barriers.push(image_barrier(
                    color_out,
                    vk::ImageLayout::UNDEFINED,
                    vk::ImageLayout::GENERAL,
                    vk::AccessFlags::empty(),
                    vk::AccessFlags::MEMORY_READ | vk::AccessFlags::MEMORY_WRITE,
                ));
                self.color_out_initialized = true;
            }
            self.vk_device.cmd_pipeline_barrier(
                cmd,
                vk::PipelineStageFlags::ALL_COMMANDS,
                vk::PipelineStageFlags::TRANSFER | vk::PipelineStageFlags::ALL_COMMANDS,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &pre_barriers,
            );

            let region = [copy_region(width, height)];
            self.vk_device.cmd_copy_image(
                cmd,
                src_color,
                vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                color_in,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &region,
            );
            self.vk_device.cmd_copy_image(
                cmd,
                src_depth,
                vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                depth_in,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &region,
            );

            let post_barriers = [
                image_barrier(
                    color_in,
                    vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                    vk::ImageLayout::GENERAL,
                    vk::AccessFlags::TRANSFER_WRITE,
                    vk::AccessFlags::MEMORY_READ | vk::AccessFlags::MEMORY_WRITE,
                ),
                image_barrier(
                    depth_in,
                    vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                    vk::ImageLayout::GENERAL,
                    vk::AccessFlags::TRANSFER_WRITE,
                    vk::AccessFlags::MEMORY_READ | vk::AccessFlags::MEMORY_WRITE,
                ),
            ];
            self.vk_device.cmd_pipeline_barrier(
                cmd,
                vk::PipelineStageFlags::TRANSFER,
                vk::PipelineStageFlags::BOTTOM_OF_PIPE,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &post_barriers,
            );

            self.vk_device
                .end_command_buffer(cmd)
                .map_err(|e| format!("vkEndCommandBuffer(in) failed: {e:?}"))?;

            let signal_values = [signal_value];
            let mut timeline = vk::TimelineSemaphoreSubmitInfo::default()
                .signal_semaphore_values(&signal_values);
            let cmds = [cmd];
            let sig_sems = [self.sync.vk_semaphore];
            let submit = vk::SubmitInfo::default()
                .command_buffers(&cmds)
                .signal_semaphores(&sig_sems)
                .push_next(&mut timeline);

            let hal_queue = wgpu_queue
                .as_hal::<wgpu::hal::api::Vulkan>()
                .ok_or("wgpu queue is not Vulkan")?;
            hal_queue
                .with_locked_raw_queue(|vk_queue| {
                    self.vk_device.queue_submit(vk_queue, &[submit], vk::Fence::null())
                })
                .map_err(|e| format!("vkQueueSubmit(copy_in) failed: {e:?}"))?;
        }

        Ok(())
    }

    /// Waits on `wait_value` from Vulkan, transitions shared resources on D3D12,
    /// runs `nvngx_latewarp.dll` on the D3D12 queue, restores `COMMON`, and signals
    /// `signal_value` back to Vulkan.
    #[allow(clippy::too_many_arguments)]
    pub fn execute_d3d12_warp(
        &mut self,
        wait_value: u64,
        signal_value: u64,
        rendered_w2v: [f32; 16],
        rendered_v2c: [f32; 16],
        target_w2v: [f32; 16],
        target_v2c: [f32; 16],
        use_matrix_buffer: bool,
    ) -> Result<(), String> {
        self.wait_d3d12_idle()?;

        let color_in = self.color_in.as_ref().ok_or("color_in not allocated")?;
        let depth_in = self.depth_in.as_ref().ok_or("depth_in not allocated")?;
        let color_out = self.color_out.as_ref().ok_or("color_out not allocated")?;
        let slot = &self.frames[self.frame_cursor];

        unsafe {
            self.d3d12_queue
                .Wait(&self.sync.d3d12_fence, wait_value)
                .map_err(|e| format!("D3D12 Queue::Wait failed: {e}"))?;

            slot.d3d12_alloc
                .Reset()
                .map_err(|e| format!("Allocator::Reset failed: {e}"))?;
            slot.d3d12_list
                .Reset(&slot.d3d12_alloc, None)
                .map_err(|e| format!("CommandList::Reset failed: {e}"))?;
        }

        record_d3d12_barriers(
            &slot.d3d12_list,
            &mut [
                transition_barrier(
                    &color_in.d3d12,
                    D3D12_RESOURCE_STATE_COMMON,
                    D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                ),
                transition_barrier(
                    &depth_in.d3d12,
                    D3D12_RESOURCE_STATE_COMMON,
                    D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                ),
                transition_barrier(
                    &color_out.d3d12,
                    D3D12_RESOURCE_STATE_COMMON,
                    D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                ),
            ],
        );

        let inputs = WarpEvalInputs {
            hudless_color: &color_in.d3d12,
            depth: &depth_in.d3d12,
            output: &color_out.d3d12,
            ui_color_alpha: None,
            no_warp_mask: None,
            matrix_buffer: use_matrix_buffer.then_some(&self.matrix_buf.d3d12),
            width: self.extent.0,
            height: self.extent.1,
            depth_width: self.extent.0,
            depth_height: self.extent.1,
            depth_inverted: true,
            rendered_world_to_view: rendered_w2v,
            rendered_view_to_clip: rendered_v2c,
            target_world_to_view: target_w2v,
            target_view_to_clip: target_v2c,
        };

        let eval_res = self.ngx.evaluate(&slot.d3d12_list, &inputs);

        record_d3d12_barriers(
            &slot.d3d12_list,
            &mut [
                transition_barrier(
                    &color_in.d3d12,
                    D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                    D3D12_RESOURCE_STATE_COMMON,
                ),
                transition_barrier(
                    &depth_in.d3d12,
                    D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                    D3D12_RESOURCE_STATE_COMMON,
                ),
                transition_barrier(
                    &color_out.d3d12,
                    D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                    D3D12_RESOURCE_STATE_COMMON,
                ),
            ],
        );

        unsafe {
            slot.d3d12_list
                .Close()
                .map_err(|e| format!("CommandList::Close failed: {e}"))?;
        }

        eval_res?;

        unsafe {
            self.d3d12_queue
                .ExecuteCommandLists(&[Some(slot.d3d12_list.clone().into())]);
            self.d3d12_queue
                .Signal(&self.sync.d3d12_fence, signal_value)
                .map_err(|e| format!("D3D12 Queue::Signal failed: {e}"))?;
        }
        self.last_d3d12_signal = signal_value;

        Ok(())
    }

    /// Waits on `wait_value` from D3D12, copies `color_out` back into `dst_color`
    /// (`main_texture`, which starts and ends in `TRANSFER_SRC_OPTIMAL`), and restores
    /// `color_out` to `GENERAL`.
    pub fn submit_copy_out(
        &mut self,
        wgpu_queue: &wgpu::Queue,
        dst_color: vk::Image,
        wait_value: u64,
    ) -> Result<(), String> {
        let color_out = self.color_out.as_ref().ok_or("color_out not allocated")?.vk_image;
        let (width, height) = self.extent;

        let idx = self.frame_cursor;
        let cmd = self.frames[idx].cmd_copy_out;
        let fence = self.frames[idx].fence_out;

        unsafe {
            self.vk_device
                .reset_command_buffer(cmd, vk::CommandBufferResetFlags::empty())
                .map_err(|e| format!("vkResetCommandBuffer(out) failed: {e:?}"))?;

            let begin_info = vk::CommandBufferBeginInfo::default()
                .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
            self.vk_device
                .begin_command_buffer(cmd, &begin_info)
                .map_err(|e| format!("vkBeginCommandBuffer(out) failed: {e:?}"))?;

            let pre_barriers = [
                image_barrier(
                    color_out,
                    vk::ImageLayout::GENERAL,
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    vk::AccessFlags::MEMORY_WRITE,
                    vk::AccessFlags::TRANSFER_READ,
                ),
                image_barrier(
                    dst_color,
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                    vk::AccessFlags::TRANSFER_READ,
                    vk::AccessFlags::TRANSFER_WRITE,
                ),
            ];
            self.vk_device.cmd_pipeline_barrier(
                cmd,
                vk::PipelineStageFlags::ALL_COMMANDS,
                vk::PipelineStageFlags::TRANSFER,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &pre_barriers,
            );

            let region = [copy_region(width, height)];
            self.vk_device.cmd_copy_image(
                cmd,
                color_out,
                vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                dst_color,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &region,
            );

            // Restore `dst_color` to `TRANSFER_SRC_OPTIMAL` so wgpu's resource tracker
            // stays consistent before `ui_pass`, and return `color_out` to `GENERAL`.
            let post_barriers = [
                image_barrier(
                    dst_color,
                    vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    vk::AccessFlags::TRANSFER_WRITE,
                    vk::AccessFlags::MEMORY_READ | vk::AccessFlags::MEMORY_WRITE,
                ),
                image_barrier(
                    color_out,
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    vk::ImageLayout::GENERAL,
                    vk::AccessFlags::TRANSFER_READ,
                    vk::AccessFlags::MEMORY_READ | vk::AccessFlags::MEMORY_WRITE,
                ),
            ];
            self.vk_device.cmd_pipeline_barrier(
                cmd,
                vk::PipelineStageFlags::TRANSFER,
                vk::PipelineStageFlags::ALL_COMMANDS,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &post_barriers,
            );

            self.vk_device
                .end_command_buffer(cmd)
                .map_err(|e| format!("vkEndCommandBuffer(out) failed: {e:?}"))?;

            let wait_values = [wait_value];
            let mut timeline = vk::TimelineSemaphoreSubmitInfo::default()
                .wait_semaphore_values(&wait_values);
            let wait_sems = [self.sync.vk_semaphore];
            let wait_stages = [vk::PipelineStageFlags::TRANSFER];
            let cmds = [cmd];
            let submit = vk::SubmitInfo::default()
                .wait_semaphores(&wait_sems)
                .wait_dst_stage_mask(&wait_stages)
                .command_buffers(&cmds)
                .push_next(&mut timeline);

            let hal_queue = wgpu_queue
                .as_hal::<wgpu::hal::api::Vulkan>()
                .ok_or("wgpu queue is not Vulkan")?;
            hal_queue
                .with_locked_raw_queue(|vk_queue| {
                    self.vk_device.queue_submit(vk_queue, &[submit], fence)
                })
                .map_err(|e| format!("vkQueueSubmit(copy_out) failed: {e:?}"))?;
        }

        self.frames[idx].fence_pending = true;
        self.frame_cursor = (self.frame_cursor + 1) % self.frames.len();
        Ok(())
    }

    fn wait_all_fences(&mut self) {
        let fences: Vec<vk::Fence> = self
            .frames
            .iter()
            .filter(|f| f.fence_pending)
            .map(|f| f.fence_out)
            .collect();
        if !fences.is_empty() {
            unsafe {
                let _ = self.vk_device.wait_for_fences(&fences, true, 2_000_000_000);
            }
            for f in &mut self.frames {
                f.fence_pending = false;
            }
        }
    }

    pub fn destroy_textures(&mut self, vk_device: &ash::Device) {
        for slot in [&mut self.color_in, &mut self.depth_in, &mut self.color_out] {
            if let Some(tex) = slot.take() {
                unsafe {
                    vk_device.destroy_image(tex.vk_image, None);
                    vk_device.free_memory(tex.vk_memory, None);
                    let _ = CloseHandle(tex.nt_handle);
                }
            }
        }
        self.extent = (0, 0);
        self.color_out_initialized = false;
    }
}

impl Drop for VkD3d12Bridge {
    fn drop(&mut self) {
        let _ = self.wait_d3d12_idle();
        self.wait_all_fences();
        let vk_device = self.vk_device.clone();
        self.destroy_textures(&vk_device);
        unsafe {
            for frame in self.frames.drain(..) {
                vk_device.destroy_fence(frame.fence_out, None);
            }
            vk_device.destroy_command_pool(self.vk_cmd_pool, None);
            vk_device.destroy_semaphore(self.sync.vk_semaphore, None);
            let _ = CloseHandle(self.sync.nt_handle);
            let _ = CloseHandle(self.cpu_event);
        }
    }
}

fn transition_barrier(
    res: &ID3D12Resource,
    before: D3D12_RESOURCE_STATES,
    after: D3D12_RESOURCE_STATES,
) -> D3D12_RESOURCE_BARRIER {
    D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            Transition: ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                pResource: ManuallyDrop::new(Some(res.clone())),
                Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                StateBefore: before,
                StateAfter: after,
            }),
        },
    }
}

fn record_d3d12_barriers(
    cmd_list: &ID3D12GraphicsCommandList,
    barriers: &mut [D3D12_RESOURCE_BARRIER],
) {
    unsafe {
        cmd_list.ResourceBarrier(barriers);
        for b in barriers {
            let trans: &mut D3D12_RESOURCE_TRANSITION_BARRIER = &mut b.Anonymous.Transition;
            ManuallyDrop::drop(&mut trans.pResource);
            ManuallyDrop::drop(&mut b.Anonymous.Transition);
        }
    }
}

fn image_barrier(
    image: vk::Image,
    old_layout: vk::ImageLayout,
    new_layout: vk::ImageLayout,
    src_access_mask: vk::AccessFlags,
    dst_access_mask: vk::AccessFlags,
) -> vk::ImageMemoryBarrier<'static> {
    vk::ImageMemoryBarrier::default()
        .src_access_mask(src_access_mask)
        .dst_access_mask(dst_access_mask)
        .old_layout(old_layout)
        .new_layout(new_layout)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(image)
        .subresource_range(vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            base_mip_level: 0,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        })
}

fn copy_region(width: u32, height: u32) -> vk::ImageCopy {
    let layers = vk::ImageSubresourceLayers {
        aspect_mask: vk::ImageAspectFlags::COLOR,
        mip_level: 0,
        base_array_layer: 0,
        layer_count: 1,
    };
    vk::ImageCopy::default()
        .src_subresource(layers)
        .dst_subresource(layers)
        .extent(vk::Extent3D { width, height, depth: 1 })
}

fn create_shared_fence(
    d3d12_device: &ID3D12Device,
    vk_instance: &ash::Instance,
    vk_device: &ash::Device,
) -> Result<SharedFence, String> {
    let d3d12_fence: ID3D12Fence = unsafe { d3d12_device.CreateFence(0, D3D12_FENCE_FLAG_SHARED) }
        .map_err(|e| format!("CreateFence(SHARED) failed: {e}"))?;

    let nt_handle = unsafe {
        d3d12_device.CreateSharedHandle(&d3d12_fence, None, GENERIC_ALL.0, None)
    }
    .map_err(|e| format!("CreateSharedHandle(fence) failed: {e}"))?;

    let mut sem_type = vk::SemaphoreTypeCreateInfo::default()
        .semaphore_type(vk::SemaphoreType::TIMELINE)
        .initial_value(0);
    let sem_info = vk::SemaphoreCreateInfo::default().push_next(&mut sem_type);
    let vk_semaphore = unsafe { vk_device.create_semaphore(&sem_info, None) }
        .map_err(|e| format!("vkCreateSemaphore(TIMELINE) failed: {e:?}"))?;

    let ext_sem = ash::khr::external_semaphore_win32::Device::new(vk_instance, vk_device);
    let import_info = vk::ImportSemaphoreWin32HandleInfoKHR::default()
        .semaphore(vk_semaphore)
        .handle_type(vk::ExternalSemaphoreHandleTypeFlags::D3D12_FENCE)
        .handle(nt_handle.0 as vk::HANDLE);
    unsafe { ext_sem.import_semaphore_win32_handle(&import_info) }
        .map_err(|e| format!("vkImportSemaphoreWin32HandleKHR failed: {e:?}"))?;

    Ok(SharedFence { d3d12_fence, nt_handle, vk_semaphore, value: 0 })
}

#[allow(clippy::too_many_arguments)]
fn create_shared_texture(
    d3d12_device: &ID3D12Device,
    vk_instance: &ash::Instance,
    vk_phys: vk::PhysicalDevice,
    vk_device: &ash::Device,
    width: u32,
    height: u32,
    dxgi_format: DXGI_FORMAT,
    vk_format: vk::Format,
    d3d12_flags: D3D12_RESOURCE_FLAGS,
    vk_usage: vk::ImageUsageFlags,
) -> Result<SharedTexture, String> {
    let heap_props = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Width: width as u64,
        Height: height,
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: dxgi_format,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_UNKNOWN,
        Flags: d3d12_flags,
        ..Default::default()
    };

    let mut d3d12_res: Option<ID3D12Resource> = None;
    unsafe {
        d3d12_device.CreateCommittedResource(
            &heap_props,
            D3D12_HEAP_FLAG_SHARED,
            &desc,
            D3D12_RESOURCE_STATE_COMMON,
            None,
            &mut d3d12_res,
        )
    }
    .map_err(|e| format!("CreateCommittedResource(shared tex) failed: {e}"))?;
    let d3d12 = d3d12_res.ok_or("CreateCommittedResource returned null")?;

    let nt_handle = unsafe { d3d12_device.CreateSharedHandle(&d3d12, None, GENERIC_ALL.0, None) }
        .map_err(|e| format!("CreateSharedHandle(tex) failed: {e}"))?;

    let mut ext_img_info = vk::ExternalMemoryImageCreateInfo::default()
        .handle_types(vk::ExternalMemoryHandleTypeFlags::D3D12_RESOURCE);
    let img_info = vk::ImageCreateInfo::default()
        .image_type(vk::ImageType::TYPE_2D)
        .format(vk_format)
        .extent(vk::Extent3D { width, height, depth: 1 })
        .mip_levels(1)
        .array_layers(1)
        .samples(vk::SampleCountFlags::TYPE_1)
        .tiling(vk::ImageTiling::OPTIMAL)
        .usage(vk_usage)
        .sharing_mode(vk::SharingMode::EXCLUSIVE)
        .initial_layout(vk::ImageLayout::UNDEFINED)
        .push_next(&mut ext_img_info);

    let vk_image = unsafe { vk_device.create_image(&img_info, None) }
        .map_err(|e| format!("vkCreateImage(shared) failed: {e:?}"))?;

    let mem_req = unsafe { vk_device.get_image_memory_requirements(vk_image) };
    let ext_mem = ash::khr::external_memory_win32::Device::new(vk_instance, vk_device);
    let mut handle_props = vk::MemoryWin32HandlePropertiesKHR::default();
    unsafe {
        ext_mem.get_memory_win32_handle_properties(
            vk::ExternalMemoryHandleTypeFlags::D3D12_RESOURCE,
            nt_handle.0 as vk::HANDLE,
            &mut handle_props,
        )
    }
    .map_err(|e| format!("vkGetMemoryWin32HandlePropertiesKHR failed: {e:?}"))?;

    let phys_mem = unsafe { vk_instance.get_physical_device_memory_properties(vk_phys) };
    let type_bits = mem_req.memory_type_bits & handle_props.memory_type_bits;
    let mem_type_idx = (0..phys_mem.memory_type_count)
        .find(|i| (type_bits & (1 << i)) != 0)
        .ok_or("no compatible Vulkan memory type for D3D12 shared handle")?;

    let mut dedicated = vk::MemoryDedicatedAllocateInfo::default().image(vk_image);
    let mut import_mem = vk::ImportMemoryWin32HandleInfoKHR::default()
        .handle_type(vk::ExternalMemoryHandleTypeFlags::D3D12_RESOURCE)
        .handle(nt_handle.0 as vk::HANDLE);
    let alloc_info = vk::MemoryAllocateInfo::default()
        .allocation_size(mem_req.size)
        .memory_type_index(mem_type_idx)
        .push_next(&mut dedicated)
        .push_next(&mut import_mem);

    let vk_memory = unsafe { vk_device.allocate_memory(&alloc_info, None) }
        .map_err(|e| format!("vkAllocateMemory(D3D12 import) failed: {e:?}"))?;
    unsafe { vk_device.bind_image_memory(vk_image, vk_memory, 0) }
        .map_err(|e| format!("vkBindImageMemory(shared) failed: {e:?}"))?;

    Ok(SharedTexture { d3d12, nt_handle, vk_image, vk_memory })
}

fn create_matrix_upload_buffer(d3d12_device: &ID3D12Device) -> Result<MatrixUploadBuffer, String> {
    let heap_props = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_UPLOAD, ..Default::default() };
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: 256, // 128 bytes used ([M, inv(M)]), 256-byte aligned
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: DXGI_FORMAT_UNKNOWN,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        Flags: D3D12_RESOURCE_FLAG_NONE,
        ..Default::default()
    };

    let mut buf: Option<ID3D12Resource> = None;
    unsafe {
        d3d12_device.CreateCommittedResource(
            &heap_props,
            D3D12_HEAP_FLAG_NONE,
            &desc,
            D3D12_RESOURCE_STATE_GENERIC_READ,
            None,
            &mut buf,
        )
    }
    .map_err(|e| format!("CreateCommittedResource(MatrixBuffer) failed: {e}"))?;
    let d3d12 = buf.ok_or("MatrixBuffer returned null")?;

    let mut mapped: *mut std::ffi::c_void = std::ptr::null_mut();
    unsafe { d3d12.Map(0, None, Some(&mut mapped)) }
        .map_err(|e| format!("MatrixBuffer::Map failed: {e}"))?;

    Ok(MatrixUploadBuffer { d3d12, mapped_ptr: mapped.cast::<f32>() })
}
