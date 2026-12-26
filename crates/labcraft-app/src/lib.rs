pub mod theme;
pub mod ui_home;
pub mod ui_sheets;

use std::sync::{Arc, Mutex};

use eframe::egui::{self, Align2, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use labcraft_bridge::{spawn_bridge, DEFAULT_PORT};
use labcraft_core::{
    export_artboard_png, Command, Engine, FlareProps, GuideAxis, LayerKind, ShapeProps, TextProps,
};

use theme::*;
use ui_home::draw_home_screen;
use ui_sheets::{draw_font_sheet, draw_layers_sheet, draw_text_inspector_dock, FontTab, InspectorTab};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScreenMode {
    Home,
    Editor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BottomTab {
    Templates,
    Text,
    Canvas,
    Adjust,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SheetOpen {
    None,
    Layers,
    Fonts,
}

pub struct LabCraftApp {
    engine: Arc<Mutex<Engine>>,
    screen: ScreenMode,
    active_tab: BottomTab,
    inspector_tab: InspectorTab,
    font_tab: FontTab,
    font_search: String,
    custom_font_path: String,
    ai_prompt: String,
    sheet: SheetOpen,
    show_artboards_dock: bool,
    export_toast: Option<String>,
}

impl LabCraftApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_pro_dark_theme(&cc.egui_ctx);
        let engine = Arc::new(Mutex::new(Engine::default()));
        if let Err(e) = spawn_bridge(Arc::clone(&engine), DEFAULT_PORT) {
            log::error!("Bridge startup failed: {e}");
        }
        Self {
            engine,
            screen: ScreenMode::Editor,
            active_tab: BottomTab::Text,
            inspector_tab: InspectorTab::Style,
            font_tab: FontTab::Discover,
            font_search: String::new(),
            custom_font_path: String::new(),
            ai_prompt: String::new(),
            sheet: SheetOpen::None,
            show_artboards_dock: false,
            export_toast: None,
        }
    }

    fn draw_top_bar(&mut self, ui: &mut egui::Ui) {
        let mut eng = self.engine.lock().unwrap();
        let ab_count = eng.project.artboards.len();
        let layer_count = eng.active_artboard().map(|a| a.layers.len()).unwrap_or(0);
        let grid_on = eng.project.grid.visible;
        let zoom_pct = (eng.project.zoom * 100.0).round() as i32;

        egui::Frame::none()
            .fill(SURFACE_PANEL)
            .stroke(Stroke::new(1.0, HAIRLINE))
            .rounding(999.0)
            .inner_margin(egui::Margin::symmetric(12.0, 8.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("‹").clicked() {
                        self.screen = ScreenMode::Home;
                    }
                    if ui.button("↩").clicked() {
                        let _ = eng.apply(Command::Undo);
                    }
                    if ui.button("↪").clicked() {
                        let _ = eng.apply(Command::Redo);
                    }
                    if ui.button(format!("{zoom_pct}% ▾")).clicked() {
                        let next = if eng.project.zoom < 0.9 { 1.0 } else { 0.45 };
                        let _ = eng.apply(Command::SetZoom {
                            zoom: next,
                            pan_x: None,
                            pan_y: None,
                        });
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new("Export").fill(APPLE_BLUE)).clicked() {
                            if let Some(ab) = eng.active_artboard() {
                                if let Ok(png) = export_artboard_png(ab, &eng.project.fonts) {
                                    let path = "/sdcard/Download/labcraft_export.png";
                                    if std::fs::write(path, png).is_ok() {
                                        self.export_toast = Some(format!("Saved to {path}"));
                                    }
                                }
                            }
                        }
                        if ui.button(format!("Layers ({layer_count})")).clicked() {
                            self.sheet = if self.sheet == SheetOpen::Layers {
                                SheetOpen::None
                            } else {
                                SheetOpen::Layers
                            };
                        }
                        let grid_btn = egui::Button::new("Grid").fill(if grid_on {
                            APPLE_BLUE
                        } else {
                            SURFACE_CARD
                        });
                        if ui.add(grid_btn).clicked() {
                            let _ = eng.apply(Command::ToggleGrid { visible: !grid_on });
                        }
                        if ab_count > 1 && ui.button(format!("{ab_count} Slides")).clicked() {
                            self.show_artboards_dock = !self.show_artboards_dock;
                        }
                    });
                });
            });

        if let Some(msg) = &self.export_toast {
            ui.label(egui::RichText::new(msg).size(11.0).color(APPLE_BLUE));
        }
    }

    fn draw_workspace_canvas(&mut self, ui: &mut egui::Ui) {
        let avail = ui.available_rect_before_wrap();
        let response = ui.allocate_rect(avail, Sense::click_and_drag());
        let rect = response.rect;
        let painter = ui.painter_at(rect);

        painter.rect_filled(rect, 0.0, BG_WORKSPACE);
        let step = 24.0;
        let mut x = rect.left() + 12.0;
        while x < rect.right() {
            let mut y = rect.top() + 12.0;
            while y < rect.bottom() {
                painter.circle_filled(Pos2::new(x, y), 1.0, Color32::from_rgb(38, 38, 44));
                y += step;
            }
            x += step;
        }

        let mut eng = self.engine.lock().unwrap();
        if response.dragged() {
            let d = response.drag_delta();
            eng.project.pan_x += d.x;
            eng.project.pan_y += d.y;
        }

        let zoom = eng.project.zoom;
        let gap = if eng.project.seamless_carousel {
            0.0
        } else {
            eng.project.carousel_gap_px
        };
        let pan = Vec2::new(eng.project.pan_x, eng.project.pan_y);
        let scale = 0.28 * zoom;

        let total_w: f32 = eng
            .project
            .artboards
            .iter()
            .map(|a| a.width as f32 * scale)
            .sum::<f32>()
            + gap * scale * (eng.project.artboards.len().saturating_sub(1) as f32);

        let mut cursor_x = rect.center().x - total_w * 0.5 + pan.x;
        let center_y = rect.center().y + pan.y;

        let active_id = eng.project.active_artboard_id.clone();
        let selected_id = eng.project.selected_layer_id.clone();
        let grid = eng.project.grid.clone();

        for ab in &eng.project.artboards {
            let aw = ab.width as f32 * scale;
            let ah = ab.height as f32 * scale;
            let ab_rect = Rect::from_min_size(Pos2::new(cursor_x, center_y - ah * 0.5), Vec2::new(aw, ah));
            let is_active = ab.id == active_id;

            painter.rect_filled(ab_rect, 4.0, Color32::from_rgb(24, 26, 36));
            painter.rect_stroke(
                ab_rect,
                4.0,
                Stroke::new(if is_active { 2.0 } else { 1.0 }, if is_active { APPLE_BLUE } else { HAIRLINE }),
            );
            painter.text(
                Pos2::new(ab_rect.left(), ab_rect.top() - 10.0),
                Align2::LEFT_BOTTOM,
                format!("{} · {}×{}", ab.name, ab.width, ab.height),
                egui::FontId::proportional(11.0),
                if is_active { APPLE_BLUE } else { TEXT_MUTED },
            );

            for layer in &ab.layers {
                if !layer.visible {
                    continue;
                }
                let lx = ab_rect.left() + layer.transform.x * scale;
                let ly = ab_rect.top() + layer.transform.y * scale;
                let lw = layer.transform.width * scale;
                let lh = layer.transform.height * scale;
                let lrect = Rect::from_center_size(Pos2::new(lx, ly), Vec2::new(lw, lh));

                match &layer.payload {
                    LayerKind::Text(t) => {
                        painter.text(
                            Pos2::new(lx, ly),
                            Align2::CENTER_CENTER,
                            &t.content,
                            egui::FontId::proportional((t.font_size * scale).max(10.0)),
                            TEXT_PRIMARY,
                        );
                    }
                    LayerKind::Shape(_) => {
                        painter.rect_filled(lrect, 8.0, APPLE_BLUE.linear_multiply(layer.opacity));
                    }
                    LayerKind::Flare(f) => {
                        painter.circle_filled(
                            Pos2::new(lx, ly),
                            (lw * 0.35).max(8.0),
                            Color32::from_rgba_unmultiplied(f.tint.r, f.tint.g, f.tint.b, 90),
                        );
                    }
                    LayerKind::Image(_) => {
                        painter.rect_stroke(lrect, 4.0, Stroke::new(1.0, TEXT_MUTED));
                    }
                }

                if selected_id.as_deref() == Some(&layer.id) {
                    painter.rect_stroke(lrect, 2.0, Stroke::new(1.5, APPLE_BLUE));
                }
            }

            if is_active && grid.visible {
                if grid.rule_of_thirds {
                    for i in 1..=2 {
                        let gx = ab_rect.left() + aw * (i as f32 / 3.0);
                        let gy = ab_rect.top() + ah * (i as f32 / 3.0);
                        painter.line_segment([Pos2::new(gx, ab_rect.top()), Pos2::new(gx, ab_rect.bottom())], Stroke::new(1.0, HAIRLINE));
                        painter.line_segment([Pos2::new(ab_rect.left(), gy), Pos2::new(ab_rect.right(), gy)], Stroke::new(1.0, HAIRLINE));
                    }
                }
                for g in &grid.guides {
                    match g.axis {
                        GuideAxis::Vertical => {
                            let gx = ab_rect.left() + g.position_px * scale;
                            painter.line_segment([Pos2::new(gx, ab_rect.top()), Pos2::new(gx, ab_rect.bottom())], Stroke::new(1.2, GUIDE_CYAN));
                        }
                        GuideAxis::Horizontal => {
                            let gy = ab_rect.top() + g.position_px * scale;
                            painter.line_segment([Pos2::new(ab_rect.left(), gy), Pos2::new(ab_rect.right(), gy)], Stroke::new(1.2, GUIDE_CYAN));
                        }
                    }
                }
            }

            cursor_x += aw + gap * scale;
        }
    }

    fn draw_bottom_dock(&mut self, ui: &mut egui::Ui) {
        let mut eng = self.engine.lock().unwrap();

        match self.sheet {
            SheetOpen::Layers => {
                let mut close = false;
                draw_layers_sheet(ui, &mut eng, &mut close);
                if close {
                    self.sheet = SheetOpen::None;
                }
            }
            SheetOpen::Fonts => {
                let mut close = false;
                draw_font_sheet(
                    ui,
                    &mut eng,
                    &mut self.font_tab,
                    &mut self.font_search,
                    &mut self.custom_font_path,
                    &mut close,
                );
                if close {
                    self.sheet = SheetOpen::None;
                }
            }
            SheetOpen::None => {
                let mut open_fonts = false;
                let mut open_flare = false;
                draw_text_inspector_dock(
                    ui,
                    &mut eng,
                    &mut self.inspector_tab,
                    &mut open_fonts,
                    &mut open_flare,
                );
                if open_fonts {
                    self.sheet = SheetOpen::Fonts;
                }
                if open_flare {
                    let _ = eng.apply(Command::AddFlare {
                        name: None,
                        flare: FlareProps::default(),
                        transform: None,
                    });
                }
            }
        }

        if eng.project.grid.visible {
            egui::Frame::none()
                .fill(SURFACE_PANEL)
                .stroke(Stroke::new(1.0, HAIRLINE))
                .rounding(16.0)
                .inner_margin(egui::Margin::symmetric(10.0, 6.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if ui.button("+ V-Line").clicked() {
                            let cx = eng.active_artboard().map(|a| a.width as f32 * 0.5).unwrap_or(540.0);
                            let _ = eng.apply(Command::AddGuide { axis: GuideAxis::Vertical, position_px: cx });
                        }
                        if ui.button("+ H-Line").clicked() {
                            let cy = eng.active_artboard().map(|a| a.height as f32 * 0.5).unwrap_or(675.0);
                            let _ = eng.apply(Command::AddGuide { axis: GuideAxis::Horizontal, position_px: cy });
                        }
                        if ui.button("3×3").clicked() {
                            let cur = eng.project.grid.rule_of_thirds;
                            let _ = eng.apply(Command::SetGridOptions { rule_of_thirds: Some(!cur), safe_margins: None, magnet_snap: None });
                        }
                        if ui.button("Clear").clicked() {
                            let _ = eng.apply(Command::ClearGuides);
                        }
                    });
                });
        }

        if self.show_artboards_dock {
            egui::Frame::none()
                .fill(SURFACE_PANEL)
                .stroke(Stroke::new(1.0, HAIRLINE))
                .rounding(18.0)
                .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(format!("Artboards · {} Slides", eng.project.artboards.len()));
                        let mut seamless = eng.project.seamless_carousel;
                        if ui.checkbox(&mut seamless, "Seamless").changed() {
                            let _ = eng.apply(Command::SetSeamlessCarousel { enabled: seamless });
                        }
                        if ui.button("+ Page").clicked() {
                            let idx = eng.project.artboards.len() + 1;
                            let _ = eng.apply(Command::AddArtboard {
                                name: format!("Slide {idx}"),
                                width: 1080,
                                height: 1350,
                            });
                        }
                    });
                });
        }

        egui::Frame::none()
            .fill(SURFACE_PANEL)
            .stroke(Stroke::new(1.0, HAIRLINE))
            .rounding(999.0)
            .inner_margin(egui::Margin::symmetric(12.0, 8.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui.selectable_label(self.active_tab == BottomTab::Templates, "Templates").clicked() {
                        self.active_tab = BottomTab::Templates;
                        self.screen = ScreenMode::Home;
                    }
                    if ui.selectable_label(self.active_tab == BottomTab::Text, "Text").clicked() {
                        self.active_tab = BottomTab::Text;
                        let _ = eng.apply(Command::AddText {
                            text: TextProps { content: "SUMMER DROP".into(), ..TextProps::default() },
                            transform: None,
                        });
                    }
                    if ui.add(egui::Button::new("+ Add").fill(APPLE_BLUE)).clicked() {
                        let _ = eng.apply(Command::AddShape {
                            name: Some("Badge".into()),
                            shape: ShapeProps::default(),
                            transform: None,
                        });
                    }
                    if ui.selectable_label(self.active_tab == BottomTab::Canvas, "Canvas").clicked() {
                        self.active_tab = BottomTab::Canvas;
                        self.show_artboards_dock = !self.show_artboards_dock;
                    }
                    if ui.selectable_label(self.active_tab == BottomTab::Adjust, "Flare").clicked() {
                        self.active_tab = BottomTab::Adjust;
                        let _ = eng.apply(Command::AddFlare {
                            name: None,
                            flare: FlareProps::default(),
                            transform: None,
                        });
                    }
                });
            });
    }
}

