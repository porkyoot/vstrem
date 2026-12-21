//! Stateless `egui-wgpu` UI painter and 4 `WGSL` SDF primitives (`Plane 1..3` consumer).

mod atom_controls;
mod atom_icons;
mod atom_media_painter;
mod atom_painter;
mod box_painter;
mod checker_mask;
mod cielab_geom;
mod cielab_picker;
mod cielab_swatch;
pub mod color_bridge;
mod events;
mod face_mesh_contours;
mod face_mesh_painter;
mod fonts;
mod foundations;
pub mod hit_geometry;
mod icon_assets;
mod live_pip_painter;
mod m3_badges_chips;
mod m3_shapes;
mod material_icons;
mod molecule_painter;
mod nav_rail_painter;
mod nav_rail_slots;
mod orbital_sphere_painter;
mod organism_painter;
mod painter;
mod painter_interact;
mod painter_interact_widgets;
mod png_snapshot;
mod png_wgpu;
mod sdf_callback;
mod sdf_shaders;
mod sdf_uniforms;
mod segmented_chip_painter;
mod segmented_painter;
mod shape_crop;
mod slider_ghost;
mod slider_molecule;
mod slider_tracks;
mod slider_vertical;
mod spring_curve_painter;
mod stage_guides_painter;
mod stage_viewport_painter;
mod staging_bar_painter;
pub mod storybook;
mod telemetry_badge;
mod tui_header_painter;
mod tui_terminal_painter;
mod tui_toolbar_painter;

pub use crate::png_encode::encode_rgba_png;
pub use color_bridge::{
    lab_color32, theme_color32, theme_color32_alpha, theme_color32_opaque, white_alpha_color32,
};
pub use events::{
    CamdDebugOverlay, CamdDebugView, PaintFrame, UiInteractionEvent, ViewportTextures,
};
pub use fonts::{FONT_TELEMETRY_MONO, FONT_UI_CASUAL, configure_recursive_fonts};
pub use foundations::paint_foundations_showcase;
pub use hit_geometry::{
    NavRailSlotRects, compute_nav_rail_rects, compute_segmented_rects, hit_test_nav_rail,
    hit_test_segmented_group,
};
pub use material_icons::{
    fetch_material_symbol_svg, fetch_material_symbols_catalog, material_symbol_cdn_url,
    try_paint_material_symbol,
};
pub use painter::{is_occluded_by_chrome, paint_styled_region, paint_styled_tree};
pub use png_snapshot::{HeadlessUiRenderer, SnapshotConfig};
pub use sdf_callback::{SdfPaintCallback, SdfRenderResources};
pub use sdf_shaders::{SDF_WGSL_SOURCE, SdfShaderKind, SdfUniforms};
pub use vstrem_i18n::{FluentLocalizer, UiLocale};
