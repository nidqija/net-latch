use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use crate::config::whitelist;
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Margin, RichText, Sense, Stroke,
    Vec2,
};
use egui_phosphor_icons::icons;

#[derive(Default)]
pub struct NetworkProperties {
    pub auto_failover: Arc<AtomicBool>,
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
        let danger_red = Color32::from_rgb(220, 38, 38);

        // Keep light button hover visuals soft instead of dark gray
        ui.style_mut().visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(241, 245, 249);
        ui.style_mut().visuals.widgets.active.weak_bg_fill = Color32::from_rgb(226, 232, 240);

        egui::Frame::NONE
            .inner_margin(Margin::symmetric(32, 24))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());

                // 1. Top Header Bar (Title + Auto-Failover Toggle Pill)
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

                        let is_on = self.auto_failover.load(Ordering::Relaxed);
                        let (pill_bg, pill_border, pill_fg, status_text) = if is_on {
                            (
                                active_bg,
                                active_border,
                                active_green,
                                "Auto-Switch: ON",
                            )
                        } else {
                            (
                                surface_card,
                                border_subtle,
                                text_muted,
                                "Auto-Switch: OFF",
                            )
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
                            self.auto_failover.store(!is_on, Ordering::Relaxed);
                        }
                    });
                });

                ui.add_space(18.0);

                // Subtle divider line
                let (sep_rect, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 1.0),
                    Sense::hover(),
                );
                ui.painter().rect_filled(sep_rect, 0.0, border_subtle);

                ui.add_space(16.0);

                // 2. Toolbar Row (Priority Queue Heading + Count Badge + Clear All)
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

                ui.add_space(12.0);

                // 3. Empty State or Scrollable Priority Cards
                if whitelist.is_empty() {
                    egui::Frame::NONE
                        .fill(surface_card)
                        .stroke(Stroke::new(1.0, border_subtle))
                        .corner_radius(CornerRadius::same(12))
                        .inner_margin(Margin::symmetric(24, 42))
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
                                                // Priority rank pill (#1, #2, #3...)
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

                                                // Role tag (Primary vs Backup)
                                                let (role_label, role_bg, role_fg) = match idx {
                                                    0 => (
                                                        "Primary",
                                                        Color32::from_rgb(219, 234, 254),
                                                        accent_blue,
                                                    ),
                                                    1 => (
                                                        "Backup",
                                                        Color32::from_rgb(241, 245, 249),
                                                        text_muted,
                                                    ),
                                                    _ => (
                                                        "Fallback",
                                                        Color32::from_rgb(241, 245, 249),
                                                        text_muted,
                                                    ),
                                                };

                                                egui::Frame::NONE
                                                    .fill(role_bg)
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

                                                // Right-side controls: Remove, Move Down, Move Up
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

                                                        // Move Down button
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

                                                        // Move Up button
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

                    // Apply reorder / delete mutation after iterating and persist to whitelist.toml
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
    }
}
