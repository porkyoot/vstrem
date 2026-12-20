struct SceneUniforms {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    cam_right: vec4<f32>,
    cam_up: vec4<f32>,
    ambient_color: vec4<f32>,
    key_dir_intensity: vec4<f32>,
    key_color: vec4<f32>,
    rim_dir_intensity: vec4<f32>,
    rim_color: vec4<f32>,
    base_color: vec4<f32>,
    shade_color: vec4<f32>,
    emissive_factor: vec4<f32>,
    mtoon_params: vec4<f32>,
    mtoon_rim_color: vec4<f32>,
    mtoon_rim_params: vec4<f32>,
    matcap_factor: vec4<f32>,
    uv_transform: vec4<f32>,
    uv_rot_alpha: vec4<f32>,
    morph_meta: vec4<u32>,
};

struct BonePalette {
    matrices: array<mat4x4<f32>, 256>,
};

struct MorphWeights {
    weights: array<vec4<f32>, 96>,
};

@group(0) @binding(0) var<uniform> scene: SceneUniforms;
@group(0) @binding(1) var<uniform> bones: BonePalette;
@group(0) @binding(2) var<uniform> morph_weights: MorphWeights;
@group(0) @binding(3) var<storage, read> morph_deltas: array<vec4<f32>>;
@group(0) @binding(4) var base_tex: texture_2d<f32>;
@group(0) @binding(5) var base_sampler: sampler;
@group(0) @binding(6) var shade_tex: texture_2d<f32>;
@group(0) @binding(7) var emissive_tex: texture_2d<f32>;
@group(0) @binding(8) var matcap_tex: texture_2d<f32>;

struct VertexIn {
    @builtin(vertex_index) vertex_idx: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) joints: vec4<u32>,
    @location(4) weights: vec4<f32>,
};

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

fn read_morph_weight(idx: u32) -> f32 {
    let vec_idx = idx / 4u;
    let lane = idx % 4u;
    let v = morph_weights.weights[vec_idx];
    if lane == 0u { return v.x; }
    if lane == 1u { return v.y; }
    if lane == 2u { return v.z; }
    return v.w;
}

@vertex
fn vs_main(in: VertexIn) -> VertexOut {
    var pos = in.position;
    let vert_count = scene.morph_meta.x;
    let target_count = min(scene.morph_meta.y, 384u);
    for (var t: u32 = 0u; t < target_count; t = t + 1u) {
        let w = read_morph_weight(t);
        if w > 0.0001 {
            let delta = morph_deltas[t * vert_count + in.vertex_idx].xyz;
            pos = pos + delta * w;
        }
    }

    let w_sum = in.weights.x + in.weights.y + in.weights.z + in.weights.w;
    var skin = bones.matrices[0];
    if w_sum > 0.001 {
        let j0 = min(in.joints.x, 255u);
        let j1 = min(in.joints.y, 255u);
        let j2 = min(in.joints.z, 255u);
        let j3 = min(in.joints.w, 255u);
        let inv = 1.0 / w_sum;
        skin = bones.matrices[j0] * (in.weights.x * inv)
             + bones.matrices[j1] * (in.weights.y * inv)
             + bones.matrices[j2] * (in.weights.z * inv)
             + bones.matrices[j3] * (in.weights.w * inv);
    }

    let world = skin * vec4<f32>(pos, 1.0);
    let world_n = normalize((skin * vec4<f32>(in.normal, 0.0)).xyz);

    var out: VertexOut;
    out.clip_pos = scene.view_proj * world;
    out.world_pos = world.xyz;
    out.world_normal = world_n;
    out.uv = in.uv;
    return out;
}

