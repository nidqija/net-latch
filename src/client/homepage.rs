use eframe::egui;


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

    // instantiate 
    let homepagedata = HomePageProperties {
        title : "Welcome to the Home Page".to_string(),
        description : "This is the home page of the application. Here you can find various features and information about the app.".to_string(),
    };


    ui.heading("Hello World!");

    ui.heading(homepagedata.title.clone()); // make a deep copy of the title string and pass it to the header function

    ui.add_space(10.0);

    ui.label(homepagedata.description.clone()); // make a deep copy of the description string and pass it to the label function


}
}
