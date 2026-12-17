//! Stateless `egui-wgpu` UI painter and 4 `WGSL` SDF primitives (`Plane 1..3` consumer).

mod fluent;
mod fonts;
mod painter;
mod sdf_callback;
mod sdf_shaders;

pub use fluent::{FluentLocalizer, UiLocale};
pub use fonts::{FONT_TELEMETRY_MONO, FONT_UI_CASUAL, configure_recursive_fonts};
pub use painter::{PaintFrame, paint_styled_tree};
pub use sdf_callback::{SdfPaintCallback, SdfRenderResources};
pub use sdf_shaders::{SDF_WGSL_SOURCE, SdfShaderKind, SdfUniforms};
