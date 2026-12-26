use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::model::*;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RelativePos {
    Left,
    CenterH,
    Right,
    Top,
    CenterV,
    Bottom,
    CenterBoth,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "method", content = "params", rename_all = "snake_case")]
pub enum Command {
    NewProject {
        title: String,
        width: u32,
        height: u32,
        #[serde(default)]
        seamless_carousel: bool,
    },
    SetZoom {
        zoom: f32,
        pan_x: Option<f32>,
        pan_y: Option<f32>,
    },
    AddArtboard {
        name: String,
        width: u32,
        height: u32,
    },
    DuplicateArtboard {
        artboard_id: Id,
    },
    SetActiveArtboard {
        artboard_id: Id,
    },
    SetSeamlessCarousel {
        enabled: bool,
    },
    SetBackground {
        artboard_id: Option<Id>,
        fill: FillStyle,
    },
    AddText {
        text: TextProps,
        transform: Option<Transform>,
    },
    UpdateText {
        layer_id: Id,
        text: TextProps,
    },
    AddShape {
        name: Option<String>,
        shape: ShapeProps,
        transform: Option<Transform>,
    },
    AddFlare {
        name: Option<String>,
        flare: FlareProps,
        transform: Option<Transform>,
    },
    AddImage {
        name: String,
        image: ImageProps,
        transform: Option<Transform>,
    },
    SelectLayer {
        layer_id: Option<Id>,
    },
    SetTransform {
        layer_id: Id,
        transform: Transform,
    },
    RelativePosition {
        layer_id: Id,
        position: RelativePos,
    },
    SetLayerLock {
        layer_id: Id,
        locked: bool,
    },
    SetLayerVisible {
        layer_id: Id,
        visible: bool,
    },
    SetLayerOpacity {
        layer_id: Id,
        opacity: f32,
    },
    SetLayerBlend {
        layer_id: Id,
        blend_mode: BlendMode,
    },
    DuplicateLayer {
        layer_id: Id,
    },
    MoveLayerZ {
        layer_id: Id,
        to_index: usize,
    },
    DeleteLayer {
        layer_id: Id,
    },
    ToggleGrid {
        visible: bool,
    },
    SetGridOptions {
        rule_of_thirds: Option<bool>,
        safe_margins: Option<bool>,
        magnet_snap: Option<bool>,
    },
    AddGuide {
        axis: GuideAxis,
        position_px: f32,
    },
    MoveGuide {
        guide_id: Id,
        position_px: f32,
    },
    RemoveGuide {
        guide_id: Id,
    },
    ClearGuides,
    RegisterFont {
        font: FontEntry,
    },
    Undo,
    Redo,
}

#[derive(Debug)]
pub struct Engine {
    pub project: Project,
    undo_stack: Vec<Project>,
    redo_stack: Vec<Project>,
    max_history: usize,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new(Project::default())
    }
}

impl Engine {
    pub fn new(project: Project) -> Self {
        Self {
            project,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            max_history: 64,
        }
    }

