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

struct GizmoIn {
    @location(0) position: vec3<f32>,
    @location(1) color: vec4<f32>,
};

struct GizmoOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) color: vec4<f32>,
};

@vertex
fn vs_gizmo(in: GizmoIn) -> GizmoOut {
    var out: GizmoOut;
    out.clip_pos = scene.view_proj * vec4<f32>(in.position, 1.0);
    out.color = in.color;
    return out;
}

@fragment
fn fs_gizmo(in: GizmoOut) -> @location(0) vec4<f32> {
    return in.color;
}
