use eframe::egui::{self, Stroke};
use labcraft_core::{
    BlendMode, Command, Engine, FlarePreset, FontEntry, FontSource, LayerKind, RelativePos,
};

use crate::theme::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectorTab {
    Style,
    Effects,
    ThreeD,
    Layout,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontTab {
    Library,
    Discover,
    MyFonts,
}

pub fn draw_layers_sheet(ui: &mut egui::Ui, eng: &mut Engine, close: &mut bool) {
    let selected = eng.project.selected_layer_id.clone();
    let Some(ab) = eng.active_artboard().cloned() else {
        return;
    };

    egui::Frame::none()
        .fill(SURFACE_PANEL)
        .stroke(Stroke::new(1.0, HAIRLINE))
        .rounding(22.0)
        .inner_margin(egui::Margin::symmetric(14.0, 12.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading(egui::RichText::new("Layers").size(18.0).strong().color(TEXT_PRIMARY));
                ui.label(egui::RichText::new(format!("{} layers", ab.layers.len())).size(12.0).color(TEXT_MUTED));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("✕").clicked() {
                        *close = true;
                    }
                });
            });
            ui.add_space(8.0);

            egui::ScrollArea::vertical().max_height(210.0).show(ui, |ui| {
                for (rev_idx, layer) in ab.layers.iter().rev().enumerate() {
                    let is_sel = selected.as_deref() == Some(&layer.id);
                    let stroke = if is_sel {
                        Stroke::new(1.5, APPLE_BLUE)
                    } else {
                        Stroke::new(1.0, HAIRLINE)
                    };
                    egui::Frame::none()
                        .fill(SURFACE_CARD)
                        .stroke(stroke)
                        .rounding(14.0)
                        .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let badge = match &layer.payload {
                                    LayerKind::Text(_) => "Aa",
                                    LayerKind::Shape(_) => "◇",
                                    LayerKind::Flare(_) => "✦",
                                    LayerKind::Image(_) => "🖼",
                                };
                                if ui.button(badge).clicked() {
                                    let _ = eng.apply(Command::SelectLayer {
                                        layer_id: Some(layer.id.clone()),
                                    });
                                }
                                ui.vertical(|ui| {
                                    if ui.selectable_label(is_sel, &layer.name).clicked() {
                                        let _ = eng.apply(Command::SelectLayer {
                                            layer_id: Some(layer.id.clone()),
                                        });
                                    }
                                    ui.label(
                                        egui::RichText::new(format!("{:?} · {}%", layer.blend_mode, (layer.opacity * 100.0) as i32))
                                            .size(11.0)
                                            .color(TEXT_MUTED),
                                    );
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let eye = if layer.visible { "👁" } else { "🚫" };
                                    if ui.button(eye).clicked() {
                                        let _ = eng.apply(Command::SetLayerVisible {
                                            layer_id: layer.id.clone(),
                                            visible: !layer.visible,
                                        });
                                    }
                                    let lock = if layer.locked { "🔒" } else { "🔓" };
                                    if ui.button(lock).clicked() {
                                        let _ = eng.apply(Command::SetLayerLock {
                                            layer_id: layer.id.clone(),
                                            locked: !layer.locked,
                                        });
                                    }
                                    let _ = rev_idx;
                                });
                            });
                        });
                    ui.add_space(4.0);
                }
            });

            if let Some(sel_id) = selected {
                if let Some(layer) = ab.layers.iter().find(|l| l.id == sel_id) {
                    ui.add_space(6.0);
                    let mut op = layer.opacity;
                    ui.horizontal(|ui| {
                        ui.label("Opacity");
                        if ui.add(egui::Slider::new(&mut op, 0.0..=1.0).show_value(true)).changed() {
                            let _ = eng.apply(Command::SetLayerOpacity {
                                layer_id: sel_id.clone(),
                                opacity: op,
                            });
                        }
                    });
                    ui.horizontal(|ui| {
                        for (label, mode) in [
                            ("Normal", BlendMode::Normal),
                            ("Multiply", BlendMode::Multiply),
                            ("Screen", BlendMode::Screen),
                            ("Overlay", BlendMode::Overlay),
                        ] {
                            if ui.selectable_label(layer.blend_mode == mode, label).clicked() {
                                let _ = eng.apply(Command::SetLayerBlend {
                                    layer_id: sel_id.clone(),
                                    blend_mode: mode,
                                });
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Duplicate").clicked() {
                            let _ = eng.apply(Command::DuplicateLayer { layer_id: sel_id.clone() });
                        }
                        if ui.button("Front").clicked() {
                            let top = ab.layers.len().saturating_sub(1);
                            let _ = eng.apply(Command::MoveLayerZ { layer_id: sel_id.clone(), to_index: top });
                        }
                        if ui.button("Back").clicked() {
                            let _ = eng.apply(Command::MoveLayerZ { layer_id: sel_id.clone(), to_index: 0 });
                        }
                        if ui.button("Delete").clicked() {
                            let _ = eng.apply(Command::DeleteLayer { layer_id: sel_id.clone() });
                        }
                    });
                }
            }
        });
}

