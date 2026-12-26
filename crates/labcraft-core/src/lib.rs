pub mod command;
pub mod model;
pub mod render;

pub use command::{Command, Engine, RelativePos};
pub use model::*;
pub use render::{export_artboard_png, render_artboard_rgba};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rpc_add_text_guide_flare_and_undo() {
        let mut engine = Engine::default();
        let res = engine
            .apply(Command::AddText {
                text: TextProps {
                    content: "SUMMER DROP".into(),
                    ..TextProps::default()
                },
                transform: None,
            })
            .unwrap();
        let layer_id = res["layer_id"].as_str().unwrap().to_string();
        assert_eq!(engine.active_artboard().unwrap().layers.len(), 1);

        engine
            .apply(Command::SetLayerLock {
                layer_id: layer_id.clone(),
                locked: true,
            })
            .unwrap();
        assert!(engine
            .apply(Command::RelativePosition {
                layer_id,
                position: RelativePos::CenterBoth,
            })
            .is_err());

        engine
            .apply(Command::AddGuide {
                axis: GuideAxis::Vertical,
                position_px: 540.0,
            })
            .unwrap();
        assert_eq!(engine.project.grid.guides.len(), 1);

        engine.apply(Command::Undo).unwrap();
        assert_eq!(engine.project.grid.guides.len(), 0);
    }

    #[test]
    fn export_png_produces_valid_bytes() {
        let mut engine = Engine::default();
        engine
            .apply(Command::AddFlare {
                name: None,
                flare: FlareProps::default(),
                transform: None,
            })
            .unwrap();
        let png = export_artboard_png(engine.active_artboard().unwrap(), &engine.project.fonts).unwrap();
        assert!(png.starts_with(&[0x89, b'P', b'N', b'G']));
    }
}
