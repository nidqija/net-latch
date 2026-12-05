use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Margin, RichText, Stroke, Vec2};


#[derive(Default)]


pub struct WifiPageProperties{
    pub name: String,
    pub description: String,

}


impl WifiPageProperties{
pub fn wifi_page(&mut self, ui: &mut egui::Ui ){
    ui.heading("Hello this is the wifi page");
    
}
}
