use ab_glyph::{Font, FontArc, PxScale, ScaleFont};
use image::{DynamicImage, ImageFormat, RgbaImage};
use std::io::Cursor;
use tiny_skia::{
    BlendMode as SkiaBlend, Color, FillRule, GradientStop as SkiaStop, LinearGradient, Paint,
    PathBuilder, Pixmap, Point, RadialGradient, SpreadMode, Transform as SkiaTransform,
};

use crate::model::*;

fn to_skia_color(c: Rgba, opacity: f32) -> Color {
    let a = ((c.a as f32 / 255.0) * opacity).clamp(0.0, 1.0);
    Color::from_rgba(
        c.r as f32 / 255.0,
        c.g as f32 / 255.0,
        c.b as f32 / 255.0,
        a,
    )
    .unwrap_or(Color::TRANSPARENT)
}

fn to_skia_blend(b: BlendMode) -> SkiaBlend {
    match b {
        BlendMode::Normal => SkiaBlend::SourceOver,
        BlendMode::Multiply => SkiaBlend::Multiply,
        BlendMode::Screen => SkiaBlend::Screen,
        BlendMode::Overlay => SkiaBlend::Overlay,
        BlendMode::SoftLight => SkiaBlend::SoftLight,
    }
}

fn fill_primary_color(fill: &FillStyle) -> Rgba {
    match fill {
        FillStyle::Solid { color } => *color,
        FillStyle::LinearGradient { stops, .. } | FillStyle::RadialGradient { stops } => {
            stops.first().map(|s| s.color).unwrap_or(Rgba::WHITE)
        }
    }
}

fn load_system_or_custom_font(font_path: Option<&str>) -> Option<FontArc> {
    if let Some(p) = font_path {
        if let Ok(bytes) = std::fs::read(p) {
            if let Ok(f) = FontArc::try_from_vec(bytes) {
                return Some(f);
            }
        }
    }
    let candidates = [
        "/system/fonts/Roboto-Bold.ttf",
        "/system/fonts/Roboto-Regular.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ];
    for c in candidates {
        if let Ok(bytes) = std::fs::read(c) {
            if let Ok(f) = FontArc::try_from_vec(bytes) {
                return Some(f);
            }
        }
    }
    None
}

fn draw_glyph_run(
    pixmap: &mut Pixmap,
    font: &FontArc,
    text: &str,
    cx: f32,
    cy: f32,
    px_size: f32,
    color: Rgba,
    opacity: f32,
    letter_spacing: f32,
) {
    let scaled = font.as_scaled(PxScale::from(px_size.max(8.0)));
    let mut total_w = 0.0f32;
    let chars: Vec<char> = text.chars().collect();
    for ch in &chars {
        total_w += scaled.h_advance(scaled.glyph_id(*ch)) + letter_spacing;
    }

    let mut pen_x = cx - total_w * 0.5;
    let baseline_y = cy + scaled.ascent() * 0.35;
    let pw = pixmap.width() as i32;
    let ph = pixmap.height() as i32;
    let data = pixmap.data_mut();

    for ch in chars {
        let gid = scaled.glyph_id(ch);
        let adv = scaled.h_advance(gid) + letter_spacing;
        let glyph = gid.with_scale_and_position(PxScale::from(px_size.max(8.0)), ab_glyph::point(pen_x, baseline_y));
        if let Some(outlined) = font.outline_glyph(glyph) {
            let bounds = outlined.px_bounds();
            outlined.draw(|gx, gy, cov| {
                let px = bounds.min.x as i32 + gx as i32;
                let py = bounds.min.y as i32 + gy as i32;
                if px >= 0 && px < pw && py >= 0 && py < ph {
                    let src_a = (cov * (color.a as f32 / 255.0) * opacity).clamp(0.0, 1.0);
                    if src_a <= 0.001 {
                        return;
                    }
                    let idx = ((py * pw + px) * 4) as usize;
                    let dst_a = data[idx + 3] as f32 / 255.0;
                    let out_a = src_a + dst_a * (1.0 - src_a);
                    if out_a > 0.0 {
                        let blend = |sc: u8, dc: u8| -> u8 {
                            let s = sc as f32 / 255.0;
                            let d = dc as f32 / 255.0;
                            (((s * src_a + d * dst_a * (1.0 - src_a)) / out_a) * 255.0)
                                .clamp(0.0, 255.0) as u8
                        };
                        data[idx] = blend(color.r, data[idx]);
                        data[idx + 1] = blend(color.g, data[idx + 1]);
                        data[idx + 2] = blend(color.b, data[idx + 2]);
                        data[idx + 3] = (out_a * 255.0).clamp(0.0, 255.0) as u8;
                    }
                }
            });
        }
        pen_x += adv;
    }
}

fn make_paint(fill: &FillStyle, w: f32, h: f32, opacity: f32, blend: BlendMode) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.anti_alias = true;
    paint.blend_mode = to_skia_blend(blend);
    match fill {
        FillStyle::Solid { color } => {
            paint.set_color(to_skia_color(*color, opacity));
        }
        FillStyle::LinearGradient { angle_deg, stops } => {
            let rad = angle_deg.to_radians();
            let cx = w * 0.5;
            let cy = h * 0.5;
            let r = (w * w + h * h).sqrt() * 0.5;
            let start = Point::from_xy(cx - rad.cos() * r, cy - rad.sin() * r);
            let end = Point::from_xy(cx + rad.cos() * r, cy + rad.sin() * r);
            let skia_stops: Vec<SkiaStop> = stops
                .iter()
                .map(|s| SkiaStop::new(s.offset.clamp(0.0, 1.0), to_skia_color(s.color, opacity)))
                .collect();
            if let Some(shader) =
                LinearGradient::new(start, end, skia_stops, SpreadMode::Pad, SkiaTransform::identity())
            {
                paint.shader = shader;
            }
        }
        FillStyle::RadialGradient { stops } => {
            let center = Point::from_xy(w * 0.5, h * 0.5);
            let radius = w.max(h) * 0.5;
            let skia_stops: Vec<SkiaStop> = stops
                .iter()
                .map(|s| SkiaStop::new(s.offset.clamp(0.0, 1.0), to_skia_color(s.color, opacity)))
                .collect();
            if let Some(shader) = RadialGradient::new(
                center,
                center,
                radius.max(1.0),
                skia_stops,
                SpreadMode::Pad,
                SkiaTransform::identity(),
            ) {
                paint.shader = shader;
            }
        }
    }
    paint
}

