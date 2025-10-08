use std::path::PathBuf;

use crate::TemplateApp;
use crate::app::Page;
use crate::styles::colors;
use crate::types::wallet_import::WalletImport;
use serde_json;

use egui::{Align, Button, Color32, Layout, RichText, vec2};
use egui_toast::{Toast, ToastKind, ToastOptions, ToastStyle};
use rfd;

pub fn render_home_page(app: &mut TemplateApp, ctx: &egui::Context) {
    egui::CentralPanel::default().show(ctx, |ui| {
        // The central panel the region left after adding TopPanel's and SidePanel's

        // Show toasts on this frame
        app.toasts.show(ctx);
        let available_width = ui.available_width();

        ui.add_space(50.0);
        ui.horizontal(|ui| {
            ui.add_space(available_width / 2.6);

            ui.label(
                RichText::new("Live Wallet")
                    .size(50.0)
                    .color(colors::BLUE_400),
            );

            ui.add_space(available_width / 3.0);
        });

        let side_padding = ui.available_width() * 0.1;

        ui.add_space(ui.available_height() / 6.0);
        ui.horizontal(|ui| {
            let total_button_width = ui.available_width() * 0.7;
            let each_button_width = total_button_width / 3.0;
            let each_button_height = each_button_width;

            ui.add_space(side_padding * 1.4);

            // Button 1: Import Wallet
            let import_wallet_button = ui.add(create_wallet_option_button(
                each_button_width,
                each_button_height,
                "Import wallet",
                colors::BLUE_400,
            ));
            if import_wallet_button.clicked() {
                println!("Import wallet button clicked");
                // open import file dialog
                let path_buf = rfd::FileDialog::new()
                    .add_filter("JSON", &["json"])
                    .set_title("Import wallet")
                    .pick_file();

                handle_import_wallet_file(path_buf, app);
            }

            // Button 2: Create Wallet
            let create_wallet_button = ui.add(create_wallet_option_button(
                each_button_width,
                each_button_height,
                "Enter wallet",
                colors::GREEN_400,
            ));
            if create_wallet_button.clicked() {
                println!("Enter wallet button clicked");
                app.page = Page::CreateWallet;
            }

            // Button 3: Hardware Wallet
            let hardware_wallet_button = ui.add(create_wallet_option_button(
                each_button_width,
                each_button_height,
                "Hardware wallet",
                colors::BLUE_700,
            ));
            if hardware_wallet_button.clicked() {
                println!("Hardware wallet button clicked");
                // TODO open hardware wallet modal
            }
        });
    });
}

fn create_wallet_option_button(
    width: f32,
    height: f32,
    text: &'_ str,
    color: Color32,
) -> Button<'_> {
    let button_size = vec2(width, height);
    let background_color = Color32::WHITE;
    return Button::new(
        RichText::new(text)
            .size(20.0) // text size
            .color(color),
    )
    .min_size(button_size)
    .fill(background_color);
}

fn handle_import_wallet_file(path: Option<PathBuf>, app: &mut TemplateApp) {
    // open import file dialog
    let path = match path {
        Some(p) => p,
        None => {
            println!("No file selected");
            return;
        }
    };
    match std::fs::read_to_string(path) {
        Ok(json_content) => match serde_json::from_str::<WalletImport>(&json_content) {
            Ok(wallet) => {
                app.wallet = Some(wallet);
                app.page = Page::CreateWallet;
            }
            Err(e) => {
                println!("Failed to parse JSON: {}", e);
                app.toasts.add(Toast {
                    kind: ToastKind::Error,
                    text: format!("Failed to import wallet: {}\n\nPlease try again", e).into(),
                    options: ToastOptions::default().duration_in_seconds(50.0),
                    style: ToastStyle::default(),
                });
            }
        },
        Err(e) => {
            println!("Failed to read file: {}", e);
            app.toasts.add(Toast {
                kind: ToastKind::Error,
                text: format!("Failed to read file : {} /n/nPlease try again", e).into(),
                options: ToastOptions::default().duration_in_seconds(50.0),
                style: ToastStyle::default(),
            });
        }
    }
}
