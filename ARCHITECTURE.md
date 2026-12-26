# LabCraft Studio — Architecture & Blueprint

> Apple-inspired, PixelLab-grade mobile graphic design studio built on a **clean Rust core**, **egui/wgpu Android APK**, and **1:1 localhost MCP bridge (`127.0.0.1:7993`)**.

## 1. Visual Design System (`Pro Dark Studio` — from Stitch)
- **Workspace Background**: `#0E0E10` (matte charcoal with subtle dot-grid)
- **Surface / Elevated Panels**: `#131315` / `#1B1B1D` / `#201F21` (`rgba(28, 28, 32, 0.84)` frosted glass)
- **Primary Accent**: `#0A84FF` (Apple Blue)
- **Secondary Accent**: `#5E5CE6`
- **Hairline Borders**: `1px rgba(255, 255, 255, 0.09)`
- **Typography**: `Inter` (SF Pro-style clean sans, tabular numerals for all sliders/coords)
- **Corner Radii**: `26px` sheets, `18px` cards/docks, `999px` capsule pills

### Stitch Screen Reference (`design/`)
1. `01_editor.png` — Main Canvas, Floating Top Bar, Text Inspector Dock (`Style | Effects | 3D | Layout`), 5-Tab Capsule
2. `02_layers.png` — Translucent Layers Sheet (`[Lock] [Eye]`, Opacity, Blend Mode, Duplicate/Front/Back/Merge/Align)
3. `03_home.png` — Studio Home (`Free` badge, subtle AI Quick-Start bar, Canvas Presets, Recent Projects)
4. `04_editor_v2_guides.png` — Pixel Rulers, One-by-One Custom Gridlines (`+ V-Line`, `+ H-Line`), Magnet Snap, Canvas Quick-Lock Pill
5. `05_font_manager.png` — Font Manager (`Library` | `Discover` Free Store | `My Fonts` + `.ttf/.otf/.zip` Import)
6. `06_flare_lighting.png` — Interactive Lens Flare Reticle & Lighting Presets (`Screen`, Intensity, Scale, Angle, Warmth)
7. `07_multi_artboard_carousel.png` — Infinite Zoom (`10%–800%`) & Seamless Multi-Artboard Carousel Mode

---

## 2. Rust Workspace Layout
```
PIXELLAB/
├── ARCHITECTURE.md
├── Cargo.toml
├── .github/workflows/
│   └── android-apk.yml          # Automated arm64-v8a APK build via cargo-ndk
├── crates/
│   ├── labcraft-core/           # Pure Rust document, artboards, layers, guides, fonts, undo/redo, JSON-RPC, RGBA renderer
│   ├── labcraft-bridge/         # Localhost HTTP bridge (127.0.0.1:7993) -> /status, /commands, /project, /rpc, /export
│   └── labcraft-app/            # Android NativeActivity + eframe/egui Apple Pro Dark UI
└── mcp/
    └── server.py                # AntiGem MCP server bridging to 127.0.0.1:7993
```

---

## 3. Single Source of Truth (`Command` -> `Engine::apply`)
Every UI interaction (slider drag, lock toggle, add guide, add flare, add artboard) and every AI MCP call dispatches the **exact same `Command` enum** into `labcraft_core::Engine`:
- **Guaranteed parity**: Anything a designer can tap, AI can execute cleanly via `POST /rpc`.
- **Full Undo/Redo**: Every mutating command snapshots cleanly onto the undo stack.
- **Deterministic headless export**: `labcraft-core` renders PNG/JPG (single slide or full seamless carousel) directly from the document tree.

---

## 4. Localhost MCP Bridge (`127.0.0.1:7993`)
| Endpoint | Method | Purpose |
|---|---|---|
| `/status` | `GET` | Health, app version, active project/artboard/selection summary |
| `/commands` | `GET` | Machine-readable list of supported RPC methods |
| `/project` | `GET` | Full JSON snapshot of current `Project` |
| `/rpc` | `POST` | Execute a `Command` JSON payload (mutates live UI + undo stack) |
| `/export` | `POST` | Render active artboard or all carousel slides to PNG/JPG |
