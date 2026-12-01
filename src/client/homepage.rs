use eframe::{egui::{self, Color32}, wgpu::PolygonMode::Fill};



// define a struct to hold the state of the app
#[derive(Default)]
pub struct HomePageProperties {
    pub title: String, // this is in string format
    pub description: String, // this is in string format
}


// we use impl to implement methods for the homepage struct
// this can be used to define the ui of the homepage

impl HomePageProperties {
    pub fn home_page_ui(&mut self , ui: &mut egui::Ui){
    
    let figtree = egui::FontFamily::Name("Figtree".into());
    let mut items: Vec<String> = Vec::new();

    items.push("Hello World".to_string());
    items.push("Goodbye World".to_string());
    

    // instantiate 
    let homepagedata = HomePageProperties {
        title : "Welcome to the Home Page".to_string(),
        description : "This is the home page of the application. Here you can find various features and information about the app.".to_string(),
    };

    ui.vertical_centered(|ui|{
        ui.add_space(10.0);
        ui.heading(egui::RichText::new("Net-Latch Desktop").family(figtree.clone()).color(egui::Color32::BLACK));
    });
    

    ui.add_space(20.0);

    ui.vertical_centered(|ui| {
    ui.label(egui::RichText::new(homepagedata.title.clone()).family(figtree.clone()).color(egui::Color32::BLACK)); // make a deep copy of the title string and pass it to the header function
    });


    ui.vertical_centered( |ui| {
    ui.label(egui::RichText::new(homepagedata.description.clone()).family(figtree.clone()).color(egui::Color32::BLACK)); // make a deep copy of the description string and pass it to the label function
    });

    ui.add_space(10.0);

    ui.vertical_centered(|ui| {
    if ui.button("Click me").clicked() {
        println!("button is clicked")
    }
    });

   ui.vertical_centered(|ui | {
    // pass the reference of item rather than item variable itself
    for item in &items {
        if ui.button(egui::RichText::new(item).family(figtree.clone()).color(egui::Color32::WHITE)).clicked(){
            println!("{item} is clicked!");
            
        };
    }
   });
    
    

}
}
