//! Stateless `egui-wgpu` UI painter and 4 `WGSL` SDF primitives (`Plane 1..3` consumer).

mod atom_controls;
mod atom_icons;
mod atom_media_painter;
mod atom_painter;
mod box_painter;
mod cielab_geom;
mod cielab_picker;
mod events;
mod fonts;
mod foundations;
mod icon_assets;
mod m3_badges_chips;
mod m3_shapes;
mod material_icons;
mod molecule_painter;
mod nav_rail_painter;
mod organism_painter;
mod painter;
mod painter_interact;
mod png_encode;
mod png_snapshot;
mod png_wgpu;
mod sdf_callback;
mod sdf_shaders;
mod segmented_chip_painter;
mod segmented_painter;
mod shape_crop;
mod slider_ghost;
mod slider_molecule;
mod slider_tracks;
mod slider_vertical;
mod stage_guides_painter;
mod stage_viewport_painter;
mod staging_bar_painter;
pub mod storybook;
mod telemetry_badge;
mod tui_terminal_painter;
mod tui_toolbar_painter;

pub use events::{PaintFrame, UiInteractionEvent, ViewportTextures};
pub use fonts::{FONT_TELEMETRY_MONO, FONT_UI_CASUAL, configure_recursive_fonts};
pub use foundations::paint_foundations_showcase;
pub use material_icons::{
    fetch_material_symbol_svg, fetch_material_symbols_catalog, try_paint_material_symbol,
};
pub use painter::{paint_styled_region, paint_styled_tree};
pub use png_encode::encode_rgba_png;
pub use png_snapshot::{HeadlessUiRenderer, SnapshotConfig};
pub use sdf_callback::{SdfPaintCallback, SdfRenderResources};
pub use sdf_shaders::{SDF_WGSL_SOURCE, SdfShaderKind, SdfUniforms};
pub use vstrem_i18n::{FluentLocalizer, UiLocale};
