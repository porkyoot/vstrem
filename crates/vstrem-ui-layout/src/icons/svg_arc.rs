//! W3C SVG 1.1 Appendix F.6.5/F.6.6 elliptical arc (`A`/`a`) to cubic Bezier conversion.

use std::f32::consts::{FRAC_PI_2, TAU};

use super::svg_cursor::flatten_cubic;

/// W3C SVG elliptical arc flags (`large-arc-flag` and `sweep-flag`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArcMode {
    /// Small arc (`<= 180 deg`), negative angle direction (`large=false, sweep=false`).
    SmallNegative,
    /// Small arc (`<= 180 deg`), positive angle direction (`large=false, sweep=true`).
    SmallPositive,
    /// Large arc (`>= 180 deg`), negative angle direction (`large=true, sweep=false`).
    LargeNegative,
    /// Large arc (`>= 180 deg`), positive angle direction (`large=true, sweep=true`).
    LargePositive,
}

/// Raw W3C SVG elliptical arc flags (`large-arc-flag` and `sweep-flag`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArcFlags {
    /// Whether the >= 180-degree arc should be chosen.
    pub large_arc: bool,
    /// Whether the arc sweeps in positive angle direction.
    pub sweep: bool,
}

impl ArcMode {
    /// Constructs an [`ArcMode`] from [`ArcFlags`].
    #[must_use]
    pub const fn from_flags(flags: ArcFlags) -> Self {
        match (flags.large_arc, flags.sweep) {
            (false, false) => Self::SmallNegative,
            (false, true) => Self::SmallPositive,
            (true, false) => Self::LargeNegative,
            (true, true) => Self::LargePositive,
        }
    }

    const fn center_sign(self) -> f32 {
        match self {
            Self::SmallNegative | Self::LargePositive => -1.0,
            Self::SmallPositive | Self::LargeNegative => 1.0,
        }
    }

    const fn is_sweep(self) -> bool {
        matches!(self, Self::SmallPositive | Self::LargePositive)
    }
}

/// Decoded SVG `A`/`a` elliptical arc parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SvgArcSpec {
    /// X semi-axis radius.
    pub rx: f32,
    /// Y semi-axis radius.
    pub ry: f32,
    /// X-axis rotation in degrees.
    pub x_axis_rotation_deg: f32,
    /// Combined `large-arc-flag` and `sweep-flag` selector.
    pub mode: ArcMode,
    /// Resolved absolute destination endpoint `[x, y]`.
    pub end: [f32; 2],
}

struct CenterArc {
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    sin_phi: f32,
    cos_phi: f32,
    theta1: f32,
    dtheta: f32,
}

impl CenterArc {
    fn map_point(&self, px: f32, py: f32) -> [f32; 2] {
        [
            self.cos_phi
                .mul_add(self.rx * px, -self.sin_phi * (self.ry * py))
                + self.cx,
            self.sin_phi
                .mul_add(self.rx * px, self.cos_phi * (self.ry * py))
                + self.cy,
        ]
    }

    fn map_vec(&self, dx: f32, dy: f32) -> [f32; 2] {
        [
            self.cos_phi
                .mul_add(self.rx * dx, -self.sin_phi * (self.ry * dy)),
            self.sin_phi
                .mul_add(self.rx * dx, self.cos_phi * (self.ry * dy)),
        ]
    }
}

fn endpoint_to_center(p0: [f32; 2], spec: SvgArcSpec) -> CenterArc {
    let mut rx = spec.rx.abs();
    let mut ry = spec.ry.abs();
    let (sin_phi, cos_phi) = spec.x_axis_rotation_deg.to_radians().sin_cos();
    let dx2 = (p0[0] - spec.end[0]) * 0.5;
    let dy2 = (p0[1] - spec.end[1]) * 0.5;
    let x1p = cos_phi.mul_add(dx2, sin_phi * dy2);
    let y1p = (-sin_phi).mul_add(dx2, cos_phi * dy2);

    let lambda = (x1p * x1p) / (rx * rx) + (y1p * y1p) / (ry * ry);
    if lambda > 1.0 {
        let scale = lambda.sqrt();
        rx *= scale;
        ry *= scale;
    }
    let rx2 = rx * rx;
    let ry2 = ry * ry;
    let x1p2 = x1p * x1p;
    let y1p2 = y1p * y1p;
    let num_head = rx2.mul_add(-y1p2, rx2 * ry2);
    let num = ry2.mul_add(-x1p2, num_head).max(0.0);
    let den = ry2.mul_add(x1p2, rx2 * y1p2).max(1e-12);
    let coef = spec.mode.center_sign() * (num / den).sqrt();
    let cxp = coef * (rx * y1p / ry);
    let cyp = coef * (-ry * x1p / rx);
    let cx = cos_phi.mul_add(cxp, -sin_phi * cyp) + f32::midpoint(p0[0], spec.end[0]);
    let cy = sin_phi.mul_add(cxp, cos_phi * cyp) + f32::midpoint(p0[1], spec.end[1]);

    let (ux, uy) = ((x1p - cxp) / rx, (y1p - cyp) / ry);
    let (vx, vy) = ((-x1p - cxp) / rx, (-y1p - cyp) / ry);
    let theta1 = uy.atan2(ux);
    let mut dtheta = ux.mul_add(vy, -(uy * vx)).atan2(ux.mul_add(vx, uy * vy));
    if !spec.mode.is_sweep() && dtheta > 0.0 {
        dtheta -= TAU;
    } else if spec.mode.is_sweep() && dtheta < 0.0 {
        dtheta += TAU;
    }
    CenterArc {
        cx,
        cy,
        rx,
        ry,
        sin_phi,
        cos_phi,
        theta1,
        dtheta,
    }
}

