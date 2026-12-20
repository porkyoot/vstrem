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

fn sd_rounded_box(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - b + vec2<f32>(r, r);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0, 0.0))) - r;
}

fn sdf_checker(uv: vec2<f32>) -> vec4<f32> {
    let tiles = max(u.params.x, 8.0);
    let cell = floor(uv * tiles);
    let odd = (i32(cell.x) + i32(cell.y)) & 1;
    let col = select(u.color_a, u.color_b, odd == 1);
    let radius = u.params.y;
    if (radius > 0.0) {
        let aspect = max(u.params.z, 0.01);
        let half_ext = vec2<f32>(0.5 * aspect, 0.5);
        let p = (uv - vec2<f32>(0.5, 0.5)) * vec2<f32>(aspect, 1.0);
        let d = sd_rounded_box(p, half_ext, radius);
        let alpha = smoothstep(0.008, -0.008, d);
        return vec4<f32>(col.rgb, col.a * alpha);
    }
    return col;
}

fn lab_inv_f(t: f32) -> f32 {
    let delta = 6.0 / 29.0;
    if (t > delta) {
        return t * t * t;
    }
    return 3.0 * delta * delta * (t - 4.0 / 29.0);
}

fn lab_to_unclamped_linear_srgb(l_star: f32, a_star: f32, b_star: f32) -> vec3<f32> {
    let fy = (l_star + 16.0) / 116.0;
    let fx = a_star / 500.0 + fy;
    let fz = fy - b_star / 200.0;
    let x = 0.95047 * lab_inv_f(fx);
    let y = 1.00000 * lab_inv_f(fy);
    let z = 1.08883 * lab_inv_f(fz);
    let r =  3.2404542 * x - 1.5371385 * y - 0.4985314 * z;
    let g = -0.9692660 * x + 1.8760108 * y + 0.0415560 * z;
    let b =  0.0556434 * x - 0.2040259 * y + 1.0572252 * z;
    return vec3<f32>(r, g, b);
}

fn sdf_cielab_picker(uv: vec2<f32>) -> vec4<f32> {
    let p = vec2<f32>((uv.x - 0.5) * 2.0, (0.5 - uv.y) * 2.0);
    let r = length(p);
    let px_aa = max(fwidth(p.x) * 0.75, 0.005);
    let sel_l = clamp(u.params.x, 0.0, 100.0);

    // Precompute inner a*b* gamut margin & screen-space derivative in uniform control flow.
    let disc_r = 0.64;
    let ab = (p / disc_r) * 128.0;
    let raw_rgb = lab_to_unclamped_linear_srgb(sel_l, ab.x, -ab.y);
    let m = min(
        min(raw_rgb.r, 1.0 - raw_rgb.r),
        min(min(raw_rgb.g, 1.0 - raw_rgb.g), min(raw_rgb.b, 1.0 - raw_rgb.b)),
    );
    let fw = max(fwidth(m), 1e-4);

    // Outer 270-degree rotary L* arched capsule with semicircular end-caps (45..315 deg CW from +Y).
    let ring_r_mid = 0.83;
    let ring_half_w = 0.11;
    let theta_start = 0.78539816;
    let theta_end = 5.49778714;
    let raw_rad = atan2(-p.x, p.y);
    let theta = select(raw_rad, raw_rad + 6.28318531, raw_rad < 0.0);
    let e_start = vec2<f32>(-sin(theta_start), cos(theta_start)) * ring_r_mid;
    let e_end = vec2<f32>(-sin(theta_end), cos(theta_end)) * ring_r_mid;
    let in_arc = theta >= theta_start && theta <= theta_end;
    let d_arc = abs(r - ring_r_mid) - ring_half_w;
    let d_caps = min(length(p - e_start), length(p - e_end)) - ring_half_w;
    let ring_dist = select(d_caps, d_arc, in_arc);

    if (ring_dist < px_aa) {
        let t = clamp((theta - theta_start) / (theta_end - theta_start), 0.0, 1.0);
        let ring_col = clamp(
            lab_to_unclamped_linear_srgb(t * 100.0, 0.0, 0.0),
            vec3<f32>(0.0),
            vec3<f32>(1.0),
        );
        let edge = smoothstep(px_aa * 1.4, 0.0, abs(ring_dist));
        let alpha = smoothstep(px_aa, -px_aa, ring_dist);
        return vec4<f32>(mix(ring_col, u.color_a.rgb, edge * 0.45), alpha);
    }

    // Inner perceptual (a*, b*) in [-128, +128]^2 disc strictly masked by d_inner.
    let d_inner = r - disc_r;
    if (d_inner < px_aa) {
        let inner_mask = smoothstep(px_aa, -px_aa, d_inner);
        let in_gamut = smoothstep(-fw, fw, m) * inner_mask;
        let gamut_edge = smoothstep(fw * 1.5, 0.0, abs(m)) * inner_mask;
        let clamped_rgb = clamp(raw_rgb, vec3<f32>(0.0), vec3<f32>(1.0));
        // Out-of-gamut backdrop uses u.color_b (#04313d) and u.color_a (#586e75) 1px hairline.
        var col = mix(u.color_b.rgb, clamped_rgb, in_gamut);
        col = mix(col, u.color_a.rgb, gamut_edge * 0.85);
        let disc_rim = smoothstep(px_aa * 1.6, 0.0, abs(d_inner));
        col = mix(col, u.color_a.rgb, disc_rim * 0.65);
        return vec4<f32>(col, inner_mask);
    }

    return vec4<f32>(0.0, 0.0, 0.0, 0.0);
}

