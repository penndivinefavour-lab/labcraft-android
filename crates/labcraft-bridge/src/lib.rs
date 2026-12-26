use std::io::Read;
use std::sync::{Arc, Mutex};
use std::thread;

use base64::Engine as _;
use labcraft_core::{export_artboard_png, Engine};
use serde_json::json;
use tiny_http::{Header, Method, Response, Server};

pub const DEFAULT_PORT: u16 = 7993;

fn json_response(status: u16, body: serde_json::Value) -> Response<std::io::Cursor<Vec<u8>>> {
    let bytes = serde_json::to_vec(&body).unwrap_or_else(|_| b"{}".to_vec());
    let header = Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap();
    Response::from_data(bytes)
        .with_status_code(status)
        .with_header(header)
}

pub fn spawn_bridge(engine: Arc<Mutex<Engine>>, port: u16) -> Result<(), String> {
    let addr = format!("127.0.0.1:{port}");
    let server = Server::http(&addr).map_err(|e| format!("Failed to bind {addr}: {e}"))?;
    log::info!("LabCraft MCP bridge listening on http://{addr}");

    thread::spawn(move || {
        for mut req in server.incoming_requests() {
            let url = req.url().to_string();
            let method = req.method().clone();

            let resp = match (method, url.as_str()) {
                (Method::Get, "/status") => {
                    let eng = engine.lock().unwrap();
                    let ab = eng.active_artboard();
                    json_response(
                        200,
                        json!({
                            "ok": true,
                            "app": "LabCraft Studio",
                            "version": env!("CARGO_PKG_VERSION"),
                            "port": port,
                            "project_id": eng.project.id,
                            "title": eng.project.title,
                            "artboard_count": eng.project.artboards.len(),
                            "active_artboard_id": eng.project.active_artboard_id,
                            "layer_count": ab.map(|a| a.layers.len()).unwrap_or(0),
                            "selected_layer_id": eng.project.selected_layer_id,
                            "seamless_carousel": eng.project.seamless_carousel,
                            "zoom": eng.project.zoom,
                        }),
                    )
                }
                (Method::Get, "/commands") => json_response(200, Engine::supported_commands()),
                (Method::Get, "/project") => {
                    let eng = engine.lock().unwrap();
                    json_response(200, serde_json::to_value(&eng.project).unwrap_or(json!({})))
                }
                (Method::Post, "/rpc") => {
                    let mut body = String::new();
                    if let Err(e) = req.as_reader().read_to_string(&mut body) {
                        json_response(400, json!({ "ok": false, "error": e.to_string() }))
                    } else {
                        let mut eng = engine.lock().unwrap();
                        match eng.handle_rpc_str(&body) {
                            Ok(val) => json_response(200, val),
                            Err(err) => json_response(400, json!({ "ok": false, "error": err })),
                        }
                    }
                }
                (Method::Post, "/export") => {
                    let eng = engine.lock().unwrap();
                    match eng.active_artboard() {
                        Some(ab) => match export_artboard_png(ab, &eng.project.fonts) {
                            Ok(png) => {
                                let b64 = base64::engine::general_purpose::STANDARD.encode(&png);
                                json_response(
                                    200,
                                    json!({
                                        "ok": true,
                                        "artboard_id": ab.id,
                                        "width": ab.width,
                                        "height": ab.height,
                                        "mime_type": "image/png",
                                        "base64_png": b64,
                                    }),
                                )
                            }
                            Err(e) => json_response(500, json!({ "ok": false, "error": e })),
                        },
                        None => json_response(404, json!({ "ok": false, "error": "No active artboard" })),
                    }
                }
                _ => json_response(404, json!({ "ok": false, "error": "Not found" })),
            };

            let _ = req.respond(resp);
        }
    });

    Ok(())
}
