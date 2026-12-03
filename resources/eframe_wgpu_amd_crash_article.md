# How My 30-Line Safe Rust GUI App Segfaulted Before Opening a Window (`egui` + `wgpu` on Windows)

One of Rust's biggest selling points is memory safety: if you don't write `unsafe`, you shouldn't get random segfaults or access violations.

So imagine my surprise when I wrote a tiny, 100% safe "Hello World" desktop GUI app in Rust using `eframe` (`egui`), hit `cargo run`, and immediately got greeted by this:

```text
error: process didn't exit successfully: `target\debug\my_app.exe` (exit code: 0xc0000005, STATUS_ACCESS_VIOLATION)
```

No window. No Rust panic message. Even `RUST_BACKTRACE=1` printed nothing at all. The process just died instantly.

Here is what actually happened under the hood — and the 5-line configuration change that fixed it.

---

## The Setup

My `Cargo.toml` and `main.rs` couldn't have been simpler. I was using `eframe = "0.37.0"` with the default `wgpu` backend:

```toml
[dependencies]
eframe = "0.37.0"
```

```rust
use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([400.0, 500.0]),
        ..Default::default()
    };

    eframe::run_native(
        "My first rust app",
        options,
        Box::new(|_cc| Ok(Box::new(MyApp::default()))),
    )
}

#[derive(Default)]
struct MyApp;

impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Hello World!");
        });
    }
}
```

At first, I assumed I must have misused `eframe` or set up my app struct wrong. But `RUST_BACKTRACE=1` was completely silent because Rust panics unwind cleanly — `0xc0000005` (`STATUS_ACCESS_VIOLATION`) is a hard OS-level memory fault.

---

## Catching the Culprit in a Debugger

Since `RUST_BACKTRACE` can't catch native hardware exceptions in external DLLs, the next step was inspecting the crash under a Windows debugger with debug symbols loaded.

The call stack immediately gave away the plot twist — **my `MyApp::ui` function never even ran**:

```text
Exception: 0xC0000005 (STATUS_ACCESS_VIOLATION)
#00 atio6axx.dll!GetSettingsBlobsAll+0x64A9CB
#03 atio6axx.dll!DrvSetCallbackProcs+0x14
#04 atig6pxx.dll!DrvSetCallbackProcs+0x40
#07 opengl32.dll!wglChoosePixelFormat+0xED
#08 gdi32full.dll!ChoosePixelFormat+0x62
#10 wgpu_hal::gles::wgl::setup_pixel_format          (wgpu-hal-30.0.2/src/gles/wgl.rs:230)
#11 wgpu_hal::gles::wgl::create_instance_device      (wgpu-hal-30.0.2/src/gles/wgl.rs:428)
```

Look at frame `#00`: **`atio6axx.dll`**.

That isn't Rust code at all — that's **AMD's Radeon OpenGL driver** on Windows!

---

## Wait... Why Is `wgpu` Touching OpenGL on Windows?

This raised an obvious question: I'm on modern Windows, where DirectX 12 and Vulkan are right there. Why is `wgpu` loading an OpenGL driver?

Digging into `egui-wgpu` and `wgpu-hal` revealed the exact chain of events:

1. **`eframe` uses `wgpu` by default:** Instead of bundling a bloated Chromium instance like Electron, `egui` + `wgpu` tessellates every button and character into triangles and sends them straight to the GPU like a lightweight game engine.
2. **`egui-wgpu` enables OpenGL alongside primary backends:** By default, `WgpuSetupCreateNew` hands `wgpu` an "allowed list" of backends (`Backends::PRIMARY | Backends::GL`):
   ```rust
   backends: wgpu::Backends::from_env()
       .unwrap_or(wgpu::Backends::PRIMARY | wgpu::Backends::GL)
   ```
3. **`wgpu` knocks on *every* enabled backend's door at startup:** Even though `wgpu` ultimately prefers Vulkan or DirectX 12 on Windows, creating the `wgpu::Instance` initializes every backend in that bitmask so it can enumerate available adapters.
4. **AMD's OpenGL ICD crashes during `ChoosePixelFormat`:** To probe OpenGL on Windows (`WGL`), `wgpu-hal` spawns a background thread (`wgpu-hal WGL Instance Thread`), creates a hidden `1x1` dummy window, and calls Win32 `ChoosePixelFormat`. Windows loads `atio6axx.dll` — which immediately faults with `STATUS_ACCESS_VIOLATION` (a notorious issue on AMD laptops when Windows Update silently overwrites AMD Adrenalin drivers with a broken OpenGL ICD).

Because graphics drivers run in the same process space in C/C++, an access violation inside `atio6axx.dll` takes down the entire Rust process instantly — no matter how memory-safe your Rust code is.

---

## How to Fix It

### Fix 1: Restrict `wgpu` to Primary Backends in Code (Recommended)

Instead of letting `wgpu` probe OpenGL, restrict its allowed backend list to **`Backends::PRIMARY`**, which automatically covers modern native APIs across every desktop OS:
* **Windows:** Vulkan + DirectX 12 (including Microsoft WARP fallback)
* **macOS:** Metal
* **Linux:** Vulkan

Because `eframe` re-exports both `egui_wgpu` and `wgpu`, you don't need any extra dependencies in `Cargo.toml`:

```rust
use eframe::egui;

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

**Is there any performance hit?** None at all — in fact, startup is slightly *faster*. `wgpu` was going to pick Vulkan or DirectX 12 anyway, and skipping `Backends::GL` avoids spawning an extra WGL thread, creating a hidden dummy window, and loading OpenGL DLLs into memory. Plus, your compiled `.exe` is protected on other users' machines with broken OpenGL drivers.

### Fix 2: Quick Test via Environment Variable

If you want to verify this without touching any code, force DirectX 12 or Vulkan before running Cargo:

```powershell
$env:WGPU_BACKEND = "dx12"   # or "vulkan"
cargo run
```

### Fix 3: Clean-Reinstall AMD Adrenalin Drivers

If you also run other OpenGL software on your machine, clean-reinstalling **AMD Software: Adrenalin Edition** (using the AMD Cleanup Utility) replaces the corrupted `atio6axx.dll` left behind by Windows Update. *(Note: Don't try to work around the `wgpu` crash by switching `eframe` to the `glow` renderer first — `glow` is pure OpenGL and will hit the exact same broken driver!)*

---

## Takeaways

* **`0xc0000005` (`STATUS_ACCESS_VIOLATION`) in safe Rust almost always points across an FFI boundary** — most commonly GPU drivers, audio libraries, or OS windowing APIs.
* **When `RUST_BACKTRACE=1` prints nothing**, you aren't dealing with a Rust `panic!` — attach a native debugger (`lldb`, `cdb`, or WinDbg) to see which DLL faulted.
* **On desktop `egui` / `eframe` apps**, defaulting `wgpu` to `Backends::PRIMARY` avoids unnecessary legacy OpenGL driver probes on startup while keeping native Vulkan, DirectX 12, and Metal performance.