pub fn draw_font_sheet(
    ui: &mut egui::Ui,
    eng: &mut Engine,
    font_tab: &mut FontTab,
    search: &mut String,
    custom_path: &mut String,
    close: &mut bool,
) {
    let selected_id = eng.project.selected_layer_id.clone();
    egui::Frame::none()
        .fill(SURFACE_PANEL)
        .stroke(Stroke::new(1.0, HAIRLINE))
        .rounding(22.0)
        .inner_margin(egui::Margin::symmetric(14.0, 12.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading(egui::RichText::new("Fonts").size(18.0).strong().color(TEXT_PRIMARY));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new("✓").fill(APPLE_BLUE)).clicked() {
                        *close = true;
                    }
                });
            });

            ui.horizontal(|ui| {
                ui.selectable_value(font_tab, FontTab::Library, "Library");
                ui.selectable_value(font_tab, FontTab::Discover, "Discover");
                ui.selectable_value(font_tab, FontTab::MyFonts, "My Fonts");
            });

            ui.add(egui::TextEdit::singleline(search).hint_text("Search fonts…"));
            if *font_tab == FontTab::MyFonts {
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(custom_path).hint_text("/sdcard/Download/font.ttf"));
                    if ui.add(egui::Button::new("+ Import").fill(APPLE_BLUE)).clicked() && !custom_path.trim().is_empty() {
                        let family = std::path::Path::new(custom_path.trim())
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("CustomFont")
                            .to_string();
                        let _ = eng.apply(Command::RegisterFont {
                            font: FontEntry {
                                family,
                                category: "Imported".into(),
                                weights: 1,
                                source: FontSource::Imported,
                                path: Some(custom_path.trim().to_string()),
                                favorite: true,
                            },
                        });
                        custom_path.clear();
                    }
                });
            }

            let fonts = eng.project.fonts.clone();
            egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                for f in &fonts {
                    if !search.is_empty() && !f.family.to_lowercase().contains(&search.to_lowercase()) {
                        continue;
                    }
                    if ui.button(format!("{} · {} ({:?})", f.family, f.category, f.source)).clicked() {
                        if let Some(lid) = &selected_id {
                            if let Some(ab) = eng.active_artboard().cloned() {
                                if let Some(layer) = ab.layers.iter().find(|l| &l.id == lid) {
                                    if let LayerKind::Text(mut tp) = layer.payload.clone() {
                                        tp.font_family = f.family.clone();
                                        let _ = eng.apply(Command::UpdateText {
                                            layer_id: lid.clone(),
                                            text: tp,
                                        });
                                    }
                                }
                            }
                        }
                    }
                }
            });
        });
}

