//! Pure SVG `<path d="...">` extractor and contour parser for Material Symbols.

use super::svg_arc::{ArcFlags, ArcMode, SvgArcSpec, flatten_elliptical_arc};
use super::svg_cursor::{
    PathCursor, SvgViewBox, extract_xml_attr_values, flatten_cubic, flatten_quad,
};

/// Extracts all `<path d="...">` (double- or single-quoted) attribute strings from an SVG document.
#[must_use]
pub fn extract_svg_paths(svg: &str) -> Vec<&str> {
    extract_xml_attr_values(svg, "d")
}

struct PathState {
    cur: [f32; 2],
    start: [f32; 2],
    last_cubic_ctrl: Option<[f32; 2]>,
    last_quad_ctrl: Option<[f32; 2]>,
    contours: Vec<Vec<[f32; 2]>>,
    active: Vec<[f32; 2]>,
}

impl PathState {
    const fn new() -> Self {
        Self {
            cur: [0.0, 0.0],
            start: [0.0, 0.0],
            last_cubic_ctrl: None,
            last_quad_ctrl: None,
            contours: Vec::new(),
            active: Vec::new(),
        }
    }

    const fn clear_ctrls(&mut self) {
        self.last_cubic_ctrl = None;
        self.last_quad_ctrl = None;
    }

    fn finish_contour(&mut self) {
        if self.active.len() >= 3 {
            self.contours.push(std::mem::take(&mut self.active));
        } else {
            self.active.clear();
        }
    }

    const fn resolve(&self, pt: [f32; 2], rel: bool) -> [f32; 2] {
        if rel {
            [self.cur[0] + pt[0], self.cur[1] + pt[1]]
        } else {
            pt
        }
    }

    fn reflect(&self, prev_ctrl: Option<[f32; 2]>) -> [f32; 2] {
        prev_ctrl.map_or(self.cur, |prev| {
            [
                2.0_f32.mul_add(self.cur[0], -prev[0]),
                2.0_f32.mul_add(self.cur[1], -prev[1]),
            ]
        })
    }

    fn step_linear(&mut self, cmd: u8, cur: &mut PathCursor<'_>) -> bool {
        let rel = cmd.is_ascii_lowercase();
        match cmd.to_ascii_uppercase() {
            b'M' | b'L' => {
                let Some(raw) = cur.next_pair() else {
                    return false;
                };
                let pt = self.resolve(raw, rel);
                if cmd.eq_ignore_ascii_case(&b'M') {
                    self.finish_contour();
                    self.start = pt;
                }
                self.cur = pt;
                self.active.push(pt);
                self.clear_ctrls();
                true
            }
            b'H' => {
                let Some(x) = cur.next_f32() else {
                    return false;
                };
                self.cur[0] = if rel { self.cur[0] + x } else { x };
                self.active.push(self.cur);
                self.clear_ctrls();
                true
            }
            b'V' => {
                let Some(y) = cur.next_f32() else {
                    return false;
                };
                self.cur[1] = if rel { self.cur[1] + y } else { y };
                self.active.push(self.cur);
                self.clear_ctrls();
                true
            }
            _ => false,
        }
    }