pub fn render_artboard_rgba(artboard: &Artboard, fonts: &[FontEntry]) -> Result<Vec<u8>, String> {
    let mut pixmap =
        Pixmap::new(artboard.width, artboard.height).ok_or("Invalid artboard dimensions")?;
    let w = artboard.width as f32;
    let h = artboard.height as f32;

    if let Some(bg_rect) = tiny_skia::Rect::from_xywh(0.0, 0.0, w, h) {
        let bg_paint = make_paint(&artboard.background, w, h, 1.0, BlendMode::Normal);
        pixmap.fill_rect(bg_rect, &bg_paint, SkiaTransform::identity(), None);
    }

    for layer in &artboard.layers {
        if !layer.visible || layer.opacity <= 0.0 {
            continue;
        }
        let tf = &layer.transform;
        let x0 = tf.x - tf.width * 0.5;
        let y0 = tf.y - tf.height * 0.5;
        let skia_tf = SkiaTransform::from_rotate_at(tf.rotation_deg, tf.x, tf.y);

        match &layer.payload {
            LayerKind::Shape(shape) => {
                let mut pb = PathBuilder::new();
                match shape.kind {
                    ShapeKind::Circle => {
                        pb.push_circle(tf.x, tf.y, tf.width.min(tf.height) * 0.5);
                    }
                    ShapeKind::Triangle => {
                        pb.move_to(tf.x, y0);
                        pb.line_to(x0 + tf.width, y0 + tf.height);
                        pb.line_to(x0, y0 + tf.height);
                        pb.close();
                    }
                    _ => {
                        if let Some(r) = tiny_skia::Rect::from_xywh(x0, y0, tf.width, tf.height) {
                            pb.push_rect(r);
                        }
                    }
                }
                if let Some(path) = pb.finish() {
                    let paint = make_paint(
                        &shape.fill,
                        tf.width,
                        tf.height,
                        layer.opacity,
                        layer.blend_mode,
                    );
                    pixmap.fill_path(&path, &paint, FillRule::Winding, skia_tf, None);
                }
            }
            LayerKind::Flare(flare) => {
                let radius = (tf.width.max(tf.height) * 0.5 * flare.scale).max(16.0);
                let center = Point::from_xy(tf.x, tf.y);
                let stops = vec![
                    SkiaStop::new(0.0, to_skia_color(flare.tint, flare.intensity * layer.opacity)),
                    SkiaStop::new(
                        0.45,
                        to_skia_color(flare.tint, flare.intensity * 0.35 * layer.opacity),
                    ),
                    SkiaStop::new(1.0, Color::TRANSPARENT),
                ];
                if let Some(shader) = RadialGradient::new(
                    center,
                    center,
                    radius,
                    stops,
                    SpreadMode::Pad,
                    SkiaTransform::identity(),
                ) {
                    let mut paint = Paint::default();
                    paint.shader = shader;
                    paint.blend_mode = to_skia_blend(layer.blend_mode);
                    let mut pb = PathBuilder::new();
                    pb.push_circle(tf.x, tf.y, radius);
                    if let Some(path) = pb.finish() {
                        pixmap.fill_path(&path, &paint, FillRule::Winding, skia_tf, None);
                    }
                }
            }
            LayerKind::Text(text) => {
                if text.bg_enabled {
                    if let Some(r) = tiny_skia::Rect::from_xywh(x0, y0, tf.width, tf.height) {
                        let mut paint = Paint::default();
                        paint.set_color(to_skia_color(text.bg_color, layer.opacity));
                        pixmap.fill_rect(r, &paint, skia_tf, None);
                    }
                }
                let custom_path = fonts
                    .iter()
                    .find(|f| f.family == text.font_family)
                    .and_then(|f| f.path.as_deref());
                if let Some(font) = load_system_or_custom_font(custom_path) {
                    let main_color = fill_primary_color(&text.fill);
                    if text.text_3d.enabled {
                        let steps = text.text_3d.depth.clamp(1.0, 24.0) as i32;
                        let rad = text.text_3d.oblique_angle_deg.to_radians();
                        let shade = Rgba::new(
                            (main_color.r as f32 * (1.0 - text.text_3d.darken)) as u8,
                            (main_color.g as f32 * (1.0 - text.text_3d.darken)) as u8,
                            (main_color.b as f32 * (1.0 - text.text_3d.darken)) as u8,
                            main_color.a,
                        );
                        for i in (1..=steps).rev() {
                            draw_glyph_run(
                                &mut pixmap,
                                &font,
                                &text.content,
                                tf.x + rad.cos() * i as f32 * 1.5,
                                tf.y + rad.sin() * i as f32 * 1.5,
                                text.font_size,
                                shade,
                                layer.opacity,
                                text.letter_spacing,
                            );
                        }
                    }
                    if text.shadow.enabled {
                        draw_glyph_run(
                            &mut pixmap,
                            &font,
                            &text.content,
                            tf.x + text.shadow.offset_x,
                            tf.y + text.shadow.offset_y,
                            text.font_size,
                            text.shadow.color,
                            layer.opacity,
                            text.letter_spacing,
                        );
                    }
                    draw_glyph_run(
                        &mut pixmap,
                        &font,
                        &text.content,
                        tf.x,
                        tf.y,
                        text.font_size,
                        main_color,
                        layer.opacity,
                        text.letter_spacing,
                    );
                }
            }
            LayerKind::Image(_) => {}
        }
    }

    Ok(pixmap.take())
}

pub fn export_artboard_png(artboard: &Artboard, fonts: &[FontEntry]) -> Result<Vec<u8>, String> {
    let raw = render_artboard_rgba(artboard, fonts)?;
    let img = RgbaImage::from_raw(artboard.width, artboard.height, raw)
        .ok_or("Failed to build RGBA image")?;
    let mut out = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(img)
        .write_to(&mut out, ImageFormat::Png)
        .map_err(|e| format!("PNG encode failed: {e}"))?;
    Ok(out.into_inner())
}
