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

fn lab_inv_f(t: f32) -> f32 {
    let delta = 6.0 / 29.0;
    if (t > delta) {
        return t * t * t;
    }
    return 3.0 * delta * delta * (t - 4.0 / 29.0);
}

fn lab_to_linear_srgb(l_star: f32, a_star: f32, b_star: f32) -> vec3<f32> {
    let fy = (l_star + 16.0) / 116.0;
    let fx = a_star / 500.0 + fy;
    let fz = fy - b_star / 200.0;
    let x = 0.95047 * lab_inv_f(fx);
    let y = 1.00000 * lab_inv_f(fy);
    let z = 1.08883 * lab_inv_f(fz);
    let r =  3.2404542 * x - 1.5371385 * y - 0.4985314 * z;
    let g = -0.9692660 * x + 1.8760108 * y + 0.0415560 * z;
    let b =  0.0556434 * x - 0.2040259 * y + 1.0572252 * z;
    return clamp(vec3<f32>(r, g, b), vec3<f32>(0.0), vec3<f32>(1.0));
}

fn sdf_cielab_picker(uv: vec2<f32>) -> vec4<f32> {
    let p = vec2<f32>((uv.x - 0.5) * 2.0, (0.5 - uv.y) * 2.0);
    let r = length(p);
    let aa = 0.015;
    let sel_l = clamp(u.params.x, 0.0, 100.0);
    let sel_a = clamp(u.params.y, -100.0, 100.0);
    let sel_b = clamp(u.params.z, -100.0, 100.0);

    // Outer 300-degree M3 rotary luminance ring (60deg gap at bottom: 30..330 deg clockwise from +Y)
    let ring_r_mid = 0.84;
    let ring_half_w = 0.105;
    let ring_dist = abs(r - ring_r_mid) - ring_half_w;
    let raw_deg = atan2(-p.x, p.y) * 57.29578;
    let deg_cw = select(raw_deg, raw_deg + 360.0, raw_deg < 0.0);
    let in_gap = deg_cw < 30.0 || deg_cw > 330.0;
    if (ring_dist < aa && !in_gap) {
        let frac = clamp((deg_cw - 30.0) / 300.0, 0.0, 1.0);
        let ring_col = lab_to_linear_srgb(frac * 100.0, 0.0, 0.0);
        let alpha = smoothstep(aa, -aa, ring_dist);
        return vec4<f32>(ring_col, alpha);
    }

    // Inner perceptual a*b* disc at selected L*
    let disc_r = 0.65;
    let disc_dist = r - disc_r;
    if (disc_dist < aa) {
        let ab = (p / disc_r) * 100.0;
        let disc_col = lab_to_linear_srgb(sel_l, ab.x, -ab.y);
        let border = smoothstep(0.025, 0.0, abs(disc_dist));
        let col = mix(disc_col, u.accent.rgb, border * 0.45);
        let alpha = smoothstep(aa, -aa, disc_dist);
        let _sel = sel_a + sel_b;
        return vec4<f32>(col, alpha);
    }

    return vec4<f32>(0.0, 0.0, 0.0, 0.0);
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
