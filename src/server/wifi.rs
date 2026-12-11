use std::collections::{HashMap, VecDeque};
use std::net::{SocketAddr, TcpStream};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};

use eframe::egui;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::NetworkManagement::WiFi::{
    WLAN_CONNECTION_PARAMETERS, WLAN_INTERFACE_INFO_LIST, WlanCloseHandle, WlanConnect,
    WlanEnumInterfaces, WlanFreeMemory, WlanOpenHandle, dot11_BSS_type_infrastructure,
    wlan_connection_mode_profile,
};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::core::PCWSTR;

use crate::config::whitelist::load_whitelist;
use crate::server::home::get_available_wifi;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum LogLevel {
    #[default]
    Idle,
    Info,
    Connecting,
    Warning,
    Success,
    Error,
}

#[derive(Clone, Debug)]
pub struct LogEntry {
    pub timestamp: String,
    pub level: LogLevel,
    pub message: String,
}

#[derive(Default)]
pub struct FailoverState {
    pub banner_level: LogLevel,
    pub banner_message: String,
    pub logs: VecDeque<LogEntry>,
    pub egui_ctx: Option<egui::Context>,
}

pub type SharedFailoverState = Arc<Mutex<FailoverState>>;

pub fn new_failover_state() -> SharedFailoverState {
    Arc::new(Mutex::new(FailoverState {
        banner_level: LogLevel::Idle,
        banner_message: "Auto-Switch is paused. Toggle ON to monitor connection.".to_string(),
        logs: VecDeque::new(),
        egui_ctx: None,
    }))
}

pub fn attach_egui_ctx(state: &SharedFailoverState, ctx: egui::Context) {
    if let Ok(mut guard) = state.lock() {
        guard.egui_ctx = Some(ctx);
    }
}

fn local_time_hms() -> String {
    let st = unsafe { GetLocalTime() };
    format!("{:02}:{:02}:{:02}", st.wHour, st.wMinute, st.wSecond)
}

/// Pushes a live notification + timestamped activity log entry and wakes the UI immediately.
pub fn push_failover_event(state: &SharedFailoverState, level: LogLevel, message: impl Into<String>) {
    let msg = message.into();
    println!("[Net-Latch] {msg}");

    if let Ok(mut guard) = state.lock() {
        guard.banner_level = level;
        guard.banner_message = msg.clone();

        if level != LogLevel::Idle {
            guard.logs.push_front(LogEntry {
                timestamp: local_time_hms(),
                level,
                message: msg,
            });
            if guard.logs.len() > 50 {
                guard.logs.pop_back();
            }
        }

        if let Some(ctx) = &guard.egui_ctx {
            ctx.request_repaint();
        }
    }
}

pub fn is_wifi_alive() -> bool {
    let targets: [SocketAddr; 2] = [
        SocketAddr::from(([1, 1, 1, 1], 53)), // Cloudflare DNS
        SocketAddr::from(([8, 8, 8, 8], 53)), // Google DNS fallback
    ];

    let timeout = Duration::from_millis(1500);

    targets
        .iter()
        .any(|addr| TcpStream::connect_timeout(addr, timeout).is_ok())
}

/// Connects to a saved Windows Wi-Fi profile, returning `Ok(())` or the Win32 error code.
pub fn try_connect_to_wifi(ssid: &str) -> Result<(), u32> {
    let wide_profile: Vec<u16> = ssid.encode_utf16().chain(std::iter::once(0)).collect();
    let mut last_err = 1168u32;
    let mut connected = false;

    unsafe {
        let mut ver = 0u32;
        let mut handle = HANDLE::default();

        let open_status = WlanOpenHandle(2, None, &mut ver, &mut handle);
        if open_status != 0 {
            return Err(open_status);
        }

        let mut iface_list: *mut WLAN_INTERFACE_INFO_LIST = std::ptr::null_mut();

        if WlanEnumInterfaces(handle, None, &mut iface_list) == 0 && !iface_list.is_null() {
            let count = (*iface_list).dwNumberOfItems as usize;
            let ifaces = std::slice::from_raw_parts((*iface_list).InterfaceInfo.as_ptr(), count);

            let params = WLAN_CONNECTION_PARAMETERS {
                wlanConnectionMode: wlan_connection_mode_profile,
                strProfile: PCWSTR(wide_profile.as_ptr()),
                pDot11Ssid: std::ptr::null_mut(),
                pDesiredBssidList: std::ptr::null_mut(),
                dot11BssType: dot11_BSS_type_infrastructure,
                dwFlags: 0,
            };

            for iface in ifaces {
                let status = WlanConnect(handle, &iface.InterfaceGuid, &params, None);
                if status == 0 {
                    connected = true;
                    break;
                } else {
                    last_err = status;
                }
            }

            WlanFreeMemory(iface_list.cast());
        }

        WlanCloseHandle(handle, None);
    }

    if connected { Ok(()) } else { Err(last_err) }
}

