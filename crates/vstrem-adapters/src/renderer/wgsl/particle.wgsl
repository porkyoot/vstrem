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
    @location(1) uv: vec2<f32>,
};

@vertex
fn vs_particle(in: ParticleIn) -> ParticleOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, 1.0),
    );
    let uv = corners[in.v_idx % 6u];
    let right = scene.cam_right.xyz;
    let up = scene.cam_up.xyz;
    let offset = right * (uv.x * in.pos_size.w) + up * (uv.y * in.pos_size.w);
    let world = vec4<f32>(in.pos_size.xyz + offset, 1.0);
    var out: ParticleOut;
    out.clip_pos = scene.view_proj * world;
    out.color = in.color;
    out.uv = uv;
    return out;
}

@fragment
fn fs_particle(in: ParticleOut) -> @location(0) vec4<f32> {
    let r2 = dot(in.uv, in.uv);
    if (r2 > 1.0) {
        discard;
    }
    let edge = 1.0 - smoothstep(0.62, 1.0, r2);
    return vec4<f32>(in.color.rgb * edge, in.color.a * edge);
}
