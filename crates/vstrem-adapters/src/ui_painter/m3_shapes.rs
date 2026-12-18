//! Deterministic concave polygon ear-clipping triangulation for M3 Expressive shapes.

use egui::epaint::{Mesh, Vertex};
use egui::{Color32, Pos2, TextureId};

fn cross(a: Pos2, b: Pos2, c: Pos2) -> f32 {
    (b.y - a.y).mul_add(-(c.x - a.x), (b.x - a.x) * (c.y - a.y))
}

fn signed_area(pts: &[Pos2]) -> f32 {
    let n = pts.len();
    let mut area = 0.0_f32;
    for i in 0..n {
        let p0 = pts[i];
        let p1 = pts[(i + 1) % n];
        area += p1.x.mul_add(-p0.y, p0.x * p1.y);
    }
    area * 0.5
}

fn point_in_triangle(p: Pos2, tri: [Pos2; 3], ccw: bool) -> bool {
    let eps = -1e-4;
    let [a, b, c] = tri;
    let s1 = cross(a, b, p);
    let s2 = cross(b, c, p);
    let s3 = cross(c, a, p);
    if ccw {
        s1 >= eps && s2 >= eps && s3 >= eps
    } else {
        s1 <= -eps && s2 <= -eps && s3 <= -eps
    }
}

fn dedup_close_points(pts: &[Pos2]) -> Vec<Pos2> {
    let mut out: Vec<Pos2> = Vec::with_capacity(pts.len());
    for &p in pts {
        if out.last().is_none_or(|&prev| prev.distance_sq(p) > 1e-6) {
            out.push(p);
        }
    }
    if out.len() > 2
        && out
            .first()
            .is_some_and(|&f| out.last().is_some_and(|&l| f.distance_sq(l) <= 1e-6))
    {
        out.pop();
    }
    out
}

fn is_ear(pts: &[Pos2], ring: &[usize], pos: usize, ccw: bool) -> bool {
    let m = ring.len();
    let i_prev = ring[(pos + m - 1) % m];
    let i_curr = ring[pos];
    let i_next = ring[(pos + 1) % m];
    let a = pts[i_prev];
    let b = pts[i_curr];
    let c = pts[i_next];
    let turn = cross(a, b, c);
    let is_convex = if ccw { turn > 1e-6 } else { turn < -1e-6 };
    if !is_convex {
        return false;
    }
    for (k, &idx) in ring.iter().enumerate() {
        if k == (pos + m - 1) % m || k == pos || k == (pos + 1) % m {
            continue;
        }
        if point_in_triangle(pts[idx], [a, b, c], ccw) {
            return false;
        }
    }
    true
}

/// Triangulates a simple (possibly concave) closed polygon via deterministic ear-clipping.
#[must_use]
pub fn triangulate_concave(pts: &[Pos2]) -> Vec<[u32; 3]> {
    let len = pts.len();
    if len < 3 {
        return Vec::new();
    }
    let ccw = signed_area(pts) >= 0.0;
    let mut ring: Vec<usize> = (0..len).collect();
    let mut tris = Vec::with_capacity(len - 2);
    let mut guard = len * len + 4;
    let mut idx = 0_usize;

    while ring.len() > 3 && guard > 0 {
        guard -= 1;
        let ring_len = ring.len();
        idx %= ring_len;
        if is_ear(pts, &ring, idx, ccw) {
            let v0 = u32::try_from(ring[(idx + ring_len - 1) % ring_len]).unwrap_or(0);
            let v1 = u32::try_from(ring[idx]).unwrap_or(0);
            let v2 = u32::try_from(ring[(idx + 1) % ring_len]).unwrap_or(0);
            tris.push([v0, v1, v2]);
            ring.remove(idx);
        } else {
            idx += 1;
        }
    }
    if ring.len() == 3 {
        let v0 = u32::try_from(ring[0]).unwrap_or(0);
        let v1 = u32::try_from(ring[1]).unwrap_or(0);
        let v2 = u32::try_from(ring[2]).unwrap_or(0);
        tris.push([v0, v1, v2]);
    }
    tris
}

/// Builds a pinch-free `egui::epaint::Mesh` for any convex or concave M3E shape polygon.
#[must_use]
pub fn build_concave_shape_mesh(screen_pts: &[Pos2], fill: Color32) -> Mesh {
    let clean = dedup_close_points(screen_pts);
    let mut mesh = Mesh::with_texture(TextureId::default());
    if clean.len() < 3 {
        return mesh;
    }
    for &pos in &clean {
        mesh.vertices.push(Vertex {
            pos,
            uv: Pos2::ZERO,
            color: fill,
        });
    }
    for tri in triangulate_concave(&clean) {
        mesh.indices.extend_from_slice(&tri);
    }
    mesh
}

#[cfg(test)]
mod tests {
    use egui::{Color32, Pos2};
    use vstrem_ui_layout::{MaterialShape, sample_material_shape};

    use super::{build_concave_shape_mesh, triangulate_concave};

    #[test]
    fn ear_clipping_triangulates_all_35_m3_shapes_without_panics() {
        for shape in MaterialShape::ALL {
            let pts: Vec<Pos2> = sample_material_shape(shape)
                .into_iter()
                .map(|[u, v]| Pos2::new(u * 100.0, v * 100.0))
                .collect();
            let mesh = build_concave_shape_mesh(&pts, Color32::WHITE);
            assert!(
                !mesh.indices.is_empty(),
                "empty mesh for shape {}",
                shape.slug()
            );
            assert_eq!(mesh.indices.len() % 3, 0);
        }
        let concave = vec![
            Pos2::new(0.0, 0.0),
            Pos2::new(100.0, 0.0),
            Pos2::new(50.0, 30.0),
            Pos2::new(100.0, 100.0),
            Pos2::new(0.0, 100.0),
        ];
        assert_eq!(triangulate_concave(&concave).len(), 3);
    }
}
