mod client;
mod config;
mod server;

use client::homepage::HomePageProperties;
use client::route::{Page, render_navbar};
use client::wifipage::NetworkProperties;
use eframe::egui;

use crate::server::home::trigger_wifi_scan;




fn main() -> eframe::Result {

    // create a new wgpu setup
    // in this function , we are restricting our app to use the primary backend list of our gpu
    // the primary backend of our gpu will be the one that is most performant for our app
    // opengl is not supported in our system or it might be corrupted
    // therefore , we pivot our eframe library to find a whitelist of our driver gpu
    let mut wgpu_setup = 
    eframe::egui_wgpu::WgpuSetupCreateNew::without_display_handle();
    wgpu_setup.instance_descriptor.backends = eframe::wgpu::Backends::from_env().unwrap_or(eframe::wgpu::Backends::PRIMARY);
    

    std::thread::spawn(|| {
        loop {
            trigger_wifi_scan();
            std::thread::sleep(std::time::Duration::from_secs(30));
        }
    });

    let options = eframe::NativeOptions {
        
        viewport: egui::ViewportBuilder::default().with_inner_size([700.0 , 500.0]),
        wgpu_options: eframe::egui_wgpu::WgpuConfiguration{
            wgpu_setup: eframe::egui_wgpu::WgpuSetup::CreateNew(wgpu_setup),
            ..Default::default()
        },
        ..Default::default()
    };


    // start the auto switch value with a false default value during app boot
    let auto_switch = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let failover_state = server::wifi::new_failover_state();
    server::wifi::start_auto_failover(auto_switch.clone(), failover_state.clone());

    eframe::run_native(
        "My first rust app",
        options,
        Box::new(move |cc| {
            config::font::configure_font(&cc.egui_ctx);
            server::wifi::attach_egui_ctx(&failover_state, cc.egui_ctx.clone());

            // load the whitelist toml file on cold start
            let app = MyApp {
                whitelist: config::whitelist::load_whitelist(),
                wifipage: NetworkProperties {
                    auto_failover: auto_switch,
                    failover_state,
                    ..Default::default()
                },
                ..Default::default()
            };
            Ok(Box::new(app))
        }),
    )


}


#[derive(Default)]
struct MyApp {
    current_page: Page,
    whitelist: Vec<String>,
    homepage: HomePageProperties,
    wifipage: NetworkProperties,
}


// function to update the ui of the app during runtime
// this function is called every time the app is updated
impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Frame::NONE.fill(egui::Color32::WHITE).show (ui, |ui| {
            ui.set_min_size(egui::vec2(700.0, 500.0));

            // call the render navbar function on each app start
            render_navbar(ui, &mut self.current_page);
            
            // match on the current page to render the appropriate page , from enum to struct
            match self.current_page{
                Page::Home => self.homepage.home_page_ui(ui , &mut self.whitelist),
                Page::WifiWhitelistPage => self.wifipage.wifi_page(ui, &mut self.whitelist),
            }
        });
    }
}



