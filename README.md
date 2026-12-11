![Net-Latch Header](assets/netlatch-header.jpg)

# Net-Latch

**Instant Wi-Fi Switcher & Automatic Dead-Link Failover for Windows.**

`Net-Latch` is a lightweight, native Windows desktop utility written in pure **Rust** (`eframe` / `egui` + `wgpu` + Win32 `wlanapi.dll`). It actively monitors your live connection for both hard disconnects and silent **"zombie" Wi-Fi** drops (full signal bars with zero actual internet), automatically latching onto the next trusted backup network in your priority whitelist.

---

## Why Net-Latch?

1. **Catches "Zombie" Wi-Fi Drops:** Windows normally stays stuck on a router as long as the physical radio signal has bars—even when upstream internet is completely dead. `Net-Latch` runs a lightweight background TCP heartbeat (`1.1.1.1:53` with `8.8.8.8:53` fallback) to verify real packet reachability.
2. **Ordered Priority Auto-Failover (`#1` → `#2` → `#3`):** Group trusted networks (e.g., primary office/home 5GHz, backup 2.4GHz, emergency mobile hotspot) into a persistent priority queue. When a link fails, `Net-Latch` cascades cleanly down your queue.
3. **60-Second Anti-Flap Cooldowns:** Failed or unreachable networks are placed in a per-SSID `60s` cooldown map so your laptop never bounces back and forth onto a broken router.
4. **Zero Password Storage:** Connects directly through Windows' native encrypted WLAN profiles (`WlanConnect`), so `Net-Latch` never asks for or stores plaintext Wi-Fi passwords on disk.
5. **Hardware-Native Footprint:** Rendered directly on the GPU via `wgpu` (`DirectX 12` / `Vulkan`) with custom `Figtree` typography and `Phosphor` vector icons—zero Electron or WebView2 bloat.

---

## How Auto-Failover Works

![Net-Latch Auto-Failover Overview](assets/netlatch-banner.jpg)

## Key Features

![Net-Latch Desktop UI Preview](assets/netlatch-ui-preview.jpg)

* **Live Wi-Fi Scanner & Cache Warmer:** Reads nearby SSIDs, signal quality (`0–100%`), and active connection state via `WlanGetAvailableNetworkList`, paired with a non-blocking background `WlanScan` thread so nearby networks stay fresh.
* **Segmented Multi-Page UI:** Instant `<0.001ms` tab routing between **Networks** (live signal cards, status pill, quick whitelist gear menu) and **Whitelist** (ranked `#1 Primary`, `#2 Backup`, `#3 Fallback` cards with 1-click Up/Down priority reordering).
* **Live Status Notifier & Failover Logs Modal:** Color-coded status banner displaying real-time connection checks, queue handoffs, and Win32 error details, plus a hamburger menu (`View Fail Logs`) modal with timestamped event history.
* **Opt-In Auto-Switch Toggle:** Start in safe manual mode (`Auto-Switch: OFF`) and enable hands-free background failover anytime with one click (`Auto-Switch: ON`), synchronized lock-free across threads via `Arc<AtomicBool>`.
* **Persistent TOML Configuration:** Automatically saves and loads your ordered whitelist at `%APPDATA%\netlatch\whitelist.toml` via `serde` + `toml`.

---

## Architecture

`Net-Latch` separates Win32 WLAN FFI calls, TOML configuration, and immediate-mode GPU UI components into clean Rust modules:

```text
netlatch_project/
├── Cargo.toml
├── assets/
│   ├── netlatch-header.jpg     # Wide hero title banner
│   ├── netlatch-banner.jpg     # Auto-failover workflow overview graphic
│   └── netlatch-ui-preview.jpg # Side-by-side Networks & Whitelist UI showcase
└── src/
    ├── main.rs                 # Entry point: primary wgpu setup, background scan/failover threads & app state
    ├── client/
    │   ├── mod.rs
    │   ├── route.rs            # Page router enum & segmented pill top navigation bar
    │   ├── homepage.rs         # Live Wi-Fi network cards, custom vector signal bars & status header
    │   └── wifipage.rs         # Failover Whitelist priority queue, reorder controls & Auto-Switch toggle
    ├── config/
    │   ├── mod.rs
    │   ├── font.rs             # Global Figtree + Phosphor icon font registration
    │   ├── options.rs          # Anchored per-network gear popup menu (Add / Remove Whitelist)
    │   └── whitelist.rs        # TOML serialization/deserialization (%APPDATA%\netlatch\whitelist.toml)
    ├── server/
    │   ├── mod.rs
    │   ├── home.rs             # Win32 WlanEnumInterfaces, WlanGetAvailableNetworkList & WlanScan wrappers
    │   └── wifi.rs             # TCP reachability probe, WlanConnect switcher & cooldown failover watchdog
    └── public/
        ├── Figtree-Regular.ttf # Primary UI font
        └── Phosphor.ttf        # Icon font
```

---

## Design System

* **Typography:** `Figtree Regular` (`11.5px – 24px`) paired with `Phosphor Icons Regular` fallback.
* **Color Palette:**
  * **Surfaces & Borders:** Pure White (`#FFFFFF`), Slate 50 (`#F8FAFC`), Slate 100 (`#F1F5F9`), Slate 200 (`#E2E8F0`)
  * **Text & Primary Actions:** Deep Slate (`#0F172A`), Muted Slate (`#64748B`)
  * **Brand & Signal Accents:** Royal Blue (`#2563EB` / `#EFF6FF`), Connected Emerald (`#16A34A` / `#F0FDF4`), Warning Amber (`#D97706`), Danger Red (`#DC2626`)

---

## Getting Started

### Prerequisites
* **OS:** Windows 10 or Windows 11
* **Rust:** `1.85+` (Rust 2024 edition)
* **Windows Location Permission:** Ensure *Settings → Privacy & security → Location → Let desktop apps access your location* is enabled so Windows allows `wlanapi.dll` to enumerate nearby Wi-Fi SSIDs.

### Run in Development
```powershell
cargo run
```

### Build Optimized Release Binary
```powershell
cargo build --release
```
The standalone executable will be generated at `target\release\netlatch_project.exe`.

---

## License

This project is licensed under the [MIT License](LICENSE).
