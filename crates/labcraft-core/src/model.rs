use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub type Id = String;

pub fn new_id() -> Id {
    Uuid::new_v4().to_string()
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BlendMode {
    Normal,
    Multiply,
    Screen,
    Overlay,
    SoftLight,
}

impl Default for BlendMode {
    fn default() -> Self {
        Self::Normal
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const WHITE: Self = Self::new(255, 255, 255, 255);
    pub const BLACK: Self = Self::new(0, 0, 0, 255);
    pub const TRANSPARENT: Self = Self::new(0, 0, 0, 0);
    pub const APPLE_BLUE: Self = Self::new(10, 132, 255, 255);
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GradientStop {
    pub offset: f32,
    pub color: Rgba,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FillStyle {
    Solid { color: Rgba },
    LinearGradient { angle_deg: f32, stops: Vec<GradientStop> },
    RadialGradient { stops: Vec<GradientStop> },
}

impl Default for FillStyle {
    fn default() -> Self {
        Self::Solid { color: Rgba::WHITE }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Transform {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub rotation_deg: f32,
    pub scale_x: f32,
    pub scale_y: f32,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            x: 540.0,
            y: 675.0,
            width: 400.0,
            height: 120.0,
            rotation_deg: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct StrokeProps {
    pub enabled: bool,
    pub width: f32,
    pub color: RgbaDefaultWhite,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct RgbaDefaultWhite(pub Rgba);

impl Default for RgbaDefaultWhite {
    fn default() -> Self {
        Self(Rgba::BLACK)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ShadowProps {
    pub enabled: bool,
    pub color: Rgba,
    pub blur_radius: f32,
    pub offset_x: f32,
    pub offset_y: f32,
}

impl Default for ShadowProps {
    fn default() -> Self {
        Self {
            enabled: false,
            color: Rgba::new(0, 0, 0, 160),
            blur_radius: 12.0,
            offset_x: 0.0,
            offset_y: 6.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EmbossProps {
    pub enabled: bool,
    pub light_angle_deg: f32,
    pub intensity: f32,
    pub ambient_light: f32,
    pub specular_hardness: f32,
    pub bevel: f32,
}

impl Default for EmbossProps {
    fn default() -> Self {
        Self {
            enabled: false,
            light_angle_deg: 45.0,
            intensity: 0.7,
            ambient_light: 0.5,
            specular_hardness: 0.6,
            bevel: 4.0,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Text3DMode {
    Perspective,
    Oblique,
}

impl Default for Text3DMode {
    fn default() -> Self {
        Self::Perspective
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Text3DProps {
    pub enabled: bool,
    pub mode: Text3DMode,
    pub depth: f32,
    pub darken: f32,
    pub oblique_angle_deg: f32,
    pub rot_x_deg: f32,
    pub rot_y_deg: f32,
    pub color: Option<Rgba>,
}

impl Default for Text3DProps {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: Text3DMode::Perspective,
            depth: 6.0,
            darken: 0.35,
            oblique_angle_deg: 45.0,
            rot_x_deg: 0.0,
            rot_y_deg: 0.0,
            color: None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TextAlign {
    Left,
    Center,
    Right,
    Justify,
}

impl Default for TextAlign {
    fn default() -> Self {
        Self::Center
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TextProps {
    pub content: String,
    pub font_family: String,
    pub font_size: f32,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub align: TextAlign,
    pub fill: FillStyle,
    pub curve_angle: f32,
    pub letter_spacing: f32,
    pub word_spacing: f32,
    pub line_spacing: f32,
    pub padding_left: f32,
    pub padding_right: f32,
    pub bg_enabled: bool,
    pub bg_color: Rgba,
    pub bg_radius: f32,
    pub stroke: StrokeProps,
    pub shadow: ShadowProps,
    pub inner_shadow: ShadowProps,
    pub emboss: EmbossProps,
    pub text_3d: Text3DProps,
    pub reflection_enabled: bool,
    pub reflection_offset: f32,
}

impl Default for TextProps {
    fn default() -> Self {
        Self {
            content: "New Text".to_string(),
            font_family: "Inter".to_string(),
            font_size: 72.0,
            bold: true,
            italic: false,
            underline: false,
            align: TextAlign::Center,
            fill: FillStyle::Solid { color: Rgba::WHITE },
            curve_angle: 0.0,
            letter_spacing: 0.0,
            word_spacing: 0.0,
            line_spacing: 1.15,
            padding_left: 8.0,
            padding_right: 8.0,
            bg_enabled: false,
            bg_color: Rgba::new(10, 132, 255, 220),
            bg_radius: 12.0,
            stroke: StrokeProps::default(),
            shadow: ShadowProps::default(),
            inner_shadow: ShadowProps::default(),
            emboss: EmbossProps::default(),
            text_3d: Text3DProps::default(),
            reflection_enabled: false,
            reflection_offset: 8.0,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ShapeKind {
    Rectangle,
    RoundedRect,
    Circle,
    Triangle,
    Star,
    Arrow,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ShapeProps {
    pub kind: ShapeKind,
    pub corner_radius: f32,
    pub fill: FillStyle,
    pub stroke: StrokeProps,
    pub shadow: ShadowProps,
}

impl Default for ShapeProps {
    fn default() -> Self {
        Self {
            kind: ShapeKind::RoundedRect,
            corner_radius: 24.0,
            fill: FillStyle::Solid {
                color: Rgba::APPLE_BLUE,
            },
            stroke: StrokeProps::default(),
            shadow: ShadowProps::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FlarePreset {
    Sunbeam,
    Anamorphic,
    WarmLeak,
    Prism,
    BokehGlow,
    RimFlash,
}

impl Default for FlarePreset {
    fn default() -> Self {
        Self::Sunbeam
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FlareProps {
    pub preset: FlarePreset,
    pub intensity: f32,
    pub scale: f32,
    pub angle_deg: f32,
    pub warmth: f32,
    pub tint: Rgba,
}

impl Default for FlareProps {
    fn default() -> Self {
        Self {
            preset: FlarePreset::Sunbeam,
            intensity: 0.82,
            scale: 1.4,
            angle_deg: 28.0,
            warmth: 14.0,
            tint: Rgba::new(120, 185, 255, 255),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ImageProps {
    pub path: Option<String>,
    pub base64_png: Option<String>,
    pub erase_color: Option<Rgba>,
    pub erase_tolerance: f32,
    pub shadow: ShadowProps,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LayerKind {
    Text(TextProps),
    Shape(ShapeProps),
    Flare(FlareProps),
    Image(ImageProps),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Layer {
    pub id: Id,
    pub name: String,
    pub locked: bool,
    pub visible: bool,
    pub opacity: f32,
    pub blend_mode: BlendMode,
    pub transform: Transform,
    pub payload: LayerKind,
}

impl Layer {
    pub fn new(name: impl Into<String>, payload: LayerKind, transform: Transform) -> Self {
        let blend_mode = match &payload {
            LayerKind::Flare(_) => BlendMode::Screen,
            _ => BlendMode::Normal,
        };
        Self {
            id: new_id(),
            name: name.into(),
            locked: false,
            visible: true,
            opacity: 1.0,
            blend_mode,
            transform,
            payload,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GuideAxis {
    Vertical,
    Horizontal,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Guide {
    pub id: Id,
    pub axis: GuideAxis,
    pub position_px: f32,
    pub locked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GridSettings {
    pub visible: bool,
    pub rule_of_thirds: bool,
    pub safe_margins: bool,
    pub magnet_snap: bool,
    pub snap_threshold_px: f32,
    pub guides: Vec<Guide>,
}

impl Default for GridSettings {
    fn default() -> Self {
        Self {
            visible: false,
            rule_of_thirds: false,
            safe_margins: false,
            magnet_snap: true,
            snap_threshold_px: 10.0,
            guides: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Artboard {
    pub id: Id,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub background: FillStyle,
    pub layers: Vec<Layer>,
}

impl Artboard {
    pub fn new(name: impl Into<String>, width: u32, height: u32) -> Self {
        Self {
            id: new_id(),
            name: name.into(),
            width,
            height,
            background: FillStyle::Solid {
                color: Rgba::new(20, 22, 30, 255),
            },
            layers: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FontSource {
    BuiltIn,
    Downloaded,
    Imported,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FontEntry {
    pub family: String,
    pub category: String,
    pub weights: u8,
    pub source: FontSource,
    pub path: Option<String>,
    pub favorite: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Project {
    pub id: Id,
    pub title: String,
    pub seamless_carousel: bool,
    pub carousel_gap_px: f32,
    pub artboards: Vec<Artboard>,
    pub active_artboard_id: Id,
    pub selected_layer_id: Option<Id>,
    pub zoom: f32,
    pub pan_x: f32,
    pub pan_y: f32,
    pub grid: GridSettings,
    pub fonts: Vec<FontEntry>,
}

impl Default for Project {
    fn default() -> Self {
        let first = Artboard::new("Slide 1", 1080, 1350);
        let first_id = first.id.clone();
        Self {
            id: new_id(),
            title: "Untitled Design".to_string(),
            seamless_carousel: false,
            carousel_gap_px: 48.0,
            artboards: vec![first],
            active_artboard_id: first_id,
            selected_layer_id: None,
            zoom: 1.0,
            pan_x: 0.0,
            pan_y: 0.0,
            grid: GridSettings::default(),
            fonts: vec![
                FontEntry {
                    family: "Inter".to_string(),
                    category: "Modern".to_string(),
                    weights: 9,
                    source: FontSource::BuiltIn,
                    path: None,
                    favorite: true,
                },
                FontEntry {
                    family: "Syne".to_string(),
                    category: "Display".to_string(),
                    weights: 5,
                    source: FontSource::BuiltIn,
                    path: None,
                    favorite: false,
                },
                FontEntry {
                    family: "Bebas Neue".to_string(),
                    category: "Bold".to_string(),
                    weights: 4,
                    source: FontSource::BuiltIn,
                    path: None,
                    favorite: false,
                },
            ],
        }
    }
}
