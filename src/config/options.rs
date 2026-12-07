use eframe::{egui::{
    self, Color32, CornerRadius, FontFamily, FontId, Frame, Margin, Popup, Response, RichText,
    Stroke,
}, wgpu::Color};

use egui_phosphor_icons::icons;
use crate::config::whitelist;



pub enum Options {
    ADD_WHITELIST,
    DELETE_WHITELIST
}

pub fn manage_whitelist(gear_response: &Response, ssid: &str, whitelist: &mut Vec<String>,) -> Option<Options>{
    let mut chosen = None;
    let is_whitelisted = whitelist.iter().any(|w| w==ssid);
    let figtree = FontFamily::Name("Figtree".into());

    let popup_frame = Frame::NONE
    .fill(Color32::WHITE)
    .stroke(Stroke::new(1.0, Color32::from_rgb(226, 232, 240)))
    .corner_radius(CornerRadius::same(8))
    .inner_margin(Margin::same(6));

    Popup::menu(gear_response)
        .gap(4.0)
        .width(180.0)
        .frame(popup_frame)
        .show(|ui| {
            if !is_whitelisted {
                 let label = format!("{}  Add to Whitelist", icons::PLUS_CIRCLE.as_str());

                 // if we click add to whitelist
                 // we will add the network ssid as string to the whitelist vector
                 // we will flag the chosen enum as ADD_WHITELIST
                 if ui.button(
                     RichText::new(label)
                            .font(FontId::new(13.0, figtree.clone()))
                            .color(Color32::from_rgb(15, 23, 42)),
            ).clicked(){
                whitelist.push(ssid.to_string());
                crate::config::whitelist::save_whitelist(whitelist);
                chosen=Some(Options::ADD_WHITELIST);
            }
            } else {

                 // if we click delete from whitelist
                 // we will remove the selected network ssid as string from the whitelist vector
                 // we will flag the chosen enum as DELETE_WHITELIST
                let label = format!("{}  Remove from Whitelist", icons::TRASH.as_str());

                if ui.button(
                    RichText::new(label)
                            .font(FontId::new(13.0, figtree))
                            .color(Color32::from_rgb(220, 38, 38)),
                ).clicked(){
                    whitelist.retain(|w| w!= ssid);
                    crate::config::whitelist::save_whitelist(whitelist);
                    chosen=Some(Options::DELETE_WHITELIST);
                }
            }
        });
    
    // we will return the chosen enum value back 
    chosen
}