use egui::{Color32, CornerRadius, Stroke, Visuals};

pub const BG_WORKSPACE: Color32 = Color32::from_rgb(0x0E, 0x0E, 0x10);
pub const SURFACE_PANEL: Color32 = Color32::from_rgba_premultiplied(0x1C, 0x1C, 0x20, 224);
pub const SURFACE_CARD: Color32 = Color32::from_rgb(0x20, 0x1F, 0x21);
pub const SURFACE_HIGH: Color32 = Color32::from_rgb(0x2A, 0x2A, 0x2C);
pub const HAIRLINE: Color32 = Color32::from_rgba_premultiplied(255, 255, 255, 24);
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xE5, 0xE1, 0xE4);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x9A, 0xA0, 0xAE);
pub const APPLE_BLUE: Color32 = Color32::from_rgb(0x0A, 0x84, 0xFF);
pub const GUIDE_CYAN: Color32 = Color32::from_rgb(0x52, 0xB6, 0xFF);

pub fn apply_pro_dark_theme(ctx: &egui::Context) {
    let mut v = Visuals::dark();
    v.panel_fill = BG_WORKSPACE;
    v.window_fill = SURFACE_PANEL;
    v.window_stroke = Stroke::new(1.0, HAIRLINE);
    v.window_corner_radius = CornerRadius::same(22);
    v.widgets.inactive.bg_fill = SURFACE_CARD;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, HAIRLINE);
    v.widgets.inactive.corner_radius = CornerRadius::same(12);
    v.widgets.hovered.bg_fill = SURFACE_HIGH;
    v.widgets.active.bg_fill = APPLE_BLUE;
    v.selection.bg_fill = APPLE_BLUE;
    ctx.set_visuals(v);
}
