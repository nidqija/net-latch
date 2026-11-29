# netlatch

**Sub-10ms Wi-Fi switcher and dead-link detector for Windows.**

`netlatch` is a lightweight, single-binary Windows desktop utility written in pure Rust. It replaces Windows' sluggish Quick Settings Wi-Fi menu with an instant, keyboard-driven global hotkey overlay while actively monitoring your connection for silent "zombie" drops (4 bars of Wi-Fi with zero actual internet).

---

## Why `netlatch`?

1. **Zero-Latency Manual Switching:** Windows Quick Settings (`Win + A`) takes several seconds to animate, scan, and connect. `netlatch` keeps a pre-warmed GPU overlay hidden in VRAM and reads directly from cached driver states—popping open in **<5ms** when you press your shortcut.

2. **Catches "Zombie" Wi-Fi:** Windows only reacts when the physical RF signal drops completely. `netlatch` continuously probes actual packet reachability (`1.1.1.1:53`), catching stalled routers and dead upstream links within seconds.

3. **Alert-First Safety (with Optional Auto-Failover):** By default (`auto_connect = false`), `netlatch` immediately pings you on your desktop the moment your internet cuts off—so you never accidentally burn mobile hotspot data without knowing. Toggle auto-failover on with one click whenever you want hands-free switching across saved backup networks.

---

## Features

* **Instant Global Hotkey (`Alt + W`):** Summons a borderless, always-on-top network switcher from anywhere.

* **Keyboard-First UX:** Auto-focused fuzzy search, `Up`/`Down` navigation, `Enter` to connect and dismiss, `Esc` to close.

* **Dual-Trigger Disconnect Monitor:** Combines instant OS-level `WlanRegisterNotification` callbacks with a lightweight TCP heartbeat probe.

* **Priority Auto-Failover & Flap Protection:** Configurable priority list of saved Windows Wi-Fi profiles with per-SSID cooldown timers to prevent rapid bouncing between unstable networks.

* **Tiny Footprint:** Single standalone `.exe` (~6–8 MB idle RAM) using native Win32 APIs and immediate-mode GPU rendering—zero Electron or WebView2 bloat.

---

## Architecture

`netlatch` uses a flat, file-based module layout separating Win32 FFI calls, background monitoring, and immediate-mode UI rendering:

```text
netlatch/
├── Cargo.toml
├── config.example.toml     # Default configuration template
└── src/
    ├── main.rs             # Entry point: initializes shared state, daemon thread, and pre-warmed window
    ├── state.rs            # Thread-safe AppState (Arc<RwLock>) and TOML config management
    ├── wlan.rs             # Safe Rust wrappers around Windows wlanapi.dll
    ├── monitor.rs          # Background WLAN event listener + TCP probe + failover state machine
    ├── hotkey.rs           # Global OS hotkey listener (user32.dll) + desktop alert dispatcher
    └── ui.rs               # Immediate-mode egui overlay (fuzzy filter, keyboard nav, status banner)