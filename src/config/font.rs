use eframe::egui::{FontData, FontDefinitions, FontFamily};

// global font setting for the whole application


pub fn configure_font(ctx: &egui::Context){
    let mut default_fonts = FontDefinitions::default();

    default_fonts.font_data.insert("my font".to_owned(),
    std::sync::Arc::new(
        FontData::from_static(include_bytes!("../public/Figtree-Regular.ttf"))
    )
    );

    default_fonts.families.insert(
        FontFamily::Name("Figtree".into()),
        vec!["header_font".to_owned()],
    );


    ctx.set_fonts(fonts);
}