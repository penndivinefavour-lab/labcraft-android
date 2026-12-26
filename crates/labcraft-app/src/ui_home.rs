use eframe::egui::{self, Stroke};
use labcraft_core::{Command, Engine};

use crate::theme::*;

pub struct HomePreset {
    pub label: &'static str,
    pub width: u32,
    pub height: u32,
}

pub const HOME_PRESETS: &[HomePreset] = &[
    HomePreset { label: "YouTube\n1280×720", width: 1280, height: 720 },
    HomePreset { label: "Poster 4:5\n1080×1350", width: 1080, height: 1350 },
    HomePreset { label: "Square\n1080×1080", width: 1080, height: 1080 },
    HomePreset { label: "Story 9:16\n1080×1920", width: 1080, height: 1920 },
    HomePreset { label: "Logo\n1024×1024", width: 1024, height: 1024 },
];

pub fn draw_home_screen(
    ui: &mut egui::Ui,
    eng: &mut Engine,
    ai_prompt: &mut String,
    enter_editor: &mut bool,
) {
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.heading(egui::RichText::new("Studio").size(28.0).strong().color(TEXT_PRIMARY));
        egui::Frame::none()
            .fill(SURFACE_CARD)
            .stroke(Stroke::new(1.0, HAIRLINE))
            .rounding(999.0)
            .inner_margin(egui::Margin::symmetric(8.0, 3.0))
            .show(ui, |ui| {
                ui.label(egui::RichText::new("Free").size(11.0).color(TEXT_MUTED));
            });
    });

    ui.add_space(12.0);
    egui::Frame::none()
        .fill(SURFACE_PANEL)
        .stroke(Stroke::new(1.0, HAIRLINE))
        .rounding(999.0)
        .inner_margin(egui::Margin::symmetric(12.0, 8.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("✨");
                ui.add(
                    egui::TextEdit::singleline(ai_prompt)
                        .hint_text("Describe a flyer, thumbnail, or post…")
                        .frame(false)
                        .desired_width(ui.available_width() - 48.0),
                );
                if ui.add(egui::Button::new("↑").fill(APPLE_BLUE)).clicked() {
                    let title = if ai_prompt.trim().is_empty() {
                        "AI Draft".to_string()
                    } else {
                        ai_prompt.trim().chars().take(28).collect()
                    };
                    let _ = eng.apply(Command::NewProject {
                        title,
                        width: 1080,
                        height: 1350,
                        seamless_carousel: false,
                    });
                    *enter_editor = true;
                }
            });
        });

    ui.add_space(18.0);
    ui.label(egui::RichText::new("Quick Start").size(16.0).strong().color(TEXT_PRIMARY));
    ui.add_space(8.0);

    egui::ScrollArea::horizontal().show(ui, |ui| {
        ui.horizontal(|ui| {
            for p in HOME_PRESETS {
                egui::Frame::none()
                    .fill(SURFACE_CARD)
                    .stroke(Stroke::new(1.0, HAIRLINE))
                    .rounding(16.0)
                    .inner_margin(egui::Margin::symmetric(14.0, 14.0))
                    .show(ui, |ui| {
                        if ui.button(p.label).clicked() {
                            let _ = eng.apply(Command::NewProject {
                                title: "New Design".into(),
                                width: p.width,
                                height: p.height,
                                seamless_carousel: false,
                            });
                            *enter_editor = true;
                        }
                    });
            }
        });
    });

    ui.add_space(20.0);
    ui.label(egui::RichText::new("Current Session").size(16.0).strong().color(TEXT_PRIMARY));
    ui.add_space(8.0);

    egui::Frame::none()
        .fill(SURFACE_CARD)
        .stroke(Stroke::new(1.0, HAIRLINE))
        .rounding(18.0)
        .inner_margin(egui::Margin::symmetric(14.0, 14.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(&eng.project.title).strong().color(TEXT_PRIMARY));
                    ui.label(
                        egui::RichText::new(format!("{} artboard(s)", eng.project.artboards.len()))
                            .size(12.0)
                            .color(TEXT_MUTED),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new("Open Canvas").fill(APPLE_BLUE)).clicked() {
                        *enter_editor = true;
                    }
                });
            });
        });
}
