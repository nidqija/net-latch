use eframe::egui;


#[derive(Default, PartialEq, Clone , Copy , Debug)]

// enumerate list of pages for routing
pub enum Page {
    #[default]
    Home,
    WifiWhitelistPage,
}


// navbar component to render different pages
pub fn render_navbar(ui: &mut egui::Ui, current_page: &mut Page){
    ui.horizontal(|ui| {
        ui.add_space(20.0);
        ui.selectable_value(current_page, Page::Home, "Home Page");
        ui.selectable_value(current_page, Page::WifiWhitelistPage, "Whitelist Page");
    });
}