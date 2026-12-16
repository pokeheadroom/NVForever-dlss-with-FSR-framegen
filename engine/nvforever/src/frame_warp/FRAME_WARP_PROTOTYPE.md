# NVForever — Prototipo de NVIDIA Reflex 2 Frame Warp (Puente Vulkan ↔ D3D12)

Este prototipo integra `nvngx_latewarp.dll` (NGX Feature ID 15) en **NVForever** sin modificar ni romper la ruta de **DLSS Super Resolution / Streamline** ni **FSR 3.1** en Vulkan.

## Por qué no rompe DLSS ni FSR 3.1

1. **Intacto `set_vulkan_library` (Streamline):** En `engine/vendor/bevy_render/src/renderer/raw_vulkan_init.rs`, registrar un callback de *instancia* (`add_create_instance_callback`) desactiva la carga de `sl.interposer.dll`. Por eso `frame_warp/mod.rs` **solo** usa `add_create_device_callback` para añadir `VK_KHR_external_memory_win32` y `VK_KHR_external_semaphore_win32`.
2. **Orden en `Core3d`:** El pase corre en `.after(Core3dSystems::PostProcess).before(ui_pass)`:
   - **DLSS SR** y **FSR 3.1** ya terminaron de escalar el frame.
   - El **postprocesado** ya terminó.
   - **`ui_pass` aún no dibuja**, por lo que `ViewTarget::main_texture()` es exactamente el buffer `HudlessColor` y el HUD se dibuja nítido encima del frame ya deformado (*warped*).
3. **Aislado detrás de `NVF_FRAME_WARP=1`:** Si la variable de entorno no está activa (o falta `nvngx_latewarp.dll`), no se crea ningún dispositivo D3D12 ni se añade sobrecarga.
4. **Compatible con GPL-3.0:** No enlaza estáticamente `nvsdk_ngx_s.lib`; carga `_nvngx.dll` del driver y `nvngx_latewarp.dll` dinámicamente en tiempo de ejecución desde `<exe_dir>\dlss\`.

## Archivos incluidos

- `mod.rs` — Plugin Bevy (`FrameWarpPlugin`), registro seguro de extensiones Vulkan y pase `Core3d`.
- `ngx_d3d12.rs` — Loader dinámico en Rust puro para `_nvngx.dll` / `nvngx_latewarp.dll` (vtable MSVC de `NVSDK_NGX_Parameter`, Feature 15 y `build_matrix_buffer` desde `glam::Mat4` de Bevy a row-major DirectXMath).
- `vk_d3d12_bridge.rs` — Dispositivo auxiliar `ID3D12Device` emparejado por **LUID** con el `VkPhysicalDevice` activo, texturas compartidas NT (`HudlessColor`, `Depth`, `Output` UAV), `MatrixBuffer` de 128 bytes mapeado persistentemente y `ID3D12Fence` ↔ `VkSemaphore` de tipo *timeline*.

## Integración paso a paso en tu fork de NVForever

1. **Copia la carpeta** `frame_warp_prototype/` como `engine/nvforever/src/frame_warp/`.
2. **Añade `Win32_Graphics_Direct3D12` y `Win32_System_Memory`** en `engine/nvforever/Cargo.toml` bajo `[target.'cfg(windows)'.dependencies]`:
   ```toml
   windows = { version = "0.62", features = [
       "Win32_Foundation",
       "Win32_Graphics_Direct3D",
       "Win32_Graphics_Direct3D12",
       "Win32_Graphics_Dxgi",
       "Win32_Graphics_Dxgi_Common",
       "Win32_Graphics_Gdi",
       "Win32_System_Memory",
   ] }
   ```
3. **Registra el módulo y el plugin** en `engine/nvforever/src/main.rs`:
   ```rust
   mod frame_warp;
   // En la construcción de App, antes de DefaultPlugins / RenderPlugin:
   app.add_plugins(frame_warp::FrameWarpPlugin);
   ```
4. **Coloca el binario de NVIDIA** en `<carpeta de nvforever.exe>\dlss\nvngx_latewarp.dll` (v310.7.0 obtenida de *THE FINALS* vía Steam).
5. **Compila y prueba** (respetando LF y `cargo check` / `clippy` en tu rama):
   ```powershell
   cargo check -p nvforever
   $env:NVF_FRAME_WARP = "1"
   .\target\release\nvforever.exe --upscaler dlss
   ```

## Siguientes 3 pasos para pasar de prototipo a funcional en pantalla

El esqueleto deja lista toda la infraestructura D3D12/NGX/interop; en pruebas locales sobre GPU quedan 3 piezas concretas por rematar:

1. **Copia y barreras Vulkan (`vkCmdCopyImage` + `vkQueueSubmit2`):** En `frame_warp_pass` (`mod.rs`), conectar las dos colas de copia Vulkan usando `bridge.sync.vk_semaphore` (`signal = v+1` tras copiar `main_texture` y la profundidad `fsr_depth` a `color_in`/`depth_in`, y `wait = v+2` antes de copiar `color_out` de vuelta a `main_texture`).
2. **Barreras de estado en D3D12 (`vk_d3d12_bridge.rs`):** Insertar `ResourceBarrier` (`COMMON` → `NON_PIXEL_SHADER_RESOURCE` en `color_in`/`depth_in` y `COMMON` → `UNORDERED_ACCESS` en `color_out`, restaurando a `COMMON` al final) antes y después de `self.ngx.evaluate(...)`.
3. **Muestreo tardío del ratón (`LatestCameraMatrices`):** Actualizar `LatestCameraMatrices` desde el sistema de cámara/input más reciente (o un hilo de Raw Input de ratón) justo antes de `write_matrix_buffer` para que `target != rendered` y el warp reduzca latencia real de giro.
