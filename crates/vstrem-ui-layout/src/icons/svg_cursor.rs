//! Low-level SVG numeric path cursor and Bezier curve flattener.

pub use super::svg_xml::{SvgViewBox, extract_xml_attr_values, parse_svg_viewbox};

const CURVE_STEPS: u8 = 8;

/// Byte cursor for tokenizing SVG `d="..."` command letters, flags, and scientific-notation numbers.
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

    pub fn next_arc_flag(&mut self) -> Option<bool> {
        self.skip_sep();
        match self.bytes.get(self.idx)? {
            b'0' => {
                self.idx += 1;
                Some(false)
            }
            b'1' => {
                self.idx += 1;
                Some(true)
            }
            _ => None,
        }
    }

    fn consume_exponent(&mut self) {
        let saved = self.idx;
        if !matches!(self.bytes.get(self.idx), Some(b'e' | b'E')) {
            return;
        }
        self.idx += 1;
        if matches!(self.bytes.get(self.idx), Some(b'+' | b'-')) {
            self.idx += 1;
        }
        let exp_start = self.idx;
        while self.bytes.get(self.idx).is_some_and(u8::is_ascii_digit) {
            self.idx += 1;
        }
        if self.idx == exp_start {
            self.idx = saved;
        }
    }

    pub fn next_f32(&mut self) -> Option<f32> {
        self.skip_sep();
        let start = self.idx;
        if matches!(self.bytes.get(self.idx), Some(b'+' | b'-')) {
            self.idx += 1;
        }
        let mut seen_dot = false;
        let mut seen_digit = false;
        while let Some(&b) = self.bytes.get(self.idx) {
            if b.is_ascii_digit() {
                seen_digit = true;
                self.idx += 1;
            } else if b == b'.' && !seen_dot {
                seen_dot = true;
                self.idx += 1;
            } else {
                break;
            }
        }
        if !seen_digit {
            self.idx = start;
            return None;
        }
        self.consume_exponent();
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
    use super::{PathCursor, flatten_cubic, flatten_quad};

    #[test]
    fn tokenizes_scientific_notation_and_arc_flags() {
        let mut cur = PathCursor::new("M+1e1-2.05e1,3025E-2 012");
        assert!(cur.has_more());
        assert_eq!(cur.take_cmd(), Some(b'M'));
        assert_eq!(cur.next_pair(), Some([10.0, -20.5]));
        assert_eq!(cur.next_f32(), Some(30.25));
        assert_eq!(cur.next_arc_flag(), Some(false));
        assert_eq!(cur.next_arc_flag(), Some(true));
        assert!(cur.next_arc_flag().is_none());

        let mut trail_e = PathCursor::new("12eZ");
        assert_eq!(trail_e.next_f32(), Some(12.0));
        assert_eq!(trail_e.take_cmd(), Some(b'e'));
        assert_eq!(trail_e.take_cmd(), Some(b'Z'));
        assert!(!trail_e.has_more());
        assert!(PathCursor::new("+").next_f32().is_none());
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
