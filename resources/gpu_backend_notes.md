# GPU Backend & `0xc0000005` Crash Reference Notes

## 1. Root Cause Summary
* **Error:** `exit code: 0xc0000005, STATUS_ACCESS_VIOLATION` before the window opens.
* **Faulting Module:** `atio6axx.dll` (AMD Radeon OpenGL driver on Windows), triggered inside Win32 `ChoosePixelFormat` on `wgpu-hal`'s `"wgpu-hal WGL Instance Thread"`.
* **Why It Happened:**
  * Your laptop hardware is fine, and OpenGL is not missing — rather, `atio6axx.dll` has a driver bug (commonly caused by Windows Update overwriting AMD Adrenalin drivers).
  * `eframe` (`egui-wgpu`) defaults to `Backends::PRIMARY | Backends::GL`. Even though `wgpu` prefers Vulkan or DirectX 12 on Windows, it probes *all* enabled backends at startup to enumerate adapters. Probing `Backends::GL` loaded `atio6axx.dll` and crashed the process before `MyApp::ui` ever ran.

---

## 2. Recommended Code Fix (`src/main.rs`)
Pass an allowed list of modern native backends (`Backends::PRIMARY`) via `NativeOptions::wgpu_options` so `wgpu` never probes legacy OpenGL:

```rust
fn main() -> eframe::Result {
    let mut wgpu_setup = eframe::egui_wgpu::WgpuSetupCreateNew::without_display_handle();
    wgpu_setup.instance_descriptor.backends =
        eframe::wgpu::Backends::from_env().unwrap_or(eframe::wgpu::Backends::PRIMARY);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([400.0, 500.0]),
        wgpu_options: eframe::egui_wgpu::WgpuConfiguration {
            wgpu_setup: eframe::egui_wgpu::WgpuSetup::CreateNew(wgpu_setup),
            ..Default::default()
        },
        ..Default::default()
    };

    eframe::run_native(
        "My first rust app",
        options,
        Box::new(|_cc| Ok(Box::new(MyApp::default()))),
    )
}
```

### Alternative Quick Test (PowerShell)
```powershell
$env:WGPU_BACKEND = "dx12"   # or "vulkan"
cargo run
```

---

## 3. Performance & Compatibility Notes
* **Zero performance loss (slightly faster startup):** `Backends::PRIMARY` uses modern low-overhead GPU APIs and skips spawning the background WGL thread, creating a hidden dummy window, and loading `opengl32.dll` / `atio6axx.dll`.
* **Cross-platform coverage of `Backends::PRIMARY`:**
  * **Windows:** Vulkan + DirectX 12 (every Windows 10/11 machine has DirectX 12 built in, including Microsoft WARP fallback; nearly all laptops since ~2016 also support Vulkan).
  * **macOS:** Metal.
  * **Linux:** Vulkan.
* **Why `egui` + `wgpu` is so lightweight:** Instead of bundling Chromium (like Electron), `egui` tessellates UI widgets and text into triangles and renders them directly through Vulkan / DX12 / Metal.

---

## 4. Extra Codebase Tips
* **`Cargo.toml` simplification:** `eframe = "0.37.0"` already enables `"wgpu"` via `"default"` (having both `default-features = false` and `"default"` in `features` cancels out). Avoid switching to `"glow"` on this machine unless AMD Adrenalin drivers are clean-reinstalled, since `glow` uses OpenGL directly.
* **Immediate-mode state in `src/client/homepage.rs`:** `ui()` runs every frame (~60 FPS). Store `title` and `description` once in `HomePageProperties` (via `Default` or `new()`) and pass `&self.title` / `&self.description` to `ui.heading(...)` and `ui.label(...)` instead of instantiating and `.clone()`-ing strings on every frame.
* **GPU logging:** Add `env_logger` (`env_logger::init()` in `main()`) and run with `$env:RUST_LOG="eframe=debug,egui_wgpu=debug"` to inspect which GPU adapter and backend `wgpu` selects.
