//! WGSL shaders for VRM `MToon` cel-shading (with GPU morph targets + LBS skinning),
//! instanced `StageFxSystem` particles, and fullscreen preview window blitting.

/// `MToon` / Toon VRM vertex + fragment shader with GPU morph target application,
/// linear blend skinning, CIELAB-derived ambient/key/rim lighting, and premultiplied alpha.
pub const VRM_MTOON_WGSL: &str = r"
struct SceneUniforms {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    ambient_color: vec4<f32>,
    key_dir_intensity: vec4<f32>,
    key_color: vec4<f32>,
    rim_dir_intensity: vec4<f32>,
    rim_color: vec4<f32>,
    base_color: vec4<f32>,
    shade_color: vec4<f32>,
    morph_meta: vec4<u32>,
};

struct BonePalette {
    matrices: array<mat4x4<f32>, 128>,
};

struct MorphWeights {
    weights: array<vec4<f32>, 16>,
};

@group(0) @binding(0) var<uniform> scene: SceneUniforms;
@group(0) @binding(1) var<uniform> bones: BonePalette;
@group(0) @binding(2) var<uniform> morph_weights: MorphWeights;
@group(0) @binding(3) var<storage, read> morph_deltas: array<vec4<f32>>;
@group(0) @binding(4) var base_tex: texture_2d<f32>;
@group(0) @binding(5) var base_sampler: sampler;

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
    let target_count = min(scene.morph_meta.y, 64u);
    for (var t: u32 = 0u; t < target_count; t = t + 1u) {
        let w = read_morph_weight(t);
        if w > 0.0001 {
            let delta = morph_deltas[t * vert_count + in.vertex_idx].xyz;
            pos = pos + delta * w;
        }
    }

    let w_sum = in.weights.x + in.weights.y + in.weights.z + in.weights.w;
    var skin = mat4x4<f32>(
        vec4<f32>(1.0, 0.0, 0.0, 0.0),
        vec4<f32>(0.0, 1.0, 0.0, 0.0),
        vec4<f32>(0.0, 0.0, 1.0, 0.0),
        vec4<f32>(0.0, 0.0, 0.0, 1.0),
    );
    if w_sum > 0.001 {
        let j0 = min(in.joints.x, 127u);
        let j1 = min(in.joints.y, 127u);
        let j2 = min(in.joints.z, 127u);
        let j3 = min(in.joints.w, 127u);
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
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let tex = textureSample(base_tex, base_sampler, in.uv);
    let alpha = clamp(scene.base_color.a * tex.a, 0.0, 1.0);
    if alpha < 0.05 {
        discard;
    }

    let n = normalize(in.world_normal);
    let l = normalize(scene.key_dir_intensity.xyz);
    let v = normalize(scene.camera_pos.xyz - in.world_pos);

    let ndotl = dot(n, l);
    let toon_step = smoothstep(-0.15, 0.15, ndotl);
    let base_rgb = scene.base_color.rgb * tex.rgb;
    let shade_rgb = scene.shade_color.rgb * tex.rgb;
    let albedo = mix(shade_rgb, base_rgb, toon_step);

    let ambient = scene.ambient_color.rgb * (scene.ambient_color.w * 0.65);
    let key_lit = scene.key_color.rgb * (scene.key_dir_intensity.w * 0.55) * (0.45 + 0.55 * toon_step);

    let fresnel = pow(clamp(1.0 - max(dot(n, v), 0.0), 0.0, 1.0), 3.5);
    let rim = scene.rim_color.rgb * (scene.rim_dir_intensity.w * 0.35) * fresnel;

    let rgb = clamp(albedo * (ambient + key_lit) + rim, vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(rgb * alpha, alpha);
}
";

/// Instanced billboard particle shader for autonomous `StageFxSystem` alerts.
pub const PARTICLE_WGSL: &str = r"
struct SceneUniforms {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    ambient_color: vec4<f32>,
    key_dir_intensity: vec4<f32>,
    key_color: vec4<f32>,
    rim_dir_intensity: vec4<f32>,
    rim_color: vec4<f32>,
    base_color: vec4<f32>,
    shade_color: vec4<f32>,
    morph_meta: vec4<u32>,
};

@group(0) @binding(0) var<uniform> scene: SceneUniforms;

struct ParticleIn {
    @builtin(vertex_index) v_idx: u32,
    @location(0) pos_size: vec4<f32>,
    @location(1) color: vec4<f32>,
};

struct ParticleOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) color: vec4<f32>,
};

@vertex
fn vs_particle(in: ParticleIn) -> ParticleOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, 1.0),
    );
    let c = corners[in.v_idx % 6u] * in.pos_size.w;
    let world = vec4<f32>(in.pos_size.x + c.x, in.pos_size.y + c.y, in.pos_size.z, 1.0);
    var out: ParticleOut;
    out.clip_pos = scene.view_proj * world;
    out.color = in.color;
    return out;
}

@fragment
fn fs_particle(in: ParticleOut) -> @location(0) vec4<f32> {
    return in.color;
}
";

/// Fullscreen texture blit shader for presenting the offscreen avatar in `--preview-window`.
pub const BLIT_WGSL: &str = r"
@group(0) @binding(0) var src_tex: texture_2d<f32>;
@group(0) @binding(1) var src_sampler: sampler;

struct BlitOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_blit(@builtin(vertex_index) idx: u32) -> BlitOut {
    var pts = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    let p = pts[idx % 3u];
    var out: BlitOut;
    out.pos = vec4<f32>(p, 0.0, 1.0);
    out.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
    return out;
}

@fragment
fn fs_blit(in: BlitOut) -> @location(0) vec4<f32> {
    return textureSample(src_tex, src_sampler, in.uv);
}
";

#[cfg(test)]
mod tests {
    use super::{BLIT_WGSL, PARTICLE_WGSL, VRM_MTOON_WGSL};

    #[test]
    fn shaders_define_expected_entry_points() {
        assert!(VRM_MTOON_WGSL.contains("fn vs_main"));
        assert!(VRM_MTOON_WGSL.contains("fn fs_main"));
        assert!(PARTICLE_WGSL.contains("fn vs_particle"));
        assert!(BLIT_WGSL.contains("fn fs_blit"));
    }
}
