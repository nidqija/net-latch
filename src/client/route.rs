use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Margin, Sense, Stroke,
    Vec2,
};

// enumerate list of pages for routing
#[derive(Default, PartialEq, Clone, Copy, Debug)]
pub enum Page {
    #[default]
    Home,
    WifiWhitelistPage,
}

// navbar component to render different pages
pub fn render_navbar(ui: &mut egui::Ui, current_page: &mut Page) {
    let figtree = FontFamily::Name("Figtree".into());

    // Shared theme palette matching homepage.rs
    let text_primary = Color32::from_rgb(15, 23, 42);
    let text_muted = Color32::from_rgb(100, 116, 139);
    let track_bg = Color32::from_rgb(241, 245, 249);
    let border_subtle = Color32::from_rgb(226, 232, 240);

    egui::Frame::NONE
        .fill(Color32::WHITE)
        .inner_margin(Margin::symmetric(32, 14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());

            ui.horizontal(|ui| {
                // Segmented pill navigation container
                egui::Frame::NONE
                    .fill(track_bg)
                    .stroke(Stroke::new(1.0, border_subtle))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(4))
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;

                        nav_tab(
                            ui,
                            current_page,
                            Page::Home,
                            "Networks",
                            &figtree,
                            text_primary,
                            text_muted,
                        );
                        nav_tab(
                            ui,
                            current_page,
                            Page::WifiWhitelistPage,
                            "Whitelist",
                            &figtree,
                            text_primary,
                            text_muted,
                        );
                    });

                // Subtle right-aligned version badge for visual balance
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::Frame::NONE
                        .fill(Color32::from_rgb(248, 250, 252))
                        .stroke(Stroke::new(1.0, border_subtle))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(Margin::symmetric(8, 4))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new("v0.1.0")
                                    .font(FontId::new(11.5, figtree.clone()))
                                    .color(text_muted),
                            );
                        });
                });
            });
        });

    // Full-width bottom hairline divider separating navbar from page content
    let (sep_rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(sep_rect, 0.0, border_subtle);
}

/// Renders an individual pill tab inside the segmented navbar.
fn nav_tab(
    ui: &mut egui::Ui,
    current_page: &mut Page,
    target_page: Page,
    label: &str,
    font_family: &FontFamily,
    text_primary: Color32,
    text_muted: Color32,
) {
    let is_active = *current_page == target_page;
    let font_id = FontId::new(13.0, font_family.clone());

    // Measure label width so each tab sizes naturally with balanced padding
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font_id.clone(), text_primary);
    let tab_size = Vec2::new(galley.size().x + 28.0, 28.0);

    let (rect, response) = ui.allocate_exact_size(tab_size, Sense::click());

    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if response.clicked() {
        *current_page = target_page;
    }

    let (bg_color, fg_color) = if is_active {
        (text_primary, Color32::WHITE)
    } else if response.hovered() {
        (Color32::from_rgb(226, 232, 240), text_primary)
    } else {
        (Color32::TRANSPARENT, text_muted)
    };

    if bg_color != Color32::TRANSPARENT {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(7), bg_color);
    }

    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font_id,
        fg_color,
    );
}
