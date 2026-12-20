//! Pure Material Symbols icon specification, SVG path parser, and anti-aliased rasterizer.

mod axes;
mod rasterize;
mod svg_arc;
mod svg_cursor;
mod svg_path;
mod svg_xml;
mod symbol_spec;

pub use axes::{
    MaterialSymbolGrade, MaterialSymbolOpticalSize, MaterialSymbolStyle, MaterialSymbolWeight,
    glyph_to_material_name, material_name_to_glyph,
};
pub use rasterize::{rasterize_contours_alpha, rasterize_svg_alpha};
pub use svg_cursor::{SvgViewBox, parse_svg_viewbox};
pub use svg_path::{extract_svg_paths, parse_svg_path_contours};
pub use symbol_spec::{MaterialIconNode, MaterialSymbolSpec};
