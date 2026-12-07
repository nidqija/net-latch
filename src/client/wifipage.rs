use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Margin, RichText, Stroke, Vec2};


use crate::config::whitelist;

#[derive(Default)]


pub struct NetworkProperties{

    pub wifi_name: String
}


impl NetworkProperties{
pub fn wifi_page(&mut self, ui: &mut egui::Ui ){
    ui.heading("Hello this is the wifi page");
    



    let whitelistdata = whitelist::load_whitelist();

    for ssid in &whitelistdata{
        
        ui.heading(format!("network: {}" , ssid));
        
    }



    


}
}
