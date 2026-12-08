use crate::server::home::{WifiNetwork, get_available_wifi};
use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Margin, RichText, Stroke, Vec2};
use egui_phosphor_icons::{icons};

use crate::server::home;

// define a struct to hold the state of the app
#[derive(Default)]
pub struct HomePageProperties {
    pub title: String,              // this is in string format
    pub description: String,        // this is in string format
    pub networks: Vec<WifiNetwork>, // this is for fetching a list of wifi and store them in vector form
}

impl HomePageProperties {
    pub fn home_page_ui(&mut self, ui: &mut egui::Ui, whitelist: &mut Vec<String>) {
        let figtree = FontFamily::Name("Figtree".into());

        // Initialize state and fetch Wi-Fi list once on startup instead of every frame
        if self.title.is_empty() {
            self.title = "Net-Latch".to_string();
            self.description =
                "Instant Wi-Fi switcher and active connection monitor.".to_string();
            self.networks = get_available_wifi();
        }

        // Theme palette (clean light slate + emerald status accents)
        let text_primary = Color32::from_rgb(15, 23, 42);
        let text_muted = Color32::from_rgb(100, 116, 139);
        let surface_card = Color32::from_rgb(248, 250, 252);
        let border_subtle = Color32::from_rgb(226, 232, 240);
        let connected_bg = Color32::from_rgb(240, 253, 244);
        let connected_border = Color32::from_rgb(134, 239, 172);
        let connected_text = Color32::from_rgb(22, 163, 74);
        let accent_blue = Color32::from_rgb(37, 99, 235);

        // Apply override widget visuals so interactive buttons look crisp on a light background
        ui.style_mut().visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(30, 41, 59);
        ui.style_mut().visuals.widgets.active.weak_bg_fill = Color32::from_rgb(51, 65, 85);

        let connected_ssid = self
            .networks
            .iter()
            .find(|n| n.is_connected)
            .map(|n| n.ssid.clone());

        egui::Frame::NONE
            .inner_margin(Margin::symmetric(32, 24))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());