pub fn draw_text_inspector_dock(
    ui: &mut egui::Ui,
    eng: &mut Engine,
    tab: &mut InspectorTab,
    open_fonts: &mut bool,
    open_flare: &mut bool,
) {
    let Some(sel_id) = eng.project.selected_layer_id.clone() else {
        return;
    };
    let Some(ab) = eng.active_artboard().cloned() else {
        return;
    };
    let Some(layer) = ab.layers.iter().find(|l| l.id == sel_id).cloned() else {
        return;
    };

    match layer.payload {
        LayerKind::Text(mut tp) => {
            egui::Frame::none()
                .fill(SURFACE_PANEL)
                .stroke(Stroke::new(1.0, HAIRLINE))
                .rounding(18.0)
                .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.selectable_value(tab, InspectorTab::Style, "Style");
                        ui.selectable_value(tab, InspectorTab::Effects, "Effects");
                        ui.selectable_value(tab, InspectorTab::ThreeD, "3D");
                        ui.selectable_value(tab, InspectorTab::Layout, "Layout");
                    });
                    ui.add_space(4.0);

                    match *tab {
                        InspectorTab::Style => {
                            ui.horizontal(|ui| {
                                if ui.button("Font").clicked() {
                                    *open_fonts = true;
                                }
                                if ui.button("Flare").clicked() {
                                    *open_flare = true;
                                }
                                if ui.add(egui::TextEdit::singleline(&mut tp.content)).changed() {
                                    let _ = eng.apply(Command::UpdateText { layer_id: sel_id.clone(), text: tp.clone() });
                                }
                            });
                            let mut sz = tp.font_size;
                            if ui.add(egui::Slider::new(&mut sz, 12.0..=220.0).text("Size pt")).changed() {
                                tp.font_size = sz;
                                let _ = eng.apply(Command::UpdateText { layer_id: sel_id.clone(), text: tp.clone() });
                            }
                        }
                        InspectorTab::Effects => {
                            let mut sh = tp.shadow.enabled;
                            if ui.checkbox(&mut sh, "Shadow").changed() {
                                tp.shadow.enabled = sh;
                                let _ = eng.apply(Command::UpdateText { layer_id: sel_id.clone(), text: tp.clone() });
                            }
                            let mut bg = tp.bg_enabled;
                            if ui.checkbox(&mut bg, "Highlight Box").changed() {
                                tp.bg_enabled = bg;
                                let _ = eng.apply(Command::UpdateText { layer_id: sel_id.clone(), text: tp.clone() });
                            }
                        }
                        InspectorTab::ThreeD => {
                            let mut d3 = tp.text_3d.enabled;
                            if ui.checkbox(&mut d3, "Enable 3D Text").changed() {
                                tp.text_3d.enabled = d3;
                                let _ = eng.apply(Command::UpdateText { layer_id: sel_id.clone(), text: tp.clone() });
                            }
                            if tp.text_3d.enabled {
                                let mut depth = tp.text_3d.depth;
                                if ui.add(egui::Slider::new(&mut depth, 1.0..=24.0).text("Depth")).changed() {
                                    tp.text_3d.depth = depth;
                                    let _ = eng.apply(Command::UpdateText { layer_id: sel_id.clone(), text: tp.clone() });
                                }
                            }
                        }
                        InspectorTab::Layout => {
                            ui.horizontal(|ui| {
                                if ui.button("Center").clicked() {
                                    let _ = eng.apply(Command::RelativePosition {
                                        layer_id: sel_id.clone(),
                                        position: RelativePos::CenterBoth,
                                    });
                                }
                                if ui.button("Left").clicked() {
                                    let _ = eng.apply(Command::RelativePosition {
                                        layer_id: sel_id.clone(),
                                        position: RelativePos::Left,
                                    });
                                }
                                if ui.button("Right").clicked() {
                                    let _ = eng.apply(Command::RelativePosition {
                                        layer_id: sel_id.clone(),
                                        position: RelativePos::Right,
                                    });
                                }
                            });
                        }
                    }
                });
        }
        LayerKind::Flare(fp) => {
            egui::Frame::none()
                .fill(SURFACE_PANEL)
                .stroke(Stroke::new(1.0, HAIRLINE))
                .rounding(18.0)
                .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Flare & Light").strong().color(TEXT_PRIMARY));
                        for (label, p) in [
                            ("Sunbeam", FlarePreset::Sunbeam),
                            ("Anamorphic", FlarePreset::Anamorphic),
                            ("Warm", FlarePreset::WarmLeak),
                            ("Prism", FlarePreset::Prism),
                        ] {
                            let _ = fp.preset == p;
                            let _ = label;
                        }
                    });
                });
        }
        _ => {}
    }
}