    fn push_undo(&mut self) {
        if self.undo_stack.len() >= self.max_history {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(self.project.clone());
        self.redo_stack.clear();
    }

    pub fn active_artboard(&self) -> Option<&Artboard> {
        self.project
            .artboards
            .iter()
            .find(|a| a.id == self.project.active_artboard_id)
    }

    fn active_artboard_mut(&mut self) -> Option<&mut Artboard> {
        let id = self.project.active_artboard_id.clone();
        self.project.artboards.iter_mut().find(|a| a.id == id)
    }

    fn find_layer_mut(&mut self, layer_id: &str) -> Option<&mut Layer> {
        for ab in &mut self.project.artboards {
            if let Some(layer) = ab.layers.iter_mut().find(|l| l.id == layer_id) {
                return Some(layer);
            }
        }
        None
    }

    pub fn apply(&mut self, cmd: Command) -> Result<Value, String> {
        match cmd {
            Command::Undo => {
                let prev = self.undo_stack.pop().ok_or("Nothing to undo")?;
                self.redo_stack.push(self.project.clone());
                self.project = prev;
                return Ok(json!({ "ok": true, "undo_depth": self.undo_stack.len() }));
            }
            Command::Redo => {
                let next = self.redo_stack.pop().ok_or("Nothing to redo")?;
                self.undo_stack.push(self.project.clone());
                self.project = next;
                return Ok(json!({ "ok": true, "redo_depth": self.redo_stack.len() }));
            }
            Command::SelectLayer { layer_id } => {
                self.project.selected_layer_id = layer_id.clone();
                return Ok(json!({ "ok": true, "selected_layer_id": layer_id }));
            }
            Command::SetZoom { zoom, pan_x, pan_y } => {
                self.project.zoom = zoom.clamp(0.1, 8.0);
                if let Some(px) = pan_x {
                    self.project.pan_x = px;
                }
                if let Some(py) = pan_y {
                    self.project.pan_y = py;
                }
                return Ok(json!({ "ok": true, "zoom": self.project.zoom }));
            }
            _ => {}
        }

        self.push_undo();

        match cmd {
            Command::NewProject {
                title,
                width,
                height,
                seamless_carousel,
            } => {
                let mut proj = Project::default();
                proj.title = title;
                proj.seamless_carousel = seamless_carousel;
                if let Some(ab) = proj.artboards.first_mut() {
                    ab.width = width.max(64);
                    ab.height = height.max(64);
                }
                self.project = proj;
                Ok(json!({ "ok": true, "project_id": self.project.id }))
            }
            Command::AddArtboard {
                name,
                width,
                height,
            } => {
                let ab = Artboard::new(name, width.max(64), height.max(64));
                let id = ab.id.clone();
                self.project.artboards.push(ab);
                self.project.active_artboard_id = id.clone();
                Ok(json!({ "ok": true, "artboard_id": id }))
            }
            Command::DuplicateArtboard { artboard_id } => {
                let src = self
                    .project
                    .artboards
                    .iter()
                    .find(|a| a.id == artboard_id)
                    .cloned()
                    .ok_or("Artboard not found")?;
                let mut copy = src;
                copy.id = new_id();
                copy.name = format!("{} Copy", copy.name);
                for l in &mut copy.layers {
                    l.id = new_id();
                }
                let id = copy.id.clone();
                self.project.artboards.push(copy);
                self.project.active_artboard_id = id.clone();
                Ok(json!({ "ok": true, "artboard_id": id }))
            }
            Command::SetActiveArtboard { artboard_id } => {
                if !self.project.artboards.iter().any(|a| a.id == artboard_id) {
                    return Err("Artboard not found".into());
                }
                self.project.active_artboard_id = artboard_id.clone();
                Ok(json!({ "ok": true, "active_artboard_id": artboard_id }))
            }
            Command::SetSeamlessCarousel { enabled } => {
                self.project.seamless_carousel = enabled;
                self.project.carousel_gap_px = if enabled { 0.0 } else { 48.0 };
                Ok(json!({ "ok": true, "seamless_carousel": enabled }))
            }
            Command::SetBackground { artboard_id, fill } => {
                let target_id = artboard_id.unwrap_or_else(|| self.project.active_artboard_id.clone());
                let ab = self
                    .project
                    .artboards
                    .iter_mut()
                    .find(|a| a.id == target_id)
                    .ok_or("Artboard not found")?;
                ab.background = fill;
                Ok(json!({ "ok": true }))
            }
            Command::AddText { text, transform } => {
                let label = text.content.chars().take(24).collect::<String>();
                let ab = self.active_artboard_mut().ok_or("No active artboard")?;
                let mut tf = transform.unwrap_or_default();
                if tf.x == 540.0 && ab.width != 1080 {
                    tf.x = ab.width as f32 * 0.5;
                    tf.y = ab.height as f32 * 0.5;
                }
                let layer = Layer::new(label, LayerKind::Text(text), tf);
                let id = layer.id.clone();
                ab.layers.push(layer);
                self.project.selected_layer_id = Some(id.clone());
                Ok(json!({ "ok": true, "layer_id": id }))
            }
            Command::UpdateText { layer_id, text } => {
                let layer = self.find_layer_mut(&layer_id).ok_or("Layer not found")?;
                match &mut layer.payload {
                    LayerKind::Text(existing) => {
                        *existing = text;
                        Ok(json!({ "ok": true, "layer_id": layer_id }))
                    }
                    _ => Err("Layer is not a text layer".into()),
                }
            }
            Command::AddShape {
                name,
                shape,
                transform,
            } => {
                let ab = self.active_artboard_mut().ok_or("No active artboard")?;
                let tf = transform.unwrap_or(Transform {
                    x: ab.width as f32 * 0.5,
                    y: ab.height as f32 * 0.5,
                    width: 280.0,
                    height: 280.0,
                    ..Transform::default()
                });
                let layer = Layer::new(
                    name.unwrap_or_else(|| "Shape".to_string()),
                    LayerKind::Shape(shape),
                    tf,
                );
                let id = layer.id.clone();
                ab.layers.push(layer);
                self.project.selected_layer_id = Some(id.clone());
                Ok(json!({ "ok": true, "layer_id": id }))
            }
            Command::AddFlare {
                name,
                flare,
                transform,
            } => {
                let ab = self.active_artboard_mut().ok_or("No active artboard")?;
                let tf = transform.unwrap_or(Transform {
                    x: ab.width as f32 * 0.72,
                    y: ab.height as f32 * 0.28,
                    width: 520.0,
                    height: 520.0,
                    ..Transform::default()
                });
                let layer = Layer::new(
                    name.unwrap_or_else(|| "Lens Flare".to_string()),
                    LayerKind::Flare(flare),
                    tf,
                );
                let id = layer.id.clone();
                ab.layers.push(layer);
                self.project.selected_layer_id = Some(id.clone());
                Ok(json!({ "ok": true, "layer_id": id }))
            }
            Command::AddImage {
                name,
                image,
                transform,
            } => {
                let ab = self.active_artboard_mut().ok_or("No active artboard")?;
                let tf = transform.unwrap_or(Transform {
                    x: ab.width as f32 * 0.5,
                    y: ab.height as f32 * 0.5,
                    width: ab.width as f32 * 0.6,
                    height: ab.height as f32 * 0.6,
                    ..Transform::default()
                });
                let layer = Layer::new(name, LayerKind::Image(image), tf);
                let id = layer.id.clone();
                ab.layers.push(layer);
                self.project.selected_layer_id = Some(id.clone());
                Ok(json!({ "ok": true, "layer_id": id }))
            }
            Command::SetTransform {
                layer_id,
                transform,
            } => {
                let layer = self.find_layer_mut(&layer_id).ok_or("Layer not found")?;
                if layer.locked {
                    return Err("Layer is locked".into());
                }
                layer.transform = transform;
                Ok(json!({ "ok": true }))
            }
            Command::RelativePosition { layer_id, position } => {
                let ab = self.active_artboard().ok_or("No active artboard")?;
                let (w, h) = (ab.width as f32, ab.height as f32);
                let layer = self.find_layer_mut(&layer_id).ok_or("Layer not found")?;
                if layer.locked {
                    return Err("Layer is locked".into());
                }
                let half_w = layer.transform.width * 0.5;
                let half_h = layer.transform.height * 0.5;
                match position {
                    RelativePos::Left => layer.transform.x = half_w,
                    RelativePos::CenterH => layer.transform.x = w * 0.5,
                    RelativePos::Right => layer.transform.x = w - half_w,
                    RelativePos::Top => layer.transform.y = half_h,
                    RelativePos::CenterV => layer.transform.y = h * 0.5,
                    RelativePos::Bottom => layer.transform.y = h - half_h,
                    RelativePos::CenterBoth => {
                        layer.transform.x = w * 0.5;
                        layer.transform.y = h * 0.5;
                    }
                }
                Ok(json!({ "ok": true, "x": layer.transform.x, "y": layer.transform.y }))
            }
            Command::SetLayerLock { layer_id, locked } => {
                let layer = self.find_layer_mut(&layer_id).ok_or("Layer not found")?;
                layer.locked = locked;
                Ok(json!({ "ok": true, "locked": locked }))
            }
            Command::SetLayerVisible { layer_id, visible } => {
                let layer = self.find_layer_mut(&layer_id).ok_or("Layer not found")?;
                layer.visible = visible;
                Ok(json!({ "ok": true, "visible": visible }))
            }
            Command::SetLayerOpacity { layer_id, opacity } => {
                let layer = self.find_layer_mut(&layer_id).ok_or("Layer not found")?;
                layer.opacity = opacity.clamp(0.0, 1.0);
                Ok(json!({ "ok": true, "opacity": layer.opacity }))
            }
            Command::SetLayerBlend {
                layer_id,
                blend_mode,
            } => {
                let layer = self.find_layer_mut(&layer_id).ok_or("Layer not found")?;
                layer.blend_mode = blend_mode;
                Ok(json!({ "ok": true }))
            }
            Command::DuplicateLayer { layer_id } => {
                let ab = self.active_artboard_mut().ok_or("No active artboard")?;
                let idx = ab
                    .layers
                    .iter()
                    .position(|l| l.id == layer_id)
                    .ok_or("Layer not found")?;
                let mut copy = ab.layers[idx].clone();
                copy.id = new_id();
                copy.name = format!("{} Copy", copy.name);
                copy.transform.x += 24.0;
                copy.transform.y += 24.0;
                let id = copy.id.clone();
                ab.layers.insert(idx + 1, copy);
                self.project.selected_layer_id = Some(id.clone());
                Ok(json!({ "ok": true, "layer_id": id }))
            }
            Command::MoveLayerZ { layer_id, to_index } => {
                let ab = self.active_artboard_mut().ok_or("No active artboard")?;
                let from = ab
                    .layers
                    .iter()
                    .position(|l| l.id == layer_id)
                    .ok_or("Layer not found")?;
                let layer = ab.layers.remove(from);
                let target = to_index.min(ab.layers.len());
                ab.layers.insert(target, layer);
                Ok(json!({ "ok": true }))
            }
            Command::DeleteLayer { layer_id } => {
                let ab = self.active_artboard_mut().ok_or("No active artboard")?;
                let before = ab.layers.len();
                ab.layers.retain(|l| l.id != layer_id);
                if ab.layers.len() == before {
                    return Err("Layer not found".into());
                }
                if self.project.selected_layer_id.as_deref() == Some(&layer_id) {
                    self.project.selected_layer_id = None;
                }
                Ok(json!({ "ok": true }))
            }
            Command::ToggleGrid { visible } => {
                self.project.grid.visible = visible;
                Ok(json!({ "ok": true, "visible": visible }))
            }
            Command::SetGridOptions {
                rule_of_thirds,
                safe_margins,
                magnet_snap,
            } => {
                if let Some(v) = rule_of_thirds {
                    self.project.grid.rule_of_thirds = v;
                }
                if let Some(v) = safe_margins {
                    self.project.grid.safe_margins = v;
                }
                if let Some(v) = magnet_snap {
                    self.project.grid.magnet_snap = v;
                }
                Ok(json!({ "ok": true }))
            }
            Command::AddGuide { axis, position_px } => {
                let guide = Guide {
                    id: new_id(),
                    axis,
                    position_px,
                    locked: false,
                };
                let id = guide.id.clone();
                self.project.grid.visible = true;
                self.project.grid.guides.push(guide);
                Ok(json!({ "ok": true, "guide_id": id }))
            }
            Command::MoveGuide {
                guide_id,
                position_px,
            } => {
                let g = self
                    .project
                    .grid
                    .guides
                    .iter_mut()
                    .find(|g| g.id == guide_id)
                    .ok_or("Guide not found")?;
                if g.locked {
                    return Err("Guide is locked".into());
                }
                g.position_px = position_px;
                Ok(json!({ "ok": true }))
            }
            Command::RemoveGuide { guide_id } => {
                self.project.grid.guides.retain(|g| g.id != guide_id);
                Ok(json!({ "ok": true }))
            }
            Command::ClearGuides => {
                self.project.grid.guides.clear();
                Ok(json!({ "ok": true }))
            }
            Command::RegisterFont { font } => {
                let family = font.family.clone();
                if !self.project.fonts.iter().any(|f| f.family == family) {
                    self.project.fonts.push(font);
                }
                Ok(json!({ "ok": true, "family": family }))
            }
            Command::Undo | Command::Redo | Command::SelectLayer { .. } | Command::SetZoom { .. } => {
                unreachable!()
            }
        }
    }

    pub fn handle_rpc_str(&mut self, json_str: &str) -> Result<Value, String> {
        let cmd: Command =
            serde_json::from_str(json_str).map_err(|e| format!("Invalid RPC payload: {e}"))?;
        self.apply(cmd)
    }

    pub fn supported_commands() -> Value {
        json!([
            "new_project", "set_zoom", "add_artboard", "duplicate_artboard",
            "set_active_artboard", "set_seamless_carousel", "set_background",
            "add_text", "update_text", "add_shape", "add_flare", "add_image",
            "select_layer", "set_transform", "relative_position",
            "set_layer_lock", "set_layer_visible", "set_layer_opacity", "set_layer_blend",
            "duplicate_layer", "move_layer_z", "delete_layer",
            "toggle_grid", "set_grid_options", "add_guide", "move_guide",
            "remove_guide", "clear_guides", "register_font", "undo", "redo"
        ])
    }
}
