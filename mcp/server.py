#!/usr/bin/env python3
"""AntiGem MCP server for LabCraft Studio Android APK (127.0.0.1:7993)."""

import base64
import json
import os
import urllib.error
import urllib.request
from typing import Any, Optional

from mcp.server.fastmcp import FastMCP

BASE_URL = os.environ.get("LABCRAFT_URL", "http://127.0.0.1:7993").rstrip("/")
mcp = FastMCP("labcraft")


def _http(method: str, path: str, payload: Optional[dict[str, Any]] = None) -> dict[str, Any]:
    data = json.dumps(payload).encode("utf-8") if payload is not None else None
    req = urllib.request.Request(
        f"{BASE_URL}{path}",
        data=data,
        method=method,
        headers={"Content-Type": "application/json"} if data else {},
    )
    try:
        with urllib.request.urlopen(req, timeout=10) as resp:
            return json.loads(resp.read().decode("utf-8"))
    except urllib.error.HTTPError as err:
        return json.loads(err.read().decode("utf-8"))
    except Exception as exc:
        return {"ok": False, "error": f"LabCraft APK unreachable at {BASE_URL}: {exc}"}


def _rpc(method: str, params: Optional[dict[str, Any]] = None) -> dict[str, Any]:
    body: dict[str, Any] = {"method": method}
    if params is not None:
        body["params"] = params
    return _http("POST", "/rpc", body)


@mcp.tool()
def labcraft_status() -> dict[str, Any]:
    """Check LabCraft Studio APK health, active project, artboard count, and selection."""
    return _http("GET", "/status")


@mcp.tool()
def labcraft_get_project() -> dict[str, Any]:
    """Return the full JSON document tree (artboards, layers, guides, fonts)."""
    return _http("GET", "/project")


@mcp.tool()
def labcraft_new_project(
    title: str, width: int = 1080, height: int = 1350, seamless_carousel: bool = False
) -> dict[str, Any]:
    """Create a new project (e.g. 1080x1350 Poster 4:5, 1280x720 YouTube, 1080x1920 Story)."""
    return _rpc(
        "new_project",
        {
            "title": title,
            "width": width,
            "height": height,
            "seamless_carousel": seamless_carousel,
        },
    )


@mcp.tool()
def labcraft_add_artboard(name: str, width: int = 1080, height: int = 1350) -> dict[str, Any]:
    """Add a new artboard/slide to the workspace."""
    return _rpc("add_artboard", {"name": name, "width": width, "height": height})


@mcp.tool()
def labcraft_set_seamless_carousel(enabled: bool) -> dict[str, Any]:
    """Toggle Seamless Carousel Mode (0px gap between artboards)."""
    return _rpc("set_seamless_carousel", {"enabled": enabled})


@mcp.tool()
def labcraft_add_text(
    content: str,
    font_family: str = "Inter",
    font_size: float = 72.0,
    x: float = 540.0,
    y: float = 675.0,
    bold: bool = True,
) -> dict[str, Any]:
    """Add a styled text layer to the active artboard."""
    return _rpc(
        "add_text",
        {
            "text": {
                "content": content,
                "font_family": font_family,
                "font_size": font_size,
                "bold": bold,
                "italic": False,
                "underline": False,
                "align": "center",
                "fill": {"type": "solid", "color": {"r": 255, "g": 255, "b": 255, "a": 255}},
                "curve_angle": 0.0,
                "letter_spacing": 0.0,
                "word_spacing": 0.0,
                "line_spacing": 1.15,
                "padding_left": 8.0,
                "padding_right": 8.0,
                "bg_enabled": False,
                "bg_color": {"r": 10, "g": 132, "b": 255, "a": 220},
                "bg_radius": 12.0,
                "stroke": {"enabled": False, "width": 0.0, "color": {"r": 0, "g": 0, "b": 0, "a": 255}},
                "shadow": {"enabled": False, "color": {"r": 0, "g": 0, "b": 0, "a": 160}, "blur_radius": 12.0, "offset_x": 0.0, "offset_y": 6.0},
                "inner_shadow": {"enabled": False, "color": {"r": 0, "g": 0, "b": 0, "a": 160}, "blur_radius": 8.0, "offset_x": 0.0, "offset_y": 4.0},
                "emboss": {"enabled": False, "light_angle_deg": 45.0, "intensity": 0.7, "ambient_light": 0.5, "specular_hardness": 0.6, "bevel": 4.0},
                "text_3d": {"enabled": False, "mode": "perspective", "depth": 6.0, "darken": 0.35, "oblique_angle_deg": 45.0, "rot_x_deg": 0.0, "rot_y_deg": 0.0, "color": None},
                "reflection_enabled": False,
                "reflection_offset": 8.0,
            },
            "transform": {
                "x": x,
                "y": y,
                "width": 600.0,
                "height": 140.0,
                "rotation_deg": 0.0,
                "scale_x": 1.0,
                "scale_y": 1.0,
            },
        },
    )


@mcp.tool()
def labcraft_add_flare(
    preset: str = "sunbeam",
    x: float = 780.0,
    y: float = 320.0,
    intensity: float = 0.82,
    scale: float = 1.4,
) -> dict[str, Any]:
    """Add an interactive optical lens flare layer."""
    return _rpc(
        "add_flare",
        {
            "flare": {
                "preset": preset,
                "intensity": intensity,
                "scale": scale,
                "angle_deg": 28.0,
                "warmth": 14.0,
                "tint": {"r": 120, "g": 185, "b": 255, "a": 255},
            },
            "transform": {
                "x": x,
                "y": y,
                "width": 520.0,
                "height": 520.0,
                "rotation_deg": 0.0,
                "scale_x": 1.0,
                "scale_y": 1.0,
            },
        },
    )


@mcp.tool()
def labcraft_add_guide(axis: str, position_px: float) -> dict[str, Any]:
    """Add a precision guide line ('vertical' or 'horizontal') at position_px."""
    return _rpc("add_guide", {"axis": axis, "position_px": position_px})


@mcp.tool()
def labcraft_set_layer_lock(layer_id: str, locked: bool) -> dict[str, Any]:
    """Lock or unlock a layer by ID."""
    return _rpc("set_layer_lock", {"layer_id": layer_id, "locked": locked})


@mcp.tool()
def labcraft_undo() -> dict[str, Any]:
    """Undo the last edit."""
    return _rpc("undo")


@mcp.tool()
def labcraft_redo() -> dict[str, Any]:
    """Redo the last undone edit."""
    return _rpc("redo")


@mcp.tool()
def labcraft_export_png(output_path: str) -> dict[str, Any]:
    """Render the active artboard to PNG and save to output_path."""
    res = _http("POST", "/export")
    if not res.get("ok"):
        return res
    png_bytes = base64.b64decode(res["base64_png"])
    os.makedirs(os.path.dirname(os.path.abspath(output_path)), exist_ok=True)
    with open(output_path, "wb") as f:
        f.write(png_bytes)
    return {
        "ok": True,
        "output_path": output_path,
        "width": res["width"],
        "height": res["height"],
        "bytes": len(png_bytes),
    }


@mcp.tool()
def labcraft_rpc(method: str, params_json: str = "{}") -> dict[str, Any]:
    """Execute any raw LabCraft Rust Command JSON payload."""
    params = json.loads(params_json) if params_json.strip() else None
    return _rpc(method, params)


if __name__ == "__main__":
    mcp.run()
