//! 4 resolution-independent `WGSL` SDF shaders and uniform descriptors (`bytemuck`).

use bytemuck::{Pod, Zeroable};

/// Identifies which of the 4 `WGSL` SDF primitives a quad renders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum SdfShaderKind {
    /// Alpha transparency checkerboard (`checker_a` / `checker_b`).
    AlphaCheckerboard = 0,
    /// Perceptual CIELAB radial color picker (`L*` ring + `a*b*` disc).
    CielabRadialPicker = 1,
    /// Shaded 3D orbital XY direction sphere with equatorial grid & pin.
    OrbitalDirectionSphere = 2,
    /// M3 spring & speed acceleration curve editor (`Base03` grid + Cyan curve).
    SpringSpeedCurve = 3,
}

/// GPU uniform buffer shared across all 4 `WGSL` SDF fragment shaders.
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct SdfUniforms {
    /// Primary linear RGBA color (e.g. `checker_a`, `Base03`, or `primary` Cyan).
    pub color_a: [f32; 4],
    /// Secondary linear RGBA color (e.g. `checker_b`, `surface_container`, or `tertiary` Magenta).
    pub color_b: [f32; 4],
    /// Accent linear RGBA color (e.g. Cyan curve / focus pin).
    pub accent: [f32; 4],
    /// Generic shader parameters (`[p0, p1, p2, kind_as_f32]`).
    pub params: [f32; 4],
}

/// Canonical `WGSL` vertex + fragment shader implementing the 4 crisp SDF primitives.
pub const SDF_WGSL_SOURCE: &str = r"
struct Uniforms {
    color_a: vec4<f32>,
    color_b: vec4<f32>,
    accent: vec4<f32>,
    params: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> u: Uniforms;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VsOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0, -1.0),
        vec2<f32>(-1.0,  1.0),
        vec2<f32>(-1.0,  1.0),
        vec2<f32>( 1.0, -1.0),
        vec2<f32>( 1.0,  1.0),
    );
    let p = corners[vid];
    var out: VsOut;
    out.pos = vec4<f32>(p, 0.0, 1.0);
    out.uv = p * 0.5 + vec2<f32>(0.5, 0.5);
    return out;
}

fn sdf_checker(uv: vec2<f32>) -> vec4<f32> {
    let tiles = max(u.params.x, 8.0);
    let cell = floor(uv * tiles);
    let odd = (i32(cell.x) + i32(cell.y)) & 1;
    return select(u.color_a, u.color_b, odd == 1);
}

fn sdf_cielab_picker(uv: vec2<f32>) -> vec4<f32> {
    let p = (uv - 0.5) * 2.0;
    let r = length(p);
    let angle = atan2(p.y, p.x);
    if (r > 0.96) {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }
    if (r >= 0.72) {
        let lum = clamp((angle + 3.14159265) / 6.2831853, 0.0, 1.0);
        return vec4<f32>(vec3<f32>(lum), 1.0);
    }
    let chroma = clamp(r / 0.72, 0.0, 1.0);
    let a = cos(angle) * chroma;
    let b = sin(angle) * chroma;
    let l_star = clamp(u.params.x, 0.0, 1.0);
    let rgb = clamp(vec3<f32>(l_star + a * 0.4, l_star - a * 0.25 + b * 0.15, l_star - b * 0.45), vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(rgb, 1.0);
}

fn sdf_orbital_sphere(uv: vec2<f32>) -> vec4<f32> {
    let p = (uv - 0.5) * 2.0;
    let r2 = dot(p, p);
    if (r2 > 0.92) {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }
    let z = sqrt(max(0.92 - r2, 0.0));
    let n = normalize(vec3<f32>(p.x, -p.y, z));
    let light = normalize(vec3<f32>(u.params.x, u.params.y, 0.7));
    let diff = max(dot(n, light), 0.15);
    let grid = smoothstep(0.03, 0.0, abs(p.y)) + smoothstep(0.03, 0.0, abs(p.x));
    let base = mix(u.color_a.rgb, u.color_b.rgb, diff);
    return vec4<f32>(mix(base, u.accent.rgb, clamp(grid * 0.35, 0.0, 1.0)), 1.0);
}

fn sdf_spring_curve(uv: vec2<f32>) -> vec4<f32> {
    let grid_x = smoothstep(0.02, 0.0, abs(fract(uv.x * 4.0) - 0.5) - 0.48);
    let grid_y = smoothstep(0.02, 0.0, abs(fract(uv.y * 4.0) - 0.5) - 0.48);
    let bg = mix(u.color_a.rgb, u.color_b.rgb, clamp((grid_x + grid_y) * 0.5, 0.0, 1.0));
    let t = uv.x;
    let stiffness = max(u.params.x, 1.0);
    let damping = max(u.params.y, 0.1);
    let omega = sqrt(stiffness) * 0.25;
    let y_curve = clamp(1.0 - exp(-damping * omega * t) * cos(omega * t), 0.0, 1.0);
    let dist = abs((1.0 - uv.y) - y_curve);
    let line = smoothstep(0.035, 0.01, dist);
    return vec4<f32>(mix(bg, u.accent.rgb, line), 1.0);
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let kind = i32(round(u.params.w));
    if (kind == 0) {
        return sdf_checker(in.uv);
    } else if (kind == 1) {
        return sdf_cielab_picker(in.uv);
    } else if (kind == 2) {
        return sdf_orbital_sphere(in.uv);
    }
    return sdf_spring_curve(in.uv);
}
";

#[cfg(test)]
mod tests {
    use super::{SDF_WGSL_SOURCE, SdfShaderKind, SdfUniforms};

    #[test]
    fn wgsl_source_contains_all_four_sdf_entrypoints() {
        assert!(SDF_WGSL_SOURCE.contains("sdf_checker"));
        assert!(SDF_WGSL_SOURCE.contains("sdf_cielab_picker"));
        assert!(SDF_WGSL_SOURCE.contains("sdf_orbital_sphere"));
        assert!(SDF_WGSL_SOURCE.contains("sdf_spring_curve"));
        assert_eq!(std::mem::size_of::<SdfUniforms>(), 64);
        assert_eq!(SdfShaderKind::SpringSpeedCurve as u32, 3);
    }
}