impl eframe::App for LabCraftApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(std::time::Duration::from_millis(100));

        match self.screen {
            ScreenMode::Home => {
                egui::CentralPanel::default()
                    .frame(egui::Frame::none().fill(BG_WORKSPACE).inner_margin(egui::Margin::same(16.0)))
                    .show(ctx, |ui| {
                        let mut eng = self.engine.lock().unwrap();
                        let mut enter = false;
                        draw_home_screen(ui, &mut eng, &mut self.ai_prompt, &mut enter);
                        if enter {
                            self.screen = ScreenMode::Editor;
                        }
                    });
            }
            ScreenMode::Editor => {
                egui::TopBottomPanel::top("top_bar")
                    .frame(egui::Frame::none().inner_margin(egui::Margin::symmetric(10.0, 8.0)))
                    .show(ctx, |ui| self.draw_top_bar(ui));

                egui::TopBottomPanel::bottom("bottom_dock")
                    .frame(egui::Frame::none().inner_margin(egui::Margin::symmetric(10.0, 8.0)))
                    .show(ctx, |ui| self.draw_bottom_dock(ui));

                egui::CentralPanel::default()
                    .frame(egui::Frame::none())
                    .show(ctx, |ui| self.draw_workspace_canvas(ui));
            }
        }
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    let options = eframe::NativeOptions {
        event_loop_builder: Some(Box::new(move |builder| {
            builder.with_android_app(app);
        })),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "LabCraft Studio",
        options,
        Box::new(|cc| Ok(Box::new(LabCraftApp::new(cc)))),
    );
}
