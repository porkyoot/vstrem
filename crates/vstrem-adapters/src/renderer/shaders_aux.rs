//! Auxiliary WGSL shaders for instanced `StageFxSystem` particles and `--preview-window` blitting.

/// Instanced billboard particle shader for autonomous `StageFxSystem` alerts.
pub const PARTICLE_WGSL: &str = r"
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
    use super::{BLIT_WGSL, PARTICLE_WGSL};

    #[test]
    fn aux_shaders_define_expected_entry_points() {
        assert!(PARTICLE_WGSL.contains("fn vs_particle"));
        assert!(BLIT_WGSL.contains("fn fs_blit"));
    }
}
