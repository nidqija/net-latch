use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Frame, Margin, Modal, Popup,
    RichText, Sense, Stroke, Vec2,
};
use egui_phosphor_icons::icons;

use crate::config::whitelist;
use crate::server::wifi::{
    LogEntry, LogLevel, SharedFailoverState, new_failover_state, push_failover_event,
};

pub struct NetworkProperties {
    pub auto_failover: Arc<AtomicBool>,
    pub failover_state: SharedFailoverState,
    pub show_fail_logs_modal: bool,
}

impl Default for NetworkProperties {
    fn default() -> Self {
        Self {
            auto_failover: Arc::new(AtomicBool::new(false)),
            failover_state: new_failover_state(),
            show_fail_logs_modal: false,
        }
    }
}

enum WhitelistAction {
    MoveUp(usize),
    MoveDown(usize),
    Remove(usize),
}

impl NetworkProperties {
    pub fn wifi_page(&mut self, ui: &mut egui::Ui, whitelist: &mut Vec<String>) {
        let figtree = FontFamily::Name("Figtree".into());

        // Theme palette matching homepage.rs & route.rs
        let text_primary = Color32::from_rgb(15, 23, 42);
        let text_muted = Color32::from_rgb(100, 116, 139);
        let surface_card = Color32::from_rgb(248, 250, 252);
        let border_subtle = Color32::from_rgb(226, 232, 240);
        let primary_badge_bg = Color32::from_rgb(239, 246, 255);
        let primary_badge_border = Color32::from_rgb(191, 219, 254);
        let accent_blue = Color32::from_rgb(37, 99, 235);
        let active_bg = Color32::from_rgb(240, 253, 244);
        let active_border = Color32::from_rgb(134, 239, 172);
        let active_green = Color32::from_rgb(22, 163, 74);
        let warn_bg = Color32::from_rgb(255, 251, 235);
        let warn_border = Color32::from_rgb(253, 230, 138);
        let warn_amber = Color32::from_rgb(217, 119, 6);
        let error_bg = Color32::from_rgb(254, 242, 242);
        let error_border = Color32::from_rgb(254, 202, 202);
        let danger_red = Color32::from_rgb(220, 38, 38);

        // Keep light button hover visuals soft instead of dark gray
        ui.style_mut().visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(241, 245, 249);
        ui.style_mut().visuals.widgets.active.weak_bg_fill = Color32::from_rgb(226, 232, 240);

        // Snapshot shared notifier + logs without holding the mutex across UI layout
        let (banner_level, banner_msg, logs_snapshot): (LogLevel, String, Vec<LogEntry>) =
            if let Ok(guard) = self.failover_state.lock() {
                (
                    guard.banner_level,
                    guard.banner_message.clone(),
                    guard.logs.iter().cloned().collect(),
                )
            } else {
                (LogLevel::Idle, String::new(), Vec::new())
            };

        egui::Frame::NONE
            .inner_margin(Margin::symmetric(32, 20))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());