pub fn connect_to_wifi(ssid: &str) -> bool {
    try_connect_to_wifi(ssid).is_ok()
}

fn describe_wlan_error(code: u32) -> String {
    match code {
        1168 => "no saved password profile in Windows (code 1168)".to_string(),
        87 => "invalid WLAN profile parameter (code 87)".to_string(),
        5 => "access denied by Windows WLAN service (code 5)".to_string(),
        _ => format!("Win32 WLAN error code {code}"),
    }
}

// background worker function to check for wifi connectivity and auto-switch to backup network
pub fn start_auto_failover(auto_switch_enabled: Arc<AtomicBool>, failover_state: SharedFailoverState) {
    std::thread::spawn(move || {
        let mut fail_streak = 0u32;
        let mut cooldowns: HashMap<String, Instant> = HashMap::new();
        let cooldown_duration = Duration::from_secs(60);
        let mut last_attempted: Option<String> = None;
        let mut waiting_verification = false;

        loop {
            std::thread::sleep(Duration::from_secs(3));

            if !auto_switch_enabled.load(Ordering::Relaxed) {
                fail_streak = 0;
                last_attempted = None;
                waiting_verification = false;
                continue;
            }

            if is_wifi_alive() {
                if waiting_verification {
                    if let Some(ssid) = last_attempted.take() {
                        push_failover_event(
                            &failover_state,
                            LogLevel::Success,
                            format!("Connected to '{ssid}' — internet link verified!"),
                        );
                    }
                    waiting_verification = false;
                } else if fail_streak > 0 {
                    push_failover_event(
                        &failover_state,
                        LogLevel::Success,
                        "Connection recovered — TCP heartbeat healthy.",
                    );
                }
                fail_streak = 0;
                last_attempted = None;
                continue;
            }

            fail_streak += 1;
            push_failover_event(
                &failover_state,
                LogLevel::Warning,
                format!("Heartbeat check failed ({fail_streak}/2) — verifying link..."),
            );

            if fail_streak < 2 {
                continue;
            }

            fail_streak = 0;
            waiting_verification = false;

            let available = get_available_wifi();
            let whitelist = load_whitelist();

            if whitelist.is_empty() {
                push_failover_event(
                    &failover_state,
                    LogLevel::Error,
                    "Connection down, and your failover whitelist is empty!",
                );
                continue;
            }

            if let Some(current) = available.iter().find(|n| n.is_connected) {
                cooldowns.insert(current.ssid.clone(), Instant::now());
                push_failover_event(
                    &failover_state,
                    LogLevel::Warning,
                    format!(
                        "Link dropped on '{}' (60s cooldown) — moving to next Wi-Fi in queue...",
                        current.ssid
                    ),
                );
            }

            if let Some(prev_target) = last_attempted.take() {
                if !cooldowns.contains_key(&prev_target)
                    || cooldowns[&prev_target].elapsed() >= Duration::from_secs(2)
                {
                    push_failover_event(
                        &failover_state,
                        LogLevel::Error,
                        format!(
                            "'{prev_target}' failed to reach internet (60s cooldown) — moving to next in queue..."
                        ),
                    );
                }
                cooldowns.insert(prev_target, Instant::now());
            }

            let mut started_switch = false;

            for (idx, target_ssid) in whitelist.iter().enumerate() {
                let rank = idx + 1;
                let in_range = available
                    .iter()
                    .any(|n| &n.ssid == target_ssid && !n.is_connected);
                let on_cooldown = cooldowns
                    .get(target_ssid)
                    .is_some_and(|t| t.elapsed() < cooldown_duration);

                if !in_range || on_cooldown {
                    continue;
                }

                push_failover_event(
                    &failover_state,
                    LogLevel::Connecting,
                    format!("Connecting to #{rank} '{target_ssid}'..."),
                );

                match try_connect_to_wifi(target_ssid) {
                    Ok(()) => {
                        last_attempted = Some(target_ssid.clone());
                        waiting_verification = true;
                        started_switch = true;
                        std::thread::sleep(Duration::from_secs(8));
                        break;
                    }
                    Err(err_code) => {
                        cooldowns.insert(target_ssid.clone(), Instant::now());
                        let reason = describe_wlan_error(err_code);
                        push_failover_event(
                            &failover_state,
                            LogLevel::Error,
                            format!(
                                "Failed to connect to #{rank} '{target_ssid}' ({reason}) — moving to next Wi-Fi in queue..."
                            ),
                        );
                    }
                }
            }

            if !started_switch {
                push_failover_event(
                    &failover_state,
                    LogLevel::Error,
                    "No backup whitelisted Wi-Fi available in range (or all are cooling down).",
                );
            }
        }
    });
}
