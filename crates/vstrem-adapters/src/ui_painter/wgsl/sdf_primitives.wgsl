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

fn linear_to_srgb_dist(lin: vec3<f32>) -> f32 {
    let over = max(lin - vec3<f32>(1.0), vec3<f32>(0.0));
    let under = max(-lin, vec3<f32>(0.0));
    let d = max(over, under);
    return max(d.x, max(d.y, d.z));
}

fn sdf_cielab_picker(uv: vec2<f32>) -> vec4<f32> {
    let p = vec2<f32>((uv.x - 0.5) * 2.0, (0.5 - uv.y) * 2.0);
    let r = length(p);
    let aa = 0.015;
    let sel_l = clamp(u.params.x, 0.0, 100.0);

    // Outer 300-degree rotary L* ring (60deg bottom gap: 30..330 deg CW from -Y)
    let ring_r_mid = 0.85;
    let ring_half_w = 0.11;
    let ring_dist = abs(r - ring_r_mid) - ring_half_w;
    let raw_deg = atan2(-p.x, p.y) * 57.29578;
    let deg_cw = select(raw_deg, raw_deg + 360.0, raw_deg < 0.0);
    let in_gap = deg_cw < 30.0 || deg_cw > 330.0;
    if (ring_dist < aa && !in_gap) {
        let frac = clamp((deg_cw - 30.0) / 300.0, 0.0, 1.0);
        let ring_col = clamp(lab_to_unclamped_linear_srgb(frac * 100.0, 0.0, 0.0), vec3<f32>(0.0), vec3<f32>(1.0));
        let edge = smoothstep(0.014, 0.0, abs(ring_dist));
        let border_col = vec3<f32>(0.095, 0.155, 0.175);
        let alpha = smoothstep(aa, -aa, ring_dist);
        return vec4<f32>(mix(ring_col, border_col, edge * 0.45), alpha);
    }

    // Inner perceptual (a*, b*) in [-110, 110]^2 disc at current L*
    let disc_r = 0.66;
    let disc_dist = r - disc_r;
    if (disc_dist < aa) {
        let ab = (p / disc_r) * 110.0;
        let raw_rgb = lab_to_unclamped_linear_srgb(sel_l, ab.x, -ab.y);
        let gamut_err = linear_to_srgb_dist(raw_rgb);
        let in_gamut = smoothstep(0.012, 0.0, gamut_err);
        let gamut_edge = smoothstep(0.032, 0.008, gamut_err) * smoothstep(0.0, 0.006, gamut_err);
        let clamped_rgb = clamp(raw_rgb, vec3<f32>(0.0), vec3<f32>(1.0));
        // Out-of-gamut backdrop uses u.color_b (#04313d in Solarized Dark) and #586e75 hairline.
        let out_bg = u.color_b.rgb;
        let outline_col = mix(u.color_b.rgb, vec3<f32>(0.10, 0.16, 0.18), 1.0);
        var col = mix(out_bg, clamped_rgb, in_gamut);
        col = mix(col, outline_col, gamut_edge * 0.9);
        let disc_rim = smoothstep(0.022, 0.0, abs(disc_dist));
        col = mix(col, u.accent.rgb, disc_rim * 0.35);
        let alpha = smoothstep(aa, -aa, disc_dist);
        return vec4<f32>(col, alpha);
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
    let radius = 0.88;
    let dist_edge = length(p) - radius;
    let aa = 0.02;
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