    fn step_curve_or_arc(&mut self, cmd: u8, cur: &mut PathCursor<'_>) -> bool {
        let rel = cmd.is_ascii_lowercase();
        match cmd.to_ascii_uppercase() {
            b'Q' | b'T' => {
                let ctrl = if cmd.eq_ignore_ascii_case(&b'Q') {
                    let Some(c) = cur.next_pair() else {
                        return false;
                    };
                    self.resolve(c, rel)
                } else {
                    self.reflect(self.last_quad_ctrl)
                };
                let Some(end_raw) = cur.next_pair() else {
                    return false;
                };
                let end = self.resolve(end_raw, rel);
                flatten_quad(self.cur, ctrl, end, &mut self.active);
                self.cur = end;
                self.last_quad_ctrl = Some(ctrl);
                self.last_cubic_ctrl = None;
                true
            }
            b'C' | b'S' => {
                let c1 = if cmd.eq_ignore_ascii_case(&b'C') {
                    let Some(c) = cur.next_pair() else {
                        return false;
                    };
                    self.resolve(c, rel)
                } else {
                    self.reflect(self.last_cubic_ctrl)
                };
                let (Some(c2_raw), Some(end_raw)) = (cur.next_pair(), cur.next_pair()) else {
                    return false;
                };
                let c2 = self.resolve(c2_raw, rel);
                let end = self.resolve(end_raw, rel);
                flatten_cubic([self.cur, c1, c2, end], &mut self.active);
                self.cur = end;
                self.last_cubic_ctrl = Some(c2);
                self.last_quad_ctrl = None;
                true
            }
            b'A' => self.step_arc(rel, cur),
            _ => false,
        }
    }

    fn step_arc(&mut self, rel: bool, cur: &mut PathCursor<'_>) -> bool {
        let (Some([rx, ry]), Some(rot)) = (cur.next_pair(), cur.next_f32()) else {
            return false;
        };
        let (Some(large_arc), Some(sweep)) = (cur.next_arc_flag(), cur.next_arc_flag()) else {
            return false;
        };
        let Some(end_raw) = cur.next_pair() else {
            return false;
        };
        let end = self.resolve(end_raw, rel);
        let spec = SvgArcSpec {
            rx,
            ry,
            x_axis_rotation_deg: rot,
            mode: ArcMode::from_flags(ArcFlags { large_arc, sweep }),
            end,
        };
        flatten_elliptical_arc(self.cur, spec, &mut self.active);
        self.cur = end;
        self.clear_ctrls();
        true
    }
}

const fn next_implicit_cmd(cmd: u8) -> u8 {
    match cmd {
        b'M' => b'L',
        b'm' => b'l',
        other => other,
    }
}

/// Parses an SVG path `d` attribute into closed contours normalized into `[0.0, 1.0]^2` via `vb`.
#[must_use]
pub fn parse_svg_path_contours(d: &str, vb: SvgViewBox) -> Vec<Vec<[f32; 2]>> {
    let mut cur = PathCursor::new(d);
    let mut state = PathState::new();
    let mut active_cmd = 0_u8;
    while cur.has_more() {
        if let Some(cmd) = cur.take_cmd() {
            active_cmd = cmd;
            if matches!(cmd, b'Z' | b'z') {
                state.cur = state.start;
                state.finish_contour();
                state.clear_ctrls();
                continue;
            }
        }
        if !(state.step_linear(active_cmd, &mut cur)
            || state.step_curve_or_arc(active_cmd, &mut cur))
        {
            break;
        }
        active_cmd = next_implicit_cmd(active_cmd);
    }
    state.finish_contour();
    state
        .contours
        .into_iter()
        .map(|poly| {
            poly.into_iter()
                .map(|[x, y]| [(x - vb.min_x) / vb.width, (y - vb.min_y) / vb.height])
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{extract_svg_paths, parse_svg_path_contours};
    use crate::icons::svg_cursor::parse_svg_viewbox;

    #[test]
    fn parses_real_material_symbol_svg_path_into_unit_contours() {
        let svg = r#"<svg height="24" viewBox="0 -960 960 960" width="24"><path d="M240-200h120v-240h240v240h120v-360L480-740 240-560v360Zm-80 80v-480l320-240 320 240v480H520v-240h-80v240H160Z"/></svg>"#;
        let vb = parse_svg_viewbox(svg);
        assert!((vb.width - 960.0).abs() < f32::EPSILON);
        let paths = extract_svg_paths(svg);
        assert_eq!(paths.len(), 1);
        let contours = parse_svg_path_contours(paths[0], vb);
        assert_eq!(contours.len(), 2);
        for c in &contours {
            assert!(c.len() >= 4);
            for &[u, v] in c {
                assert!((0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v));
            }
        }
    }
}
