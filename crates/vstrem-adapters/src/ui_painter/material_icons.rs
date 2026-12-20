//! Offline Material Symbols SVG loader, in-memory raster cache, and tinted `egui` renderer.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use egui::{
    Color32, ColorImage, CornerRadius, FontId, Id, Pos2, Rect, Stroke, StrokeKind, TextureHandle,
    TextureOptions, Vec2,
};
use vstrem_ui_layout::{MaterialSymbolSpec, rasterize_svg_alpha};
use vstrem_ui_theme::ResolvedWidgetStyle;

use super::box_painter::to_color32;
use super::icon_assets::{embedded_catalog_names, lookup_embedded_svg};

const ICON_RASTER_PX: usize = 64;

fn alpha_cache() -> &'static Mutex<HashMap<String, Vec<u8>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Vec<u8>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Resolves a parameterized Material Symbol SVG from compile-time embedded `assets/icons/`.
#[must_use]
pub fn fetch_material_symbol_svg(spec: &MaterialSymbolSpec) -> Option<String> {
    let rel = spec.cache_rel_path()?;
    lookup_embedded_svg(&rel, spec.style.slug(), &spec.name).map(str::to_owned)
}

/// Returns the deterministic offline list of all embedded Material Symbols names.
#[must_use]
pub fn fetch_material_symbols_catalog() -> Vec<String> {
    embedded_catalog_names()
}

fn alpha_to_color_image(alpha: &[u8], size: usize) -> ColorImage {
    let mut pixels = Vec::with_capacity(alpha.len());
    for &a in alpha {
        pixels.push(Color32::from_rgba_unmultiplied(255, 255, 255, a));
    }
    ColorImage::new([size, size], pixels)
}

fn rasterize_cached(key: &str, svg: &str) -> Vec<u8> {
    if let Ok(guard) = alpha_cache().lock()
        && let Some(cached) = guard.get(key)
    {
        return cached.clone();
    }
    let alpha = rasterize_svg_alpha(svg, ICON_RASTER_PX);
    if let Ok(mut guard) = alpha_cache().lock() {
        guard.insert(key.to_owned(), alpha.clone());
    }
    alpha
}

fn load_or_get_texture(ctx: &egui::Context, spec: &MaterialSymbolSpec) -> Option<TextureHandle> {
    let key = spec.cache_rel_path()?;
    let id = Id::NULL.with(("vstrem_material_symbol", &key));
    if let Some(handle) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return Some(handle);
    }
    let svg = lookup_embedded_svg(&key, spec.style.slug(), &spec.name)?;
    let alpha = rasterize_cached(&key, svg);
    let image = alpha_to_color_image(&alpha, ICON_RASTER_PX);
    let handle = ctx.load_texture(key, image, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, handle.clone()));
    Some(handle)
}

/// Paints an embedded Material Symbol tinted with `color` inside `rect`.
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

fn paint_symbol_caption(
    painter: &egui::Painter,
    rect: Rect,
    spec: &MaterialSymbolSpec,
    fg: Color32,
) {
    let caption = format!(
        "{}\n{} · {}",
        spec.name,
        spec.style.slug(),
        spec.axes_segment()
    );
    let mut job = egui::text::LayoutJob {
        halign: egui::Align::Center,
        ..Default::default()
    };
    job.append(
        &caption,
        0.0,
        egui::TextFormat {
            font_id: FontId::monospace(9.0),
            color: fg,
            line_height: Some(13.5),
            ..Default::default()
        },
    );
    let galley = painter.ctx().fonts_mut(|f| f.layout_job(job));
    painter.with_clip_rect(rect.shrink(4.0)).galley(
        Pos2::new(rect.center().x, rect.max.y - 34.0),
        galley,
        fg,
    );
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
        tracing::debug!(name = %spec.name, "material_symbol_not_embedded");
    }
    paint_symbol_caption(painter, rect, spec, fg);
}

#[cfg(test)]
mod tests {
    use vstrem_ui_layout::{IconGlyph, MaterialSymbolSpec, rasterize_svg_alpha};

    use super::{
        alpha_to_color_image, fetch_material_symbol_svg, fetch_material_symbols_catalog,
        rasterize_cached,
    };

    #[test]
    fn resolves_all_embedded_icon_glyphs_and_rasterizes_offline() {
        let catalog = fetch_material_symbols_catalog();
        assert!(catalog.contains(&"videocam".to_owned()));
        assert!(catalog.contains(&"rocket_launch".to_owned()));

        let all_glyphs = [
            IconGlyph::Camera,
            IconGlyph::Avatar,
            IconGlyph::Face,
            IconGlyph::Ambiance,
            IconGlyph::PropsFx,
            IconGlyph::System,
            IconGlyph::Minus,
            IconGlyph::Plus,
            IconGlyph::Check,
            IconGlyph::Chevron,
            IconGlyph::Play,
            IconGlyph::Pause,
            IconGlyph::Discard,
            IconGlyph::Commit,
            IconGlyph::ThemeMode,
            IconGlyph::AspectRatio,
            IconGlyph::Wind,
            IconGlyph::Light,
            IconGlyph::Particles,
        ];
        for glyph in all_glyphs {
            let spec = MaterialSymbolSpec::from_glyph(glyph, true);
            let svg = fetch_material_symbol_svg(&spec);
            assert!(svg.is_some(), "missing embedded SVG for {glyph:?}");
        }

        let svg = r#"<svg viewBox="0 -960 960 960"><path d="M240-200h480v-560H240v560Z"/></svg>"#;
        let alpha = rasterize_svg_alpha(svg, 16);
        let img = alpha_to_color_image(&alpha, 16);
        assert_eq!(img.resolution(), [16, 16]);
        assert!(img.pixels().iter().any(|c| c.a() > 200));

        let cached = rasterize_cached("test/rect", svg);
        assert_eq!(cached.len(), 64 * 64);
    }
}
