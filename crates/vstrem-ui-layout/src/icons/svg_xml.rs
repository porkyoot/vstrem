//! Pure SVG `viewBox` and quoted XML attribute extractor (`"` and `'`).

/// Normalized SVG `viewBox` rectangle `(min_x, min_y, width, height)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SvgViewBox {
    /// Minimum X coordinate.
    pub min_x: f32,
    /// Minimum Y coordinate.
    pub min_y: f32,
    /// Box width.
    pub width: f32,
    /// Box height.
    pub height: f32,
}

impl Default for SvgViewBox {
    fn default() -> Self {
        Self {
            min_x: 0.0,
            min_y: -960.0,
            width: 960.0,
            height: 960.0,
        }
    }
}

fn skip_ascii_ws(bytes: &[u8], mut idx: usize) -> usize {
    while bytes.get(idx).is_some_and(u8::is_ascii_whitespace) {
        idx += 1;
    }
    idx
}

fn read_quoted_attr_at(xml: &str, after_name: usize) -> Option<(&str, usize)> {
    let bytes = xml.as_bytes();
    let eq_idx = skip_ascii_ws(bytes, after_name);
    if bytes.get(eq_idx).copied() != Some(b'=') {
        return None;
    }
    let q_idx = skip_ascii_ws(bytes, eq_idx + 1);
    let quote = bytes
        .get(q_idx)
        .copied()
        .filter(|&b| b == b'"' || b == b'\'')?;
    let start = q_idx + 1;
    let rel_end = bytes[start..].iter().position(|&b| b == quote)?;
    let end = start + rel_end;
    Some((&xml[start..end], end + 1))
}

/// Extracts all XML attribute values matching `attr_name` enclosed in either `"` or `'`.
#[must_use]
pub fn extract_xml_attr_values<'a>(xml: &'a str, attr_name: &str) -> Vec<&'a str> {
    let bytes = xml.as_bytes();
    let name_b = attr_name.as_bytes();
    let mut out = Vec::new();
    let mut i = 1;
    while i + name_b.len() < bytes.len() {
        if bytes[i - 1].is_ascii_whitespace()
            && &bytes[i..i + name_b.len()] == name_b
            && let Some((val, next_i)) = read_quoted_attr_at(xml, i + name_b.len())
        {
            out.push(val);
            i = next_i.max(1);
            continue;
        }
        i += 1;
    }
    out
}

/// Extracts `viewBox="x y w h"` (or single-quoted) from an SVG document, falling back to `0 -960 960 960`.
#[must_use]
pub fn parse_svg_viewbox(svg: &str) -> SvgViewBox {
    let Some(&val) = extract_xml_attr_values(svg, "viewBox").first() else {
        return SvgViewBox::default();
    };
    let nums: Vec<f32> = val
        .split(|c: char| c.is_ascii_whitespace() || c == ',')
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse::<f32>().ok())
        .collect();
    if nums.len() == 4 && nums[2] > 0.0 && nums[3] > 0.0 {
        SvgViewBox {
            min_x: nums[0],
            min_y: nums[1],
            width: nums[2],
            height: nums[3],
        }
    } else {
        SvgViewBox::default()
    }
}

#[cfg(test)]
mod tests {
    use super::{SvgViewBox, extract_xml_attr_values, parse_svg_viewbox};

    #[test]
    fn parses_double_and_single_quoted_viewbox_and_attributes() {
        assert_eq!(
            parse_svg_viewbox(r#"<svg viewBox="10,-20,200,100">"#),
            SvgViewBox {
                min_x: 10.0,
                min_y: -20.0,
                width: 200.0,
                height: 100.0,
            }
        );
        assert_eq!(
            parse_svg_viewbox("<svg viewBox = '5 15 80 40'>"),
            SvgViewBox {
                min_x: 5.0,
                min_y: 15.0,
                width: 80.0,
                height: 40.0,
            }
        );
        assert_eq!(
            parse_svg_viewbox(r#"<svg viewBox="0 0 0 100">"#),
            SvgViewBox::default()
        );
        assert_eq!(
            parse_svg_viewbox(r#"<svg viewBox="0 0 100 0">"#),
            SvgViewBox::default()
        );
        assert_eq!(
            extract_xml_attr_values("<svg data-d='no' d='M1 2' d=\"M3 4\"/>", "d"),
            vec!["M1 2", "M3 4"]
        );
    }
}
