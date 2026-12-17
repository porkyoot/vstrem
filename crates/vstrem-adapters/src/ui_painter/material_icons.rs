//! Dynamic Google Material Symbols web fetcher, disk cache, and tinted `egui` texture renderer.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Mutex, OnceLock};

use egui::{
    Align2, Color32, ColorImage, CornerRadius, FontId, Id, Pos2, Rect, Stroke, StrokeKind,
    TextureHandle, TextureOptions, Vec2,
};
use vstrem_ui_layout::{MaterialSymbolSpec, rasterize_svg_alpha};
use vstrem_ui_theme::ResolvedWidgetStyle;

use super::box_painter::to_color32;

const ICON_RASTER_PX: usize = 64;
const CATALOG_URL: &str =
    "https://fonts.google.com/metadata/icons?key=material_symbols&incomplete=true";

fn svg_cache() -> &'static Mutex<HashMap<String, Option<String>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Option<String>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn cache_root() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CACHE_HOME")
        && !xdg.is_empty()
    {
        return PathBuf::from(xdg).join("vstrem/material-symbols");
    }
    if let Ok(home) = std::env::var("HOME")
        && !home.is_empty()
    {
        return PathBuf::from(home).join(".cache/vstrem/material-symbols");
    }
    PathBuf::from("/tmp/vstrem-material-symbols")
}

fn download_text(url: &str) -> Option<String> {
    let out = Command::new("curl")
        .args(["-fsSL", "--max-time", "4", url])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8(out.stdout).ok()
}

fn write_cache_file(path: &std::path::Path, content: &str) {
    if let Some(parent) = path.parent()
        && let Err(err) = std::fs::create_dir_all(parent)
    {
        tracing::warn!(?path, %err, "material_icon_cache_mkdir_failed");
        return;
    }
    if let Err(err) = std::fs::write(path, content) {
        tracing::warn!(?path, %err, "material_icon_cache_write_failed");
    }
}

/// Dynamically retrieves a parameterized Google Material Symbols SVG (memory -> disk -> HTTPS CDN).
#[must_use]
pub fn fetch_material_symbol_svg(spec: &MaterialSymbolSpec) -> Option<String> {
    let rel = spec.cache_rel_path()?;
    if let Ok(guard) = svg_cache().lock()
        && let Some(cached) = guard.get(&rel)
    {
        return cached.clone();
    }
    let disk_path = cache_root().join(&rel);
    if let Ok(svg) = std::fs::read_to_string(&disk_path)
        && svg.contains("<svg")
    {
        if let Ok(mut guard) = svg_cache().lock() {
            guard.insert(rel, Some(svg.clone()));
        }
        return Some(svg);
    }
    let url = spec.cdn_url()?;
    let fetched = download_text(&url).filter(|s| s.contains("<svg") && s.contains("<path"));
    if let Some(ref svg) = fetched {
        write_cache_file(&disk_path, svg);
    }
    if let Ok(mut guard) = svg_cache().lock() {
        guard.insert(rel, fetched.clone());
    }
    fetched
}

/// Dynamically fetches the full list of official Material Symbols names from Google Fonts metadata.
#[must_use]
pub fn fetch_material_symbols_catalog() -> Vec<String> {
    let disk_path = cache_root().join("catalog.json");
    let raw = std::fs::read_to_string(&disk_path)
        .ok()
        .or_else(|| {
            let body = download_text(CATALOG_URL)?;
            let cleaned = body.trim_start_matches(")]}'").trim_start().to_owned();
            write_cache_file(&disk_path, &cleaned);
            Some(cleaned)
        })
        .unwrap_or_default();
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return Vec::new();
    };
    val.get("icons")
        .and_then(serde_json::Value::as_array)
        .map_or_default(|arr| {
            arr.iter()
                .filter_map(|item| item.get("name").and_then(serde_json::Value::as_str))
                .map(str::to_owned)
                .collect()
        })
}

fn alpha_to_color_image(alpha: &[u8], size: usize) -> ColorImage {
    let mut pixels = Vec::with_capacity(alpha.len());
    for &a in alpha {
        pixels.push(Color32::from_rgba_unmultiplied(255, 255, 255, a));
    }
    ColorImage::new([size, size], pixels)
}

fn load_or_get_texture(ctx: &egui::Context, spec: &MaterialSymbolSpec) -> Option<TextureHandle> {
    let key = spec.cache_rel_path()?;
    let id = Id::NULL.with(("vstrem_material_symbol", &key));
    if let Some(handle) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return Some(handle);
    }
    let svg = fetch_material_symbol_svg(spec)?;
    let alpha = rasterize_svg_alpha(&svg, ICON_RASTER_PX);
    let image = alpha_to_color_image(&alpha, ICON_RASTER_PX);
    let handle = ctx.load_texture(key, image, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, handle.clone()));
    Some(handle)
}

/// Paints a dynamically fetched & parameterized Material Symbol tinted with `color` inside `rect`.
#[must_use]
pub fn try_paint_material_symbol(
    painter: &egui::Painter,
    rect: Rect,
    spec: &MaterialSymbolSpec,
    color: Color32,
) -> bool {
    let Some(tex) = load_or_get_texture(painter.ctx(), spec) else {
        return false;
    };
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    painter.image(tex.id(), rect, uv, color);
    true
}

/// Paints a Showcase card for a [`vstrem_ui_layout::MaterialIconNode`] with its parameter caption.
pub fn paint_material_icon_card(
    painter: &egui::Painter,
    rect: Rect,
    spec: &MaterialSymbolSpec,
    style: &ResolvedWidgetStyle,
) {
    let rounding = CornerRadius::same(16);
    let border = style
        .border
        .map_or(Stroke::NONE, |b| Stroke::new(1.0, to_color32(b, 1.0)));
    painter.rect(
        rect,
        rounding,
        to_color32(style.background, style.opacity),
        border,
        StrokeKind::Inside,
    );
    if let Some(halo) = style.focus_halo {
        painter.rect_stroke(
            rect.expand(halo.width_px + 1.0),
            rounding,
            Stroke::new(halo.width_px, to_color32(halo.color, 1.0)),
            StrokeKind::Outside,
        );
    }
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.center().x, rect.min.y + 32.0),
        Vec2::splat(36.0),
    );
    let fg = to_color32(style.foreground, style.opacity);
    if !try_paint_material_symbol(painter, icon_rect, spec, fg) {
        tracing::debug!(name = %spec.name, "material_symbol_unavailable_offline");
    }
    let caption = format!(
        "{}\n{} · {}",
        spec.name,
        spec.style.slug(),
        spec.axes_segment()
    );
    painter.with_clip_rect(rect.shrink(4.0)).text(
        Pos2::new(rect.center().x, rect.max.y - 18.0),
        Align2::CENTER_CENTER,
        caption,
        FontId::monospace(8.5),
        fg,
    );
}

#[cfg(test)]
mod tests {
    use super::{alpha_to_color_image, cache_root};
    use vstrem_ui_layout::rasterize_svg_alpha;

    #[test]
    fn converts_rasterized_svg_alpha_to_white_tinted_color_image() {
        let svg = r#"<svg viewBox="0 -960 960 960"><path d="M240-200h480v-560H240v560Z"/></svg>"#;
        let alpha = rasterize_svg_alpha(svg, 16);
        let img = alpha_to_color_image(&alpha, 16);
        assert_eq!(img.resolution(), [16, 16]);
        assert!(img.pixels().iter().any(|c| c.a() > 200));
        assert!(!cache_root().as_os_str().is_empty());
    }
}
