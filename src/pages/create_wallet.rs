use crate::styles::colors;
use crate::{TemplateApp, state::home_page_state::Toggles};
use egui::RichText;

pub fn render_create_wallet_page(app: &mut TemplateApp, ctx: &egui::Context) {
    egui::CentralPanel::default().show(ctx, |ui| {
        ui.heading("This is a test app for all things me.");

        ui.vertical_centered(|ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(
                    &mut app.home_page_state.toggle,
                    Toggles::Basic,
                    RichText::new(Toggles::Basic.as_str())
                        .size(45.0)
                        .underline(),
                );
                ui.selectable_value(
                    &mut app.home_page_state.toggle,
                    Toggles::Advanced,
                    RichText::new(Toggles::Advanced.as_str())
                        .size(45.0)
                        .underline(),
                );
            })
        });

        ui.label(format!("Current mode: {:?}", app.home_page_state.toggle));

        let home_page_button = ui.button(
            RichText::new("Home Page")
                .size(30.0)
                .color(colors::BLUE_200),
        );

        if home_page_button.clicked() {
            app.page = crate::app::Page::Home;
        };
    });
}
