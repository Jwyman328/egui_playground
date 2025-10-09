use std::path::PathBuf;

use crate::TemplateApp;
use crate::app::Page;
use crate::styles::colors;
use crate::types::wallet_import::WalletImport;
use serde_json;

use egui::{Button, Color32, Direction, Id, RichText};

pub fn render_playground(app: &mut TemplateApp, ctx: &egui::Context) {
    // egui::TopBottomPanel::top("first_top")
    //     .exact_height(200.0)
    //     .frame(egui::Frame {
    //         fill: colors::GRAY_100,
    //         ..egui::Frame::default()
    //     })
    //     .show(ctx, |ui| {
    //         ui.heading("this is the top pannel");
    //     });
    //
    // egui::TopBottomPanel::bottom("bottom_top")
    //     .exact_height(200.0)
    //     .frame(egui::Frame {
    //         fill: colors::GRAY_600,
    //         ..egui::Frame::default()
    //     })
    //     .show(ctx, |ui| {
    //         ui.heading("this is the bottom pannel");
    //     });
    // egui::SidePanel::left("side_panel")
    //     .min_width(300.0)
    //     .max_width(800.0)
    //     .resizable(false)
    //     .show_separator_line(false)
    //     .frame(egui::Frame {
    //         fill: colors::RED_50,
    //         stroke: egui::Stroke::new(1.0, colors::BLUE_300),
    //         ..Default::default()
    //     })
    //     .show(ctx, |ui| {
    //         if ui
    //             .button(RichText::new("Go to Home Page").background_color(Color32::LIGHT_RED))
    //             .clicked()
    //         {
    //             app.page = Page::Home;
    //         }
    //         if ui.button("Go to Create Wallet Page").clicked() {
    //             app.page = Page::Playground;
    //         }
    //     });
    // egui::SidePanel::left("side_panel_2")
    //     .min_width(50.0)
    //     .max_width(100.0)
    //     .resizable(true)
    //     .show(ctx, |ui| {
    //         ui.heading("second left panny");
    //         if ui.button("Go to Home Page").clicked() {
    //             app.page = Page::Home;
    //         }
    //     });
    //
    // egui::Area::new(Id::new("movable_area_2"))
    //     .movable(true) // <- Make sure this is set
    //     .default_pos(egui::pos2(300.0, 300.0))
    //     .show(ctx, |ui| {
    //         ui.label("This area is movable");
    //         ui.separator();
    //         if ui.button("Click me").clicked() {
    //             println!("Button inside movable area clicked");
    //         }
    //     });
    // egui::Area::new(Id::new("not_movable_area_2"))
    //     .movable(false) // <- Make sure this is set
    //     .fixed_pos(egui::pos2(400.0, 190.0))
    //     .show(ctx, |ui| {
    //         ui.label("This area is not movable");
    //         ui.separator();
    //         if ui.button("Click me").clicked() {
    //             println!("Button inside not movable area clicked");
    //         }
    //     });

    // egui::Area::new(Id::new("floating_area"))
    //     .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-10.0, 10.0)) // 10 pixels from the top-right corner
    //     .show(ctx, |ui| {
    //         ui.label("This area is anchored to the top-right corner");
    //         if ui.button("Click me").clicked() {
    //             println!("Button inside anchored area clicked");
    //         }
    //     });
    //
    // let is_window_not_closed_from_banner_id = Id::new("is_window_not_closed_from_banner");
    // let mut is_window_not_closed_from_banner = ctx.data(|d| {
    //     d.get_temp::<bool>(is_window_not_closed_from_banner_id)
    //         .unwrap_or(true)
    // });
    //
    // let is_window_closed_from_button_id = Id::new("is_window_closed_from_button");
    // let is_window_closed_from_button = ctx.data(|d| {
    //     d.get_temp::<bool>(is_window_closed_from_button_id)
    //         .unwrap_or(false)
    // });

    // egui::Window::new("My Window")
    //     .resizable(true)
    //     .collapsible(true)
    //     .open(&mut is_window_not_closed_from_banner) // Control visibility with a boolean
    //     .default_size(egui::vec2(500.0, 200.0))
    //     .show(ctx, |ui| {
    //         ui.label("This is a window");
    //         if ui.button("Close").clicked() {
    //             ctx.data_mut(|d| d.insert_temp(is_window_closed_from_button_id, true));
    //         }
    //     });
    //
    // ctx.data_mut(|d| {
    //     d.insert_temp(
    //         is_window_not_closed_from_banner_id,
    //         is_window_not_closed_from_banner && !is_window_closed_from_button,
    //     )
    // });

    // egui::SidePanel::right("first_right")
    //     .frame(egui::Frame {
    //         fill: colors::GREEN_300,
    //         outer_margin: egui::Margin {
    //             left: 100,
    //             right: 10,
    //             top: 10,
    //             bottom: 10,
    //         },
    //         ..egui::Frame::default()
    //     })
    //     .show(ctx, |ui| {
    //         ui.heading("right panny");
    //     });
    //
    egui::CentralPanel::default()
        .frame(egui::Frame {
            // fill: colors::BLUE_300,
            ..egui::Frame::default()
        })
        .show(ctx, |ui| {
            // ui.horizontal(|ui| {
            //     let heading = ui.label(
            //         RichText::new("Live Wallet playground").size(50.0), // .color(colors::BLUE_400),
            //     );
            //
            //     let mut is_window_not_closed_from_banner = ctx.data(|d| {
            //         d.get_temp::<bool>(is_window_not_closed_from_banner_id)
            //             .unwrap_or(true)
            //     });
            //
            //     let is_window_closed_from_button = ctx.data(|d| {
            //         d.get_temp::<bool>(is_window_closed_from_button_id)
            //             .unwrap_or(false)
            //     });
            //
            //     let is_window_open =
            //         is_window_not_closed_from_banner && !is_window_closed_from_button;
            //
            //     if !is_window_open {
            //         if ui.button("open window").clicked() {
            //             ctx.data_mut(|d| d.insert_temp(is_window_not_closed_from_banner_id, true));
            //             ctx.data_mut(|d| d.insert_temp(is_window_closed_from_button_id, false));
            //         }
            //     }
            //     let mut value =
            //         ctx.data(|d| d.get_temp::<i32>(Id::new("slider_value")).unwrap_or(50));
            //     ui.add(egui::Slider::new(&mut value, 0..=100).text("My value"));
            //     ctx.data_mut(|d| d.insert_temp(Id::new("slider_value"), value));
            // });
            //
            // egui::ScrollArea::horizontal()
            //     .scroll(true)
            //     .max_width(1000.0)
            //     .max_height(1000.0)
            //     .show(ui, |ui| {
            //         // Your content here
            //         //
            //         ui.horizontal(|ui| {
            //             ui.spacing_mut().item_spacing = egui::vec2(70.0, 0.0);
            //             let size_butt = ui.add(
            //                 Button::new("Sized button show fat and happy")
            //                     .fill(colors::GREEN_300)
            //                     .min_size(egui::Vec2::new(650.0, 40.0)),
            //             );
            //             let happy_label_showing = ctx
            //                 .data(|d| d.get_temp(Id::new("happy_label_showing")).unwrap_or(false));
            //             if size_butt.clicked() {
            //                 println!("Sized button clicked");
            //                 ctx.data_mut(|d| {
            //                     d.insert_temp(Id::new("happy_label_showing"), !happy_label_showing)
            //                 });
            //             }
            //
            //             if happy_label_showing {
            //                 ui.label(RichText::new("😊").size(40.0));
            //             }
            //
            //             ui.label(RichText::new("spacing between change").color(colors::BLUE_300));
            //             ui.scope(|ui| {
            //                 ui.spacing_mut().item_spacing = egui::vec2(10.0, 0.0);
            //                 ui.label(
            //                     RichText::new("spacing between change").color(colors::BLUE_300),
            //                 );
            //                 ui.label(
            //                     RichText::new("spacing between change").color(colors::BLUE_300),
            //                 );
            //                 ui.label(
            //                     RichText::new("spacing between change").color(colors::BLUE_300),
            //                 );
            //             });
            //             ui.label(RichText::new("hello world").size(20.0));
            //             ui.group(|ui| {
            //                 ui.label(RichText::new("Within a frame").color(colors::BLUE_900));
            //
            //                 ui.set_min_height(200.0);
            //                 ui.set_opacity(0.5);
            //             });
            //
            //             ui.label(RichText::new("With previous spacing").color(colors::GRAY_50));
            //         });
            //     });

            // ui.horizontal(|ui| {
            //     egui::Frame::default()
            //         .fill(colors::GREEN_800)
            //         .stroke(egui::Stroke::new(1.0, Color32::YELLOW)) // Optional border
            //         .inner_margin(30.0)
            //         .outer_margin(30.0)
            //         .show(ui, |ui| {
            //             ui.set_min_height(200.0);
            //             ui.set_opacity(0.9);
            //             ui.label(RichText::new("Without a frame").color(colors::GRAY_50));
            //         });
            //
            //     ui.label("You are in the playground page");
            //
            //     ui.horizontal(|ui| {
            //         // Left column
            //         ui.vertical(|ui| {
            //             ui.label("Left Top");
            //             ui.label("Left Bottom");
            //         });
            //
            //         // Spacer between columns
            //         ui.add_space(20.0);
            //
            //         // Right column
            //         ui.vertical(|ui| {
            //             ui.button("Right Top");
            //
            //             ui.add_space(20.0);
            //             ui.button("Right Bottom");
            //         });
            //     });
            // })
            //
            //
            ui.columns(4, |columns| {
                columns[0].vertical_centered(|ui| if ui.button("Assets").clicked() {});
                columns[1].vertical_centered(|ui| if ui.button("Send").clicked() {});
                columns[2].vertical_centered(|ui| if ui.button("Swap").clicked() {});
                columns[3].vertical_centered(|ui| if ui.button("Offer Swap").clicked() {});
            });

            ui.allocate_ui_with_layout(
                ui.available_size(),
                egui::Layout {
                    main_dir: Direction::LeftToRight,
                    main_wrap: false,
                    main_align: egui::Align::Center,
                    main_justify: false,
                    cross_align: egui::Align::Center,
                    cross_justify: false,
                },
                |ui| {
                    ui.group(|ui| {
                        ui.label("Item 1");

                        ui.add_space(50.0); // Space between items

                        ui.label("Item 2");
                    })
                },
            );
            egui::Frame::default()
                .stroke(egui::Stroke::new(1.0, Color32::RED)) // Optional border
                .outer_margin(0)
                .show(ui, |ui| {
                    ui.set_min_height(ui.available_height());
                    ui.set_min_width(ui.available_width());
                    // let num_items = 5.0; // Number of items in the layout
                    // let total_height = ui.available_height();
                    // let item_height = 100.0; // Width of each item (you can adjust this)
                    // let space_between =
                    //     (total_height - item_height * num_items) / (num_items - 1.0) as f32;

                    // ui.horizontal_centered(|ui| {
                    //     ui.label("Item 1");
                    //
                    //     ui.label("Item 2");
                    // });

                    // Create horizontal layout with space between items
                    // ui.vertical_centered_justified(|ui| {
                    //     ui.add_space(space_between);
                    //     ui.label("Item 1");
                    //
                    //     // Space between the first and second items
                    //     ui.add_space(space_between);
                    //
                    //     ui.label("Item 2");
                    //
                    //     // Space between the second and third items
                    //     ui.add_space(space_between);
                    //
                    //     ui.label("Item 3");
                    //
                    //     // Space between the third and fourth items
                    //     ui.add_space(space_between);
                    //
                    //     ui.label("Item 4");
                    //
                    //     // Space between the fourth and fifth items
                    //     ui.add_space(space_between);
                    //
                    //     ui.label("Item 5");
                    // });
                });

            // // You can also use ui.allocate_space() to manually allocate space if needed
            // ui.horizontal(|ui| {
            //     ui.label("Start");
            //     ui.allocate_space(egui::vec2(50.0, 0.0)); // Manual space allocation
            //     ui.label("End");
            // });
        });
}
