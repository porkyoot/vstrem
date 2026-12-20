//! Pure 3D triangle-list primitive builders and CIELAB token palette for `GizmoPass`.

use std::f32::consts::TAU;

use bytemuck::{Pod, Zeroable};
use glam::{Quat, Vec3};
use vstrem_tokens::{LabColor, PaletteTokens};

/// GPU vertex for `GizmoPass` and attached 3D prop primitives (`wgsl/gizmo.wgsl`).
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct GizmoVertex {
    /// World-space vertex position in meters.
    pub position: [f32; 3],
    /// Premultiplied linear RGBA color resolved from CIELAB tokens.
    pub color: [f32; 4],
}

/// Canonical 3D gizmo color palette resolved from `tokens/palette.cielab.toml`.
#[derive(Debug, Clone, Copy)]
pub struct GizmoPalette {
    /// `gizmo_x` (`#dc322f` red).
    pub x: [f32; 4],
    /// `gizmo_y` (`#859900` green).
    pub y: [f32; 4],
    /// `gizmo_z` (`#268bd2` blue).
    pub z: [f32; 4],
    /// Solarized `primary` (`#2aa198` cyan).
    pub cyan: [f32; 4],
    /// Solarized `tertiary` (`#d33682` magenta).
    pub magenta: [f32; 4],
}

impl GizmoPalette {
    /// Resolves the canonical Solarized CIELAB gizmo colors into linear premultiplied RGBA.
    #[must_use]
    pub fn from_embedded_tokens() -> Self {
        let p = PaletteTokens::embedded().map(|t| t.solarized_dark);
        let fallback = vstrem_tokens::TelemetryTokens::solarized_dark();
        p.map_or_else(
            |_| Self {
                x: lab_rgba(fallback.error, 0.96),
                y: lab_rgba(fallback.info, 0.96),
                z: lab_rgba(fallback.debug, 0.96),
                cyan: lab_rgba(fallback.debug, 0.92),
                magenta: lab_rgba(fallback.warn, 0.95),
            },
            |dark| Self {
                x: lab_rgba(dark.gizmo_x, 0.96),
                y: lab_rgba(dark.gizmo_y, 0.96),
                z: lab_rgba(dark.gizmo_z, 0.96),
                cyan: lab_rgba(dark.primary, 0.92),
                magenta: lab_rgba(dark.tertiary, 0.95),
            },
        )
    }
}

fn lab_rgba(lab: LabColor, alpha: f32) -> [f32; 4] {
    let lin = lab.to_linear_srgb();
    [lin.r * alpha, lin.g * alpha, lin.b * alpha, alpha]
}

fn ortho_basis(axis: Vec3) -> (Vec3, Vec3) {
    let up = if axis.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    let u = axis.cross(up).normalize_or_zero();
    let v = axis.cross(u).normalize_or_zero();
    (u, v)
}

/// Stateful triangle-list accumulator for crisp 3D gizmo beams, rings, arrows, and proxies.
pub struct GizmoMeshBuilder {
    verts: Vec<GizmoVertex>,
    color: [f32; 4],
}

impl GizmoMeshBuilder {
    /// Starts an empty builder with initial `color`.
    #[must_use]
    pub const fn new(color: [f32; 4]) -> Self {
        Self {
            verts: Vec::new(),
            color,
        }
    }

    /// Sets the active vertex color for subsequent primitives.
    pub const fn set_color(&mut self, color: [f32; 4]) {
        self.color = color;
    }

    /// Consumes the builder and returns the accumulated triangle vertices.
    #[must_use]
    pub fn finish(self) -> Vec<GizmoVertex> {
        self.verts
    }

    fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3) {
        for p in [a, b, c] {
            self.verts.push(GizmoVertex {
                position: p.to_array(),
                color: self.color,
            });
        }
    }

    /// Appends a crisp 3D beam (crossed ribbon prism) from `a` to `b`.
    pub fn beam(&mut self, a: Vec3, b: Vec3, radius: f32) {
        let dir = (b - a).normalize_or_zero();
        if dir == Vec3::ZERO || radius <= 0.0 {
            return;
        }
        let (u, v) = ortho_basis(dir);
        for off in [u * radius, v * radius] {
            self.tri(a - off, b - off, b + off);
            self.tri(a - off, b + off, a + off);
        }
    }

    /// Appends a closed 32-segment 3D ring around `center` orthogonal to `normal`.
    pub fn ring(&mut self, center: Vec3, normal: Vec3, radius: f32) {
        let n = normal.normalize_or_zero();
        if n == Vec3::ZERO || radius <= 0.0 {
            return;
        }
        let (u, v) = ortho_basis(n);
        let segs: u16 = 32;
        let tube = (radius * 0.035).clamp(0.005, 0.014);
        for i in 0..segs {
            let a0 = TAU * f32::from(i) / f32::from(segs);
            let a1 = TAU * f32::from(i + 1) / f32::from(segs);
            let p0 = center + (u * a0.cos() + v * a0.sin()) * radius;
            let p1 = center + (u * a1.cos() + v * a1.sin()) * radius;
            self.beam(p0, p1, tube);
        }
    }

    /// Appends a 3D translation/direction arrow from `origin` along `dir` of length `len`.
    pub fn arrow(&mut self, origin: Vec3, dir: Vec3, len: f32) {
        let d = dir.normalize_or_zero();
        if d == Vec3::ZERO || len <= 0.0 {
            return;
        }
        let shaft_end = origin + d * (len * 0.80);
        let tip = origin + d * len;
        self.beam(origin, shaft_end, (len * 0.035).clamp(0.007, 0.016));
        let (u, v) = ortho_basis(d);
        let hr = (len * 0.12).clamp(0.02, 0.05);
        let pts = [
            shaft_end + u * hr,
            shaft_end + v * hr,
            shaft_end - u * hr,
            shaft_end - v * hr,
        ];
        for i in 0..4 {
            self.tri(pts[i], pts[(i + 1) % 4], tip);
        }
    }

    /// Appends a 3D octahedron centered at `center` with `rotation` and `radius`.
    pub fn octahedron(&mut self, center: Vec3, rotation: Quat, radius: f32) {
        if radius <= 0.0 {
            return;
        }
        let px = center + rotation * (Vec3::X * radius);
        let nx = center - rotation * (Vec3::X * radius);
        let py = center + rotation * (Vec3::Y * radius);
        let ny = center - rotation * (Vec3::Y * radius);
        let pz = center + rotation * (Vec3::Z * radius);
        let nz = center - rotation * (Vec3::Z * radius);
        let ring = [px, pz, nx, nz];
        for i in 0..4 {
            let a = ring[i];
            let b = ring[(i + 1) % 4];
            self.tri(a, b, py);
            self.tri(b, a, ny);
        }
    }

    /// Appends a 12-edge wireframe box centered at `center` with `half_extents`.
    pub fn wire_box(&mut self, center: Vec3, half_extents: Vec3) {
        let h = half_extents;
        let c = [
            center + Vec3::new(-h.x, -h.y, -h.z),
            center + Vec3::new(h.x, -h.y, -h.z),
            center + Vec3::new(h.x, -h.y, h.z),
            center + Vec3::new(-h.x, -h.y, h.z),
            center + Vec3::new(-h.x, h.y, -h.z),
            center + Vec3::new(h.x, h.y, -h.z),
            center + Vec3::new(h.x, h.y, h.z),
            center + Vec3::new(-h.x, h.y, h.z),
        ];
        let edges = [
            (0, 1),
            (1, 2),
            (2, 3),
            (3, 0),
            (4, 5),
            (5, 6),
            (6, 7),
            (7, 4),
            (0, 4),
            (1, 5),
            (2, 6),
            (3, 7),
        ];
        for (i, j) in edges {
            self.beam(c[i], c[j], 0.006);
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::{Quat, Vec3};

    use super::{GizmoMeshBuilder, GizmoPalette};

    #[test]
    fn builder_emits_finite_triangles_with_token_colors() {
        let pal = GizmoPalette::from_embedded_tokens();
        let mut b = GizmoMeshBuilder::new(pal.cyan);
        b.beam(Vec3::ZERO, Vec3::Y, 0.01);
        b.set_color(pal.z);
        b.ring(Vec3::ZERO, Vec3::Z, 0.25);
        b.set_color(pal.x);
        b.arrow(Vec3::ZERO, Vec3::X, 0.3);
        b.set_color(pal.magenta);
        b.octahedron(Vec3::Y, Quat::IDENTITY, 0.1);
        b.set_color(pal.y);
        b.wire_box(Vec3::Y, Vec3::splat(0.2));
        let verts = b.finish();
        assert!(!verts.is_empty());
        assert_eq!(verts.len() % 3, 0);
        assert!(
            verts
                .iter()
                .all(|v| v.position.iter().all(|c| c.is_finite()))
        );
    }
}
