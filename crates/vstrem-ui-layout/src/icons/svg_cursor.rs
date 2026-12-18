//! Low-level SVG path numeric cursor and Bezier curve flattener.

const CURVE_STEPS: u8 = 8;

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

/// Extracts `viewBox="x y w h"` from an SVG document, falling back to Material Symbols `0 -960 960 960`.
#[must_use]
pub fn parse_svg_viewbox(svg: &str) -> SvgViewBox {
    let Some(rest) = svg.split("viewBox=\"").nth(1) else {
        return SvgViewBox::default();
    };
    let Some(val) = rest.split('"').next() else {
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

/// Byte cursor for tokenizing SVG `d="..."` command letters and floating-point numbers.
pub struct PathCursor<'a> {
    bytes: &'a [u8],
    idx: usize,
}

impl<'a> PathCursor<'a> {
    pub const fn new(d: &'a str) -> Self {
        Self {
            bytes: d.as_bytes(),
            idx: 0,
        }
    }

    pub const fn has_more(&self) -> bool {
        self.idx < self.bytes.len()
    }

    pub fn take_cmd(&mut self) -> Option<u8> {
        self.skip_sep();
        let cmd = self
            .bytes
            .get(self.idx)
            .copied()
            .filter(u8::is_ascii_alphabetic)?;
        self.idx += 1;
        Some(cmd)
    }

    fn skip_sep(&mut self) {
        while let Some(&b) = self.bytes.get(self.idx) {
            if b.is_ascii_whitespace() || b == b',' {
                self.idx += 1;
            } else {
                break;
            }
        }
    }

    pub fn next_f32(&mut self) -> Option<f32> {
        self.skip_sep();
        let start = self.idx;
        if matches!(self.bytes.get(self.idx), Some(b'+' | b'-')) {
            self.idx += 1;
        }
        let mut seen_dot = false;
        while let Some(&b) = self.bytes.get(self.idx) {
            if b.is_ascii_digit() {
                self.idx += 1;
            } else if b == b'.' && !seen_dot {
                seen_dot = true;
                self.idx += 1;
            } else {
                break;
            }
        }
        if self.idx == start {
            return None;
        }
        std::str::from_utf8(&self.bytes[start..self.idx])
            .ok()?
            .parse::<f32>()
            .ok()
    }

    pub fn next_pair(&mut self) -> Option<[f32; 2]> {
        Some([self.next_f32()?, self.next_f32()?])
    }
}

/// Flattens a quadratic Bezier `(p0, ctrl, end)` into `out`.
pub fn flatten_quad(p0: [f32; 2], ctrl: [f32; 2], end: [f32; 2], out: &mut Vec<[f32; 2]>) {
    for step in 1..=CURVE_STEPS {
        let t = f32::from(step) / f32::from(CURVE_STEPS);
        let omt = 1.0 - t;
        let x = (omt * omt).mul_add(p0[0], (2.0 * omt * t).mul_add(ctrl[0], t * t * end[0]));
        let y = (omt * omt).mul_add(p0[1], (2.0 * omt * t).mul_add(ctrl[1], t * t * end[1]));
        out.push([x, y]);
    }
}

/// Flattens a cubic Bezier `[p0, c1, c2, end]` into `out`.
pub fn flatten_cubic(pts: [[f32; 2]; 4], out: &mut Vec<[f32; 2]>) {
    let [p0, c1, c2, end] = pts;
    for step in 1..=CURVE_STEPS {
        let t = f32::from(step) / f32::from(CURVE_STEPS);
        let omt = 1.0 - t;
        let x = (omt * omt * omt).mul_add(
            p0[0],
            (3.0 * omt * omt * t).mul_add(
                c1[0],
                (3.0 * omt * t * t).mul_add(c2[0], t * t * t * end[0]),
            ),
        );
        let y = (omt * omt * omt).mul_add(
            p0[1],
            (3.0 * omt * omt * t).mul_add(
                c1[1],
                (3.0 * omt * t * t).mul_add(c2[1], t * t * t * end[1]),
            ),
        );
        out.push([x, y]);
    }
}

#[cfg(test)]
mod tests {
    use super::{PathCursor, SvgViewBox, flatten_cubic, flatten_quad, parse_svg_viewbox};

    #[test]
    fn parses_viewbox_and_tokenizes_packed_svg_numbers() {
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
            parse_svg_viewbox(r#"<svg viewBox="0 0 0 100">"#),
            SvgViewBox::default()
        );
        assert_eq!(
            parse_svg_viewbox(r#"<svg viewBox="0 0 100 0">"#),
            SvgViewBox::default()
        );
        let mut cur = PathCursor::new("M+10-20.5,30.25");
        assert!(cur.has_more());
        assert_eq!(cur.take_cmd(), Some(b'M'));
        assert_eq!(cur.next_pair(), Some([10.0, -20.5]));
        assert_eq!(cur.next_f32(), Some(30.25));
        assert!(!cur.has_more());
        assert!(cur.next_f32().is_none());
    }

    #[test]
    fn flattens_quad_and_cubic_beziers_accurately() {
        let mut q = Vec::new();
        flatten_quad([0.0, 0.0], [0.5, 1.0], [1.0, 0.0], &mut q);
        assert_eq!(q.len(), 8);
        assert!((q[1][0] - 0.25).abs() < 1e-5 && (q[1][1] - 0.375).abs() < 1e-5);
        assert!((q[3][0] - 0.5).abs() < 1e-5 && (q[3][1] - 0.5).abs() < 1e-5);
        assert!((q[7][0] - 1.0).abs() < 1e-5 && (q[7][1] - 0.0).abs() < 1e-5);

        let mut c = Vec::new();
        flatten_cubic([[0.0, 0.0], [0.2, 1.0], [0.8, 1.0], [1.0, 0.0]], &mut c);
        assert_eq!(c.len(), 8);
        assert!((c[1][0] - 0.2125).abs() < 1e-4 && (c[1][1] - 0.5625).abs() < 1e-4);
        assert!((c[3][0] - 0.5).abs() < 1e-5 && (c[3][1] - 0.75).abs() < 1e-5);
        assert!((c[7][0] - 1.0).abs() < 1e-5 && (c[7][1] - 0.0).abs() < 1e-5);
    }
}