@fragment
fn fs_main(in: VertexOut, @builtin(front_facing) is_front: bool) -> @location(0) vec4<f32> {
    let su = in.uv.x * scene.uv_transform.x;
    let sv = in.uv.y * scene.uv_transform.y;
    let c = scene.uv_rot_alpha.x;
    let s = scene.uv_rot_alpha.y;
    let uv = vec2<f32>(c * su + s * sv, -s * su + c * sv) + scene.uv_transform.zw;
    let tex = textureSample(base_tex, base_sampler, uv);
    var alpha = clamp(scene.base_color.a * tex.a, 0.0, 1.0);
    if scene.uv_rot_alpha.w > 0.5 {
        alpha = 1.0;
    } else if scene.uv_rot_alpha.z >= 0.0 {
        if alpha < scene.uv_rot_alpha.z {
            discard;
        }
        alpha = 1.0;
    } else if alpha < 0.01 {
        discard;
    }

    let raw_n = normalize(in.world_normal);
    let n = select(-raw_n, raw_n, is_front);
    let l = normalize(scene.key_dir_intensity.xyz);
    let v = normalize(scene.camera_pos.xyz - in.world_pos);

    let ndotl = dot(n, l);
    let toony = clamp(scene.mtoon_params.x, 0.0, 1.0);
    let shift = clamp(scene.mtoon_params.y, -1.0, 1.0);
    let gi_eq = clamp(scene.mtoon_params.z, 0.0, 1.0);
    let debug_mode = scene.mtoon_params.w;
    let is_unlit = scene.mtoon_rim_params.w > 0.5;
    let half_feather = max(1.0 - toony, 0.001);
    let raw_shading = clamp((ndotl + shift + half_feather) / (2.0 * half_feather), 0.0, 1.0);
    let shading = select(raw_shading, 1.0, is_unlit);

    let shade_sample = textureSample(shade_tex, base_sampler, uv);
    let base_rgb = scene.base_color.rgb * tex.rgb;
    let shade_rgb = scene.shade_color.rgb * shade_sample.rgb;
    let albedo = mix(shade_rgb, base_rgb, shading);

    let ambient = scene.ambient_color.rgb * (scene.ambient_color.w * 0.85);
    let key_rgb = scene.key_color.rgb * (scene.key_dir_intensity.w * 0.85);
    let key_lit = select(
        mix(key_rgb * (0.45 + 0.55 * shading), key_rgb, gi_eq * 0.65),
        key_rgb,
        is_unlit,
    );

    let ndotv = max(dot(n, v), 0.0);
    let mtoon_fresnel = pow(clamp(1.0 - ndotv + scene.mtoon_rim_params.y, 0.0, 1.0), max(scene.mtoon_rim_params.x, 0.01));
    let rim_mix = mix(vec3<f32>(1.0), ambient + key_lit, clamp(scene.mtoon_rim_params.z, 0.0, 1.0));
    let mtoon_rim = scene.mtoon_rim_color.rgb * mtoon_fresnel * rim_mix;

    let stage_fresnel = pow(clamp(1.0 - ndotv, 0.0, 1.0), 3.5);
    let stage_rim = scene.rim_color.rgb * (scene.rim_dir_intensity.w * 0.25) * stage_fresnel;

    if debug_mode > 1.5 {
        let shadow_vis = mix(shade_rgb, vec3<f32>(1.0), shading);
        return vec4<f32>(clamp(shadow_vis, vec3<f32>(0.0), vec3<f32>(1.0)) * alpha, alpha);
    }
    if debug_mode > 0.5 {
        let rim_vis = clamp(mtoon_rim + stage_rim, vec3<f32>(0.0), vec3<f32>(1.0));
        return vec4<f32>(rim_vis * alpha, alpha);
    }

    let matcap_uv = vec2<f32>(dot(n, scene.cam_right.xyz) * 0.5 + 0.5, 0.5 - dot(n, scene.cam_up.xyz) * 0.5);
    let matcap = textureSample(matcap_tex, base_sampler, matcap_uv).rgb * scene.matcap_factor.rgb;
    let emissive = textureSample(emissive_tex, base_sampler, uv).rgb * scene.emissive_factor.rgb;

    let lit_rgb = clamp(albedo * (ambient + key_lit) + mtoon_rim + stage_rim + matcap + emissive, vec3<f32>(0.0), vec3<f32>(1.0));
    let outline_w = clamp(scene.mtoon_rim_color.w, 0.0, 1.0);
    var rgb = lit_rgb;
    if outline_w > 0.001 && !is_unlit {
        let edge_cut = outline_w * 0.45;
        let ink_mask = smoothstep(edge_cut, edge_cut + 0.04, ndotv);
        let ink_rgb = shade_rgb * 0.16;
        rgb = mix(ink_rgb, lit_rgb, ink_mask);
    }
    return vec4<f32>(rgb * alpha, alpha);
}
