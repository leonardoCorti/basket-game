use bevy::color::Color;
use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};

use crate::constants::GameConstants;

pub fn debug_ui(mut contexts: EguiContexts, mut constants: ResMut<GameConstants>) {
    egui::Window::new("Game Constants Debug")
        .default_width(320.0)
        .show(contexts.ctx_mut().unwrap(), |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.label("Physics");
                ui.horizontal(|ui| {
                    ui.label("Gravity");
                    ui.add(egui::DragValue::new(&mut constants.gravity).speed(1.0));
                });
                ui.horizontal(|ui| {
                    ui.label("Damping");
                    ui.add(egui::DragValue::new(&mut constants.damping).speed(0.01).range(0.0..=1.0));
                });
                ui.horizontal(|ui| {
                    ui.label("Constraint Iters");
                    ui.add(egui::DragValue::new(&mut constants.constraint_iters).speed(1).range(1..=20));
                });

                ui.separator();

                ui.label("Basket");
                ui.horizontal(|ui| {
                    ui.label("Width");
                    ui.add(egui::DragValue::new(&mut constants.basket_width).speed(1.0));
                });
                ui.horizontal(|ui| {
                    ui.label("Wall Thickness");
                    ui.add(egui::DragValue::new(&mut constants.wall_thickness).speed(0.5));
                });
                ui.horizontal(|ui| {
                    ui.label("Wall Length");
                    ui.add(egui::DragValue::new(&mut constants.wall_length).speed(1.0));
                });
                {
                    let mut angle_deg = constants.wall_angle.to_degrees();
                    ui.horizontal(|ui| {
                        ui.label("Wall Angle (deg)");
                        if ui.add(egui::DragValue::new(&mut angle_deg).speed(0.5).range(0.0..=90.0)).changed() {
                            constants.wall_angle = angle_deg.to_radians();
                        }
                    });
                }

                ui.separator();

                ui.label("Window");
                ui.horizontal(|ui| {
                    ui.label("Height");
                    ui.add(egui::DragValue::new(&mut constants.window_height).speed(1.0));
                });

                ui.separator();

                ui.label("Balls");
                ui.horizontal(|ui| {
                    ui.label("Num Points");
                    ui.add(egui::DragValue::new(&mut constants.num_points).speed(1).range(3..=64));
                });
                ui.horizontal(|ui| {
                    ui.label("Max Level");
                    ui.add(egui::DragValue::new(&mut constants.max_level).speed(1).range(1..=20));
                });

                ui.separator();

                ui.label("Ball Levels");
                for (i, (color, radius)) in constants.ball_levels.iter_mut().enumerate() {
                    let srgb = color.to_srgba();
                    let mut color32 = egui::Color32::from_rgba_premultiplied(
                        (srgb.red * 255.0) as u8,
                        (srgb.green * 255.0) as u8,
                        (srgb.blue * 255.0) as u8,
                        255,
                    );

                    ui.horizontal(|ui| {
                        ui.label(format!("Lvl {}", i));
                        if egui::color_picker::color_edit_button_srgba(
                            ui,
                            &mut color32,
                            egui::color_picker::Alpha::Opaque,
                        )
                        .changed()
                        {
                            let [r, g, b, _] = color32.to_array();
                            *color = Color::srgba(
                                r as f32 / 255.0,
                                g as f32 / 255.0,
                                b as f32 / 255.0,
                                1.0,
                            );
                        }
                        ui.add(egui::DragValue::new(radius).speed(0.5).range(1.0..=200.0));
                    });
                }
            });
        });
}