fn seg_dist(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-5), 0.0, 1.0);
    return length(pa - ba * h);
}

fn sdf_orbital_sphere(uv: vec2<f32>) -> vec4<f32> {
    let p = vec2<f32>((uv.x - 0.5) * 2.0, (uv.y - 0.5) * 2.0);
    let radius = 0.94;
    let dist_edge = length(p) - radius;
    let aa = max(fwidth(p.x) * 0.75, 0.008);
    if (dist_edge > aa) {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }

    let sp = p / radius;
    let z = sqrt(max(1.0 - dot(sp, sp), 0.0));
    let n = normalize(vec3<f32>(sp.x, sp.y, z));

    // Hemispherical Solarized shading + Cyan Fresnel rim.
    let az = u.params.x;
    let el = u.params.y;
    let dir = normalize(vec3<f32>(cos(el) * sin(az), sin(el), cos(el) * cos(az)));
    let light_dir = normalize(vec3<f32>(-0.45, 0.65, 0.62));
    let hemi = n.y * 0.35 + 0.55;
    let ndl = max(dot(n, light_dir), 0.0);
    let fresnel = pow(clamp(1.0 - n.z, 0.0, 1.0), 2.8);
    let spec = pow(max(dot(reflect(-light_dir, n), vec3<f32>(0.0, 0.0, 1.0)), 0.0), 18.0);

    var col = mix(u.color_a.rgb, u.color_b.rgb, clamp(hemi * 0.55 + ndl * 0.55, 0.0, 1.0));
    col += u.accent.rgb * spec * 0.14;
    col = mix(col, u.accent.rgb, fresnel * 0.55);

    // Orthographic 3D equator (tilted 22 deg for clear front/back depth) & meridian.
    let tilt = 0.38;
    let ct = cos(tilt);
    let st = sin(tilt);
    let eq_y = sp.y * ct - z * st;
    let eq_back_y = sp.y * ct + z * st;
    let eq_f = smoothstep(0.032, 0.008, abs(eq_y));
    let eq_b = smoothstep(0.032, 0.008, abs(eq_back_y)) * 0.25;
    let mer_f = smoothstep(0.030, 0.008, abs(sp.x));

    let grid_alpha = clamp(max(eq_f * 0.60, eq_b) + mer_f * 0.42, 0.0, 0.72);
    col = mix(col, u.accent.rgb, grid_alpha * 0.65);

    // Center dot and 3D direction vector pin + glowing Cyan head.
    let tip = dir.xy;
    let pin_dim = select(0.45, 1.0, dir.z >= 0.0);
    let d_line = seg_dist(sp, vec2<f32>(0.0, 0.0), tip);
    let shaft = smoothstep(0.048, 0.015, d_line) * pin_dim;
    let origin_dot = smoothstep(0.08, 0.03, length(sp));
    let head = smoothstep(0.15, 0.07, length(sp - tip));
    let head_glow = smoothstep(0.32, 0.08, length(sp - tip)) * 0.45;
    col = mix(col, u.accent.rgb, clamp(origin_dot * 0.55 + shaft * 0.90 + head_glow, 0.0, 1.0));
    col = mix(col, vec3<f32>(0.85, 0.96, 0.94), head * 0.92);

    // Crisp Fresnel outer rim outline.
    let rim_ring = smoothstep(0.035, 0.0, abs(dist_edge));
    col = mix(col, u.accent.rgb, rim_ring * 0.65);

    let alpha = smoothstep(aa, -aa, dist_edge);
    return vec4<f32>(col, alpha);
}

fn sdf_spring_curve(uv: vec2<f32>) -> vec4<f32> {
    let gx = smoothstep(0.016, 0.0, abs(fract(uv.x * 4.0) - 0.5) - 0.484);
    let gy = smoothstep(0.016, 0.0, abs(fract(uv.y * 4.0) - 0.5) - 0.484);
    let grid = clamp((gx + gy) * 0.38, 0.0, 1.0);
    return vec4<f32>(mix(u.color_a.rgb, u.color_b.rgb, grid), 1.0);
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