                // 1. Top Header Bar (Title + Live Connection Pill)
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(&self.title)
                                .font(FontId::new(24.0, figtree.clone()))
                                .color(text_primary),
                        );
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(&self.description)
                                .font(FontId::new(13.5, figtree.clone()))
                                .color(text_muted),
                        );
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (pill_bg, pill_border, pill_fg, status_label) = match &connected_ssid {
                            Some(ssid) => (
                                connected_bg,
                                connected_border,
                                connected_text,
                                format!("Connected: {ssid}"),
                            ),
                            None => (
                                surface_card,
                                border_subtle,
                                text_muted,
                                "Not Connected".to_string(),
                            ),
                        };

                        egui::Frame::NONE
                            .fill(pill_bg)
                            .stroke(Stroke::new(1.0, pill_border))
                            .corner_radius(CornerRadius::same(99))
                            .inner_margin(Margin::symmetric(12, 6))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let (dot_rect, _) =
                                        ui.allocate_exact_size(Vec2::splat(8.0), egui::Sense::hover());
                                    ui.painter().circle_filled(dot_rect.center(), 4.0, pill_fg);
                                    ui.label(
                                        RichText::new(status_label)
                                            .font(FontId::new(12.5, figtree.clone()))
                                            .color(pill_fg),
                                    );
                                });
                            });
                    });
                });

                ui.add_space(18.0);

                // Subtle divider line
                let ( sep_rect, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 1.0),
                    egui::Sense::hover(),
                );
                ui.painter().rect_filled(sep_rect, 0.0, border_subtle);

                ui.add_space(16.0);

                // 2. Toolbar Row (Section Heading + Count Badge + Refresh Button)
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Available Networks")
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
                                RichText::new(format!("{}", self.networks.len()))
                                    .font(FontId::new(12.0, figtree.clone()))
                                    .color(text_muted),
                            );
                        });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let refresh_btn = egui::Button::new(
                            RichText::new("Refresh Wi-Fi")
                                .font(FontId::new(13.0, figtree.clone()))
                                .color(Color32::WHITE),
                        )
                        .fill(text_primary)
                        .corner_radius(CornerRadius::same(8))
                        .min_size(Vec2::new(112.0, 32.0));

                        if ui.add(refresh_btn).clicked() {
                            self.networks = get_available_wifi();
                            println!("Refresh network clicked!");
                        }
                    });
                });

                ui.add_space(12.0);

                // 3. Scrollable Wi-Fi Network Cards
                if self.networks.is_empty() {
                    egui::Frame::NONE
                        .fill(surface_card)
                        .stroke(Stroke::new(1.0, border_subtle))
                        .corner_radius(CornerRadius::same(12))
                        .inner_margin(Margin::symmetric(24, 36))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new("No Wi-Fi networks detected")
                                        .font(FontId::new(15.0, figtree.clone()))
                                        .color(text_primary),
                                );
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(
                                        "Make sure Wi-Fi and Windows Location Services are enabled, then click Refresh Wi-Fi.",
                                    )
                                    .font(FontId::new(13.0, figtree.clone()))
                                    .color(text_muted),
                                );
                            });
                        });
                } else {
                    let max_list_width = ui.available_width();

                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            // Reserve space when scrollbar appears so cards never overflow horizontally
                            let row_width = ui.available_width().min(max_list_width);
                            ui.set_max_width(row_width);

                            for net in &self.networks {
                                let (card_bg, card_border) = if net.is_connected {
                                    (connected_bg, connected_border)
                                } else {
                                    (surface_card, border_subtle)
                                };

                                egui::Frame::NONE
                                    .fill(card_bg)
                                    .stroke(Stroke::new(1.0, card_border))
                                    .corner_radius(CornerRadius::same(10))
                                    .inner_margin(Margin::symmetric(16, 12))
                                    .show(ui, |ui| {
                                        // Subtract left+right inner_margin (16 * 2 = 32) from row_width
                                        let inner_width = (row_width - 32.0).max(0.0);
                                        ui.set_width(inner_width);
                                        ui.set_max_width(inner_width);

                                        // accessor to get network ssid value
                                        ui.push_id(&net.ssid, |ui| {
                                            ui.horizontal(|ui| {
                                                // Custom 4-bar signal strength icon
                                                draw_signal_bars(
                                                    ui,
                                                    net.signal_quality,
                                                    net.is_connected,
                                                );
                                                ui.add_space(6.0);

                                                // SSID + optional Active badge
                                                ui.label(
                                                    RichText::new(&net.ssid)
                                                        .font(FontId::new(15.0, figtree.clone()))
                                                        .color(text_primary),
                                                );

                                                if net.is_connected {
                                                    egui::Frame::NONE
                                                        .fill(Color32::from_rgb(220, 252, 231))
                                                        .corner_radius(CornerRadius::same(6))
                                                        .inner_margin(Margin::symmetric(8, 2))
                                                        .show(ui, |ui| {
                                                            ui.label(
                                                                RichText::new("Active")
                                                                    .font(FontId::new(
                                                                        11.5,
                                                                        figtree.clone(),
                                                                    ))
                                                                    .color(connected_text),
                                                            );
                                                        });
                                                }

                                                // Right side (laid out right -> left: Gear, Connect/Connected, Signal %)
                                                ui.with_layout(
                                                    egui::Layout::right_to_left(
                                                        egui::Align::Center,
                                                    ),
                                                    |ui| {
                                                        let gear_btn = egui::Button::new(
                                                            RichText::new(icons::GEAR.as_str())
                                                                .font(FontId::new(
                                                                    15.0,
                                                                    figtree.clone(),
                                                                ))
                                                                .color(text_muted),
                                                        )
                                                        .fill(Color32::WHITE)
                                                        .stroke(Stroke::new(1.0, border_subtle))
                                                        .corner_radius(CornerRadius::same(6))
                                                        .min_size(Vec2::splat(28.0));

                                                        let gear_responses = ui.add(gear_btn);
                                                        crate::config::options::manage_whitelist(
                                                            &gear_responses,
                                                            &net.ssid,
                                                            whitelist,
                                                        );

                                                        ui.add_space(6.0);

                                                        if net.is_connected {
                                                            ui.add_space(4.0);
                                                            ui.label(
                                                                RichText::new("Connected")
                                                                    .font(FontId::new(
                                                                        12.5,
                                                                        figtree.clone(),
                                                                    ))
                                                                    .color(connected_text),
                                                            );
                                                        } else {
                                                            let connect_btn = egui::Button::new(
                                                                RichText::new("Connect")
                                                                    .font(FontId::new(
                                                                        12.5,
                                                                        figtree.clone(),
                                                                    ))
                                                                    .color(Color32::WHITE),
                                                            )
                                                            .fill(accent_blue)
                                                            .corner_radius(CornerRadius::same(6))
                                                            .min_size(Vec2::new(76.0, 28.0));

                                                            if ui.add(connect_btn).clicked() {
                                                                println!(
                                                                    "Connect clicked for {}",
                                                                    net.ssid
                                                                );
                                                            }
                                                        }

                                                        ui.add_space(8.0);
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "{}%",
                                                                net.signal_quality
                                                            ))
                                                            .font(FontId::new(
                                                                12.5,
                                                                figtree.clone(),
                                                            ))
                                                            .color(text_muted),
                                                        );
                                                    },
                                                );
                                            });
                                        });
                                    });

                                ui.add_space(8.0);
                            }
                        });
                }
            });
    }
}

/// Draws a crisp 4-bar Wi-Fi signal strength indicator using vector rectangles.
fn draw_signal_bars(ui: &mut egui::Ui, quality: u32, is_connected: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(20.0, 16.0), egui::Sense::hover());
    let painter = ui.painter();

    let active_color = if is_connected {
        Color32::from_rgb(22, 163, 74)
    } else if quality >= 50 {
        Color32::from_rgb(37, 99, 235)
    } else {
        Color32::from_rgb(217, 119, 6)
    };
    let inactive_color = Color32::from_rgb(203, 213, 225);

    let thresholds = [1, 35, 65, 85];
    let bar_width = 3.5;
    let gap = 2.0;

    for (i, &threshold) in thresholds.iter().enumerate() {
        let height = 4.0 + (i as f32) * 3.5;
        let x = rect.left() + (i as f32) * (bar_width + gap);
        let y = rect.bottom() - height;

        let bar_rect = egui::Rect::from_min_size(egui::pos2(x, y), Vec2::new(bar_width, height));
        let color = if quality >= threshold {
            active_color
        } else {
            inactive_color
        };

        painter.rect_filled(bar_rect, CornerRadius::same(1), color);
    }
}