                // 1. Top Header Bar (Title + Auto-Switch Toggle + Hamburger Menu)
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("Failover Whitelist")
                                .font(FontId::new(24.0, figtree.clone()))
                                .color(text_primary),
                        );
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(
                                "Priority order for automatic Wi-Fi switching when a link drops.",
                            )
                            .font(FontId::new(13.5, figtree.clone()))
                            .color(text_muted),
                        );
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Hamburger menu icon button
                        let has_errors = logs_snapshot.iter().any(|e| e.level == LogLevel::Error);
                        let menu_btn = egui::Button::new(
                            RichText::new(icons::LIST.as_str())
                                .font(FontId::new(16.5, figtree.clone()))
                                .color(if has_errors { danger_red } else { text_primary }),
                        )
                        .fill(Color32::WHITE)
                        .stroke(Stroke::new(
                            1.0,
                            if has_errors {
                                error_border
                            } else {
                                border_subtle
                            },
                        ))
                        .corner_radius(CornerRadius::same(8))
                        .min_size(Vec2::splat(30.0));

                        let menu_resp = ui.add(menu_btn);

                        let popup_frame = Frame::NONE
                            .fill(Color32::WHITE)
                            .stroke(Stroke::new(1.0, border_subtle))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::same(6));

                        Popup::menu(&menu_resp)
                            .gap(4.0)
                            .width(175.0)
                            .frame(popup_frame)
                            .show(|ui| {
                                let menu_label = if logs_snapshot.is_empty() {
                                    format!("{}  View Fail Logs", icons::TERMINAL_WINDOW.as_str())
                                } else {
                                    format!(
                                        "{}  View Fail Logs ({})",
                                        icons::TERMINAL_WINDOW.as_str(),
                                        logs_snapshot.len()
                                    )
                                };

                                if ui
                                    .button(
                                        RichText::new(menu_label)
                                            .font(FontId::new(13.0, figtree.clone()))
                                            .color(text_primary),
                                    )
                                    .clicked()
                                {
                                    self.show_fail_logs_modal = true;
                                }
                            });

                        ui.add_space(6.0);

                        // Auto-Switch toggle pill
                        let is_on = self.auto_failover.load(Ordering::Relaxed);
                        let (pill_bg, pill_border, pill_fg, status_text) = if is_on {
                            (active_bg, active_border, active_green, "Auto-Switch: ON")
                        } else {
                            (surface_card, border_subtle, text_muted, "Auto-Switch: OFF")
                        };

                        let toggle_resp = egui::Frame::NONE
                            .fill(pill_bg)
                            .stroke(Stroke::new(1.0, pill_border))
                            .corner_radius(CornerRadius::same(99))
                            .inner_margin(Margin::symmetric(12, 6))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let (dot_rect, _) =
                                        ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                                    ui.painter().circle_filled(dot_rect.center(), 4.0, pill_fg);
                                    ui.label(
                                        RichText::new(status_text)
                                            .font(FontId::new(12.5, figtree.clone()))
                                            .color(pill_fg),
                                    );
                                });
                            })
                            .response
                            .interact(Sense::click());

                        if toggle_resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        if toggle_resp.clicked() {
                            let next_state = !is_on;
                            self.auto_failover.store(next_state, Ordering::Relaxed);
                            if next_state {
                                push_failover_event(
                                    &self.failover_state,
                                    LogLevel::Info,
                                    "Auto-Switch enabled — monitoring TCP heartbeat every 3s.",
                                );
                            } else {
                                push_failover_event(
                                    &self.failover_state,
                                    LogLevel::Info,
                                    "Auto-Switch paused by user.",
                                );
                            }
                        }
                    });
                });

                ui.add_space(12.0);

                // 2. Compact 1-Line Live Notifier Banner
                let (notif_bg, notif_border, notif_fg, notif_icon) = match banner_level {
                    LogLevel::Idle => (
                        surface_card,
                        border_subtle,
                        text_muted,
                        icons::INFO.as_str(),
                    ),
                    LogLevel::Info => (
                        primary_badge_bg,
                        primary_badge_border,
                        accent_blue,
                        icons::PULSE.as_str(),
                    ),
                    LogLevel::Connecting => (
                        primary_badge_bg,
                        primary_badge_border,
                        accent_blue,
                        icons::ARROWS_CLOCKWISE.as_str(),
                    ),
                    LogLevel::Warning => (
                        warn_bg,
                        warn_border,
                        warn_amber,
                        icons::WARNING.as_str(),
                    ),
                    LogLevel::Success => (
                        active_bg,
                        active_border,
                        active_green,
                        icons::CHECK_CIRCLE.as_str(),
                    ),
                    LogLevel::Error => (
                        error_bg,
                        error_border,
                        danger_red,
                        icons::WARNING_CIRCLE.as_str(),
                    ),
                };

                egui::Frame::NONE
                    .fill(notif_bg)
                    .stroke(Stroke::new(1.0, notif_border))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(notif_icon)
                                    .font(FontId::new(15.0, figtree.clone()))
                                    .color(notif_fg),
                            );
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new(&banner_msg)
                                    .font(FontId::new(12.5, figtree.clone()))
                                    .color(notif_fg),
                            );
                        });
                    });

                ui.add_space(14.0);

                // 3. Priority Queue Toolbar Row
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Priority Queue")
                            .font(FontId::new(15.5, figtree.clone()))
                            .color(text_primary),
                    );

                    egui::Frame::NONE
                        .fill(surface_card)
                        .stroke(Stroke::new(1.0, border_subtle))
                        .corner_radius(CornerRadius::same(99))
                        .inner_margin(Margin::symmetric(8, 2))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(format!("{}", whitelist.len()))
                                    .font(FontId::new(12.0, figtree.clone()))
                                    .color(text_muted),
                            );
                        });

                    if !whitelist.is_empty() {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let clear_btn = egui::Button::new(
                                RichText::new(format!("{}  Clear All", icons::TRASH.as_str()))
                                    .font(FontId::new(12.5, figtree.clone()))
                                    .color(danger_red),
                            )
                            .fill(Color32::WHITE)
                            .stroke(Stroke::new(1.0, border_subtle))
                            .corner_radius(CornerRadius::same(8))
                            .min_size(Vec2::new(96.0, 30.0));

                            if ui.add(clear_btn).clicked() {
                                whitelist.clear();
                                whitelist::save_whitelist(whitelist);
                            }
                        });
                    }
                });

                ui.add_space(10.0);

                // 4. Full-Height Scrollable Priority Cards
                if whitelist.is_empty() {
                    egui::Frame::NONE
                        .fill(surface_card)
                        .stroke(Stroke::new(1.0, border_subtle))
                        .corner_radius(CornerRadius::same(12))
                        .inner_margin(Margin::symmetric(24, 38))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new(icons::SHIELD_CHECK.as_str())
                                        .font(FontId::new(28.0, figtree.clone()))
                                        .color(text_muted),
                                );
                                ui.add_space(8.0);
                                ui.label(
                                    RichText::new("Your failover whitelist is empty")
                                        .font(FontId::new(15.5, figtree.clone()))
                                        .color(text_primary),
                                );
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(
                                        "Open the Networks tab and click the gear icon on trusted Wi-Fi networks to build your failover queue.",
                                    )
                                    .font(FontId::new(13.0, figtree.clone()))
                                    .color(text_muted),
                                );
                            });
                        });
                } else {
                    let max_list_width = ui.available_width();
                    let total = whitelist.len();
                    let mut pending_action: Option<WhitelistAction> = None;

                    egui::ScrollArea::vertical()
                        .id_salt("whitelist_priority_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let row_width = ui.available_width().min(max_list_width);
                            ui.set_max_width(row_width);

                            for (idx, ssid) in whitelist.iter().enumerate() {
                                let is_primary = idx == 0;
                                let (card_bg, card_border) = if is_primary {
                                    (primary_badge_bg, primary_badge_border)
                                } else {
                                    (surface_card, border_subtle)
                                };

                                egui::Frame::NONE
                                    .fill(card_bg)
                                    .stroke(Stroke::new(1.0, card_border))
                                    .corner_radius(CornerRadius::same(10))
                                    .inner_margin(Margin::symmetric(16, 12))
                                    .show(ui, |ui| {
                                        let inner_width = (row_width - 32.0).max(0.0);
                                        ui.set_width(inner_width);
                                        ui.set_max_width(inner_width);

                                        ui.push_id(ssid, |ui| {
                                            ui.horizontal(|ui| {
                                                let (rank_bg, rank_fg) = if is_primary {
                                                    (accent_blue, Color32::WHITE)
                                                } else {
                                                    (
                                                        Color32::from_rgb(226, 232, 240),
                                                        Color32::from_rgb(71, 85, 105),
                                                    )
                                                };

                                                egui::Frame::NONE
                                                    .fill(rank_bg)
                                                    .corner_radius(CornerRadius::same(6))
                                                    .inner_margin(Margin::symmetric(8, 3))
                                                    .show(ui, |ui| {
                                                        ui.label(
                                                            RichText::new(format!("#{}", idx + 1))
                                                                .font(FontId::new(
                                                                    12.0,
                                                                    figtree.clone(),
                                                                ))
                                                                .color(rank_fg),
                                                        );
                                                    });

                                                ui.add_space(4.0);

                                                ui.label(
                                                    RichText::new(icons::WIFI_HIGH.as_str())
                                                        .font(FontId::new(
                                                            15.5,
                                                            figtree.clone(),
                                                        ))
                                                        .color(if is_primary {
                                                            accent_blue
                                                        } else {
                                                            text_muted
                                                        }),
                                                );

                                                ui.label(
                                                    RichText::new(ssid)
                                                        .font(FontId::new(15.0, figtree.clone()))
                                                        .color(text_primary),
                                                );

                                                let (role_label, role_bg, role_fg) = match idx {
                                                    0 => (
                                                        "Primary",
                                                        Color32::from_rgb(219, 234, 254),
                                                        accent_blue,
                                                    ),
                                                    1 => (
                                                        "Backup",
                                                        Color32::from_rgb(219, 234, 254).gamma_multiply(0.0),
                                                        text_muted,
                                                    ),
                                                    _ => (
                                                        "Fallback",
                                                        Color32::from_rgb(241, 245, 249),
                                                        text_muted,
                                                    ),
                                                };

                                                egui::Frame::NONE
                                                    .fill(if idx == 1 {
                                                        Color32::from_rgb(241, 245, 249)
                                                    } else {
                                                        role_bg
                                                    })
                                                    .corner_radius(CornerRadius::same(6))
                                                    .inner_margin(Margin::symmetric(8, 2))
                                                    .show(ui, |ui| {
                                                        ui.label(
                                                            RichText::new(role_label)
                                                                .font(FontId::new(
                                                                    11.5,
                                                                    figtree.clone(),
                                                                ))
                                                                .color(role_fg),
                                                        );
                                                    });

                                                ui.with_layout(
                                                    egui::Layout::right_to_left(
                                                        egui::Align::Center,
                                                    ),
                                                    |ui| {
                                                        let del_btn = egui::Button::new(
                                                            RichText::new(icons::TRASH.as_str())
                                                                .font(FontId::new(
                                                                    14.0,
                                                                    figtree.clone(),
                                                                ))
                                                                .color(danger_red),
                                                        )
                                                        .fill(Color32::WHITE)
                                                        .stroke(Stroke::new(1.0, border_subtle))
                                                        .corner_radius(CornerRadius::same(6))
                                                        .min_size(Vec2::splat(28.0));

                                                        if ui.add(del_btn).clicked() {
                                                            pending_action =
                                                                Some(WhitelistAction::Remove(idx));
                                                        }

                                                        ui.add_space(4.0);

                                                        let can_down = idx + 1 < total;
                                                        let down_btn = egui::Button::new(
                                                            RichText::new(
                                                                icons::CARET_DOWN.as_str(),
                                                            )
                                                            .font(FontId::new(
                                                                14.0,
                                                                figtree.clone(),
                                                            ))
                                                            .color(if can_down {
                                                                text_primary
                                                            } else {
                                                                Color32::from_rgb(203, 213, 225)
                                                            }),
                                                        )
                                                        .fill(Color32::WHITE)
                                                        .stroke(Stroke::new(1.0, border_subtle))
                                                        .corner_radius(CornerRadius::same(6))
                                                        .min_size(Vec2::splat(28.0));

                                                        if ui
                                                            .add_enabled(can_down, down_btn)
                                                            .clicked()
                                                        {
                                                            pending_action = Some(
                                                                WhitelistAction::MoveDown(idx),
                                                            );
                                                        }

                                                        let can_up = idx > 0;
                                                        let up_btn = egui::Button::new(
                                                            RichText::new(icons::CARET_UP.as_str())
                                                                .font(FontId::new(
                                                                    14.0,
                                                                    figtree.clone(),
                                                                ))
                                                                .color(if can_up {
                                                                    text_primary
                                                                } else {
                                                                    Color32::from_rgb(
                                                                        203, 213, 225,
                                                                    )
                                                                }),
                                                        )
                                                        .fill(Color32::WHITE)
                                                        .stroke(Stroke::new(1.0, border_subtle))
                                                        .corner_radius(CornerRadius::same(6))
                                                        .min_size(Vec2::splat(28.0));

                                                        if ui.add_enabled(can_up, up_btn).clicked()
                                                        {
                                                            pending_action =
                                                                Some(WhitelistAction::MoveUp(idx));
                                                        }
                                                    },
                                                );
                                            });
                                        });
                                    });

                                ui.add_space(8.0);
                            }
                        });

                    if let Some(action) = pending_action {
                        match action {
                            WhitelistAction::MoveUp(i) if i > 0 => {
                                whitelist.swap(i, i - 1);
                            }
                            WhitelistAction::MoveDown(i) if i + 1 < whitelist.len() => {
                                whitelist.swap(i, i + 1);
                            }
                            WhitelistAction::Remove(i) if i < whitelist.len() => {
                                whitelist.remove(i);
                            }
                            _ => {}
                        }
                        whitelist::save_whitelist(whitelist);
                    }
                }
            });

        // 5. Failover Logs Modal (opened via Hamburger -> "View Fail Logs")
        if self.show_fail_logs_modal {
            let modal_frame = Frame::NONE
                .fill(Color32::WHITE)
                .stroke(Stroke::new(1.0, border_subtle))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::symmetric(20, 18));

            let mut close_clicked = false;

            let modal_id = ui.make_persistent_id("fail_logs_modal");
            let modal_resp = Modal::new(modal_id)
                .backdrop_color(Color32::from_black_alpha(70))
                .frame(modal_frame)
                .show(ui.ctx(), |ui| {
                    ui.set_width(540.0);

                    // Modal Header
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(icons::TERMINAL_WINDOW.as_str())
                                .font(FontId::new(17.0, figtree.clone()))
                                .color(text_primary),
                        );
                        ui.label(
                            RichText::new("Failover Logs")
                                .font(FontId::new(16.5, figtree.clone()))
                                .color(text_primary),
                        );

                        egui::Frame::NONE
                            .fill(surface_card)
                            .stroke(Stroke::new(1.0, border_subtle))
                            .corner_radius(CornerRadius::same(99))
                            .inner_margin(Margin::symmetric(8, 2))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(format!("{}", logs_snapshot.len()))
                                        .font(FontId::new(11.5, figtree.clone()))
                                        .color(text_muted),
                                );
                            });

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let close_btn = egui::Button::new(
                                RichText::new(icons::X.as_str())
                                    .font(FontId::new(14.0, figtree.clone()))
                                    .color(text_muted),
                            )
                            .fill(Color32::WHITE)
                            .stroke(Stroke::new(1.0, border_subtle))
                            .corner_radius(CornerRadius::same(6))
                            .min_size(Vec2::splat(26.0));

                            if ui.add(close_btn).clicked() {
                                close_clicked = true;
                            }

                            if !logs_snapshot.is_empty() {
                                ui.add_space(6.0);
                                let clear_logs_btn = egui::Button::new(
                                    RichText::new(format!("{}  Clear", icons::BROOM.as_str()))
                                        .font(FontId::new(12.0, figtree.clone()))
                                        .color(text_muted),
                                )
                                .fill(Color32::WHITE)
                                .stroke(Stroke::new(1.0, border_subtle))
                                .corner_radius(CornerRadius::same(6))
                                .min_size(Vec2::new(68.0, 26.0));

                                if ui.add(clear_logs_btn).clicked() {
                                    if let Ok(mut guard) = self.failover_state.lock() {
                                        guard.logs.clear();
                                    }
                                }
                            }
                        });
                    });

                    ui.add_space(10.0);

                    let (sep_rect, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), 1.0),
                        Sense::hover(),
                    );
                    ui.painter().rect_filled(sep_rect, 0.0, border_subtle);

                    ui.add_space(10.0);

                    egui::Frame::NONE
                        .fill(surface_card)
                        .stroke(Stroke::new(1.0, border_subtle))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(12, 10))
                        .show(ui, |ui| {
                            let box_width = ui.available_width();
                            ui.set_width(box_width);

                            if logs_snapshot.is_empty() {
                                ui.vertical_centered(|ui| {
                                    ui.add_space(24.0);
                                    ui.label(
                                        RichText::new("No failover logs recorded yet.")
                                            .font(FontId::new(13.5, figtree.clone()))
                                            .color(text_primary),
                                    );
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(
                                            "Connection checks, queue handoffs, and errors will appear here when Auto-Switch is ON.",
                                        )
                                        .font(FontId::new(12.0, figtree.clone()))
                                        .color(text_muted),
                                    );
                                    ui.add_space(24.0);
                                });
                            } else {
                                egui::ScrollArea::vertical()
                                    .id_salt("modal_failover_logs_scroll")
                                    .max_height(240.0)
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        ui.set_max_width(ui.available_width().min(box_width));

                                        for entry in &logs_snapshot {
                                            let (entry_icon, entry_color) = match entry.level {
                                                LogLevel::Idle | LogLevel::Info => {
                                                    (icons::INFO.as_str(), text_muted)
                                                }
                                                LogLevel::Connecting => {
                                                    (icons::ARROWS_CLOCKWISE.as_str(), accent_blue)
                                                }
                                                LogLevel::Warning => {
                                                    (icons::WARNING.as_str(), warn_amber)
                                                }
                                                LogLevel::Success => {
                                                    (icons::CHECK_CIRCLE.as_str(), active_green)
                                                }
                                                LogLevel::Error => {
                                                    (icons::WARNING_CIRCLE.as_str(), danger_red)
                                                }
                                            };

                                            ui.horizontal_wrapped(|ui| {
                                                ui.label(
                                                    RichText::new(format!("[{}]", entry.timestamp))
                                                        .font(FontId::new(11.5, figtree.clone()))
                                                        .color(text_muted),
                                                );
                                                ui.label(
                                                    RichText::new(entry_icon)
                                                        .font(FontId::new(12.5, figtree.clone()))
                                                        .color(entry_color),
                                                );
                                                ui.label(
                                                    RichText::new(&entry.message)
                                                        .font(FontId::new(12.5, figtree.clone()))
                                                        .color(if entry.level == LogLevel::Error {
                                                            danger_red
                                                        } else {
                                                            text_primary
                                                        }),
                                                );
                                            });
                                            ui.add_space(4.0);
                                        }
                                    });
                            }
                        });
                });

            if close_clicked || modal_resp.should_close() {
                self.show_fail_logs_modal = false;
            }
        }
    }
}