/// Flattens an SVG elliptical arc from `p0` to `spec.end` into `out` via cubic Bezier subdivisions.
pub fn flatten_elliptical_arc(p0: [f32; 2], spec: SvgArcSpec, out: &mut Vec<[f32; 2]>) {
    if (p0[0] - spec.end[0]).abs() <= 1e-6 && (p0[1] - spec.end[1]).abs() <= 1e-6 {
        return;
    }
    if spec.rx.abs() <= 1e-6 || spec.ry.abs() <= 1e-6 {
        out.push(spec.end);
        return;
    }
    let arc = endpoint_to_center(p0, spec);
    let seg_count =
        vstrem_tokens::f32_to_u32_round_clamped((arc.dtheta.abs() / FRAC_PI_2).ceil(), 16).max(1);
    let step_angle = arc.dtheta / f32::from(u8::try_from(seg_count).unwrap_or(1));
    let alpha = (4.0 / 3.0) * (step_angle * 0.25).tan();
    for idx in 0..seg_count {
        let a0 = f32::from(u8::try_from(idx).unwrap_or(0)).mul_add(step_angle, arc.theta1);
        let a1 = a0 + step_angle;
        let (s0, c0) = a0.sin_cos();
        let (s1, c1) = a1.sin_cos();
        let start_pt = arc.map_point(c0, s0);
        let end_pt = if idx + 1 == seg_count {
            spec.end
        } else {
            arc.map_point(c1, s1)
        };
        let d0 = arc.map_vec(-alpha * s0, alpha * c0);
        let d1 = arc.map_vec(alpha * s1, -alpha * c1);
        let ctrl1 = [start_pt[0] + d0[0], start_pt[1] + d0[1]];
        let ctrl2 = [end_pt[0] + d1[0], end_pt[1] + d1[1]];
        flatten_cubic([start_pt, ctrl1, ctrl2, end_pt], out);
    }
}

#[cfg(test)]
mod tests {
    use super::{ArcFlags, ArcMode, SvgArcSpec, flatten_elliptical_arc};

    #[test]
    fn flattens_semicircles_degenerate_radii_and_scales_small_radii() {
        let mut noop = Vec::new();
        flatten_elliptical_arc(
            [10.0, 10.0],
            SvgArcSpec {
                rx: 20.0,
                ry: 20.0,
                x_axis_rotation_deg: 0.0,
                mode: ArcMode::SmallPositive,
                end: [10.0, 10.0],
            },
            &mut noop,
        );
        assert_eq!(noop, Vec::<[f32; 2]>::new());

        let mut deg = Vec::new();
        flatten_elliptical_arc(
            [0.0, 0.0],
            SvgArcSpec {
                rx: 0.0,
                ry: 10.0,
                x_axis_rotation_deg: 0.0,
                mode: ArcMode::SmallPositive,
                end: [20.0, 0.0],
            },
            &mut deg,
        );
        assert_eq!(deg, vec![[20.0, 0.0]]);

        // Semicircle from (0, 0) to (20, 0) with radius 5 (must scale up to radius 10, midpoint at (10, -10) for sweep=true).
        let mut pts = Vec::new();
        flatten_elliptical_arc(
            [0.0, 0.0],
            SvgArcSpec {
                rx: 5.0,
                ry: 5.0,
                x_axis_rotation_deg: 0.0,
                mode: ArcMode::from_flags(ArcFlags {
                    large_arc: false,
                    sweep: true,
                }),
                end: [20.0, 0.0],
            },
            &mut pts,
        );
        assert_eq!(pts.len(), 16);
        assert!((pts[7][0] - 10.0).abs() < 1e-2 && (pts[7][1] + 10.0).abs() < 1e-2);
        assert_eq!(pts[15], [20.0, 0.0]);
    }
}
