pub fn context() -> egui::Context {
    let ctx = egui::Context::default();
    let mut fonts = egui::FontDefinitions::empty();
    fonts.font_data.insert(
        "Lexend".into(),
        egui::FontData::from_static(include_bytes!("lexend.ttf")).into(),
    );
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        fonts.families.insert(family, vec!["Lexend".into()]);
    }
    ctx.set_fonts(fonts);
    ctx
}
