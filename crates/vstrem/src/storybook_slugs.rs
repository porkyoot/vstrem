//! Stitch screen slug mapping and `WxH` canvas size parser for `vstrem storybook --export-png`.

/// Mapping between Stitch screen directory slugs and `vstrem` Storybook story IDs.
const STITCH_SLUG_MAP: &[(&str, &str)] = &[
    ("vrm_live_studio_desktop_vr", "pages/screen-01-live-studio"),
    (
        "avatar_vrm_library_pedestal_preview",
        "pages/screen-02-avatar-library",
    ),
    (
        "avatar_osc_tracking_kalman_smoothing_x_ray_skeleton_debug",
        "pages/screen-03-avatar-osc-kalman",
    ),
    (
        "avatar_3d_bone_rotation_offsets_symmetry",
        "pages/screen-04-avatar-bone-offsets",
    ),
    (
        "avatar_dynamic_springbone_physics_groups",
        "pages/screen-05-avatar-spring-bones",
    ),
    (
        "face_camera_mesh_debug_neutral_calibration_threshold_triggers",
        "pages/screen-06-face-camera-thresholds",
    ),
    (
        "face_eye_tracking_auto_blink_vrm_blendshapes",
        "pages/screen-07-face-eyes-blink",
    ),
    (
        "face_dynamic_expression_transitions_spring_curve",
        "pages/screen-08-face-transitions-spring",
    ),
    (
        "ambiance_studio_wind_turbulence_gust_physics",
        "pages/screen-09-ambiance-wind",
    ),
    (
        "ambiance_dynamic_cielab_lighting_scene_intensity",
        "pages/screen-10-ambiance-cielab-lighting",
    ),
    (
        "ambiance_mtoon_shader_sharp_rim_tip_shadows_emission",
        "pages/screen-11-ambiance-mtoon-shader",
    ),
    (
        "props_fx_3d_props_library_bone_attachment_transform_scale",
        "pages/screen-12-props-anchors",
    ),
    (
        "props_fx_expressive_particle_fx_creator",
        "pages/screen-13-particle-fx-creator",
    ),
    (
        "system_telemetry_linux_media_pipeline_osc_ports_full_screen_kitty_tui_log",
        "pages/screen-14-system-telemetry-tui",
    ),
    (
        "vrm_studio_m3_expressive_component_sheet",
        "atoms/decorator-buttons",
    ),
    (
        "vrm_studio_3d_spatial_color_organism_sheet",
        "organisms/spatial-and-color",
    ),
    (
        "vrm_studio_system_organism_sheet",
        "organisms/nav-rail-and-toolbar",
    ),
];

/// Resolves a story ID to its canonical Stitch slug if mapped, otherwise sanitizes `/`.
#[must_use]
pub fn output_slug_for_story(story_id: &str) -> String {
    for &(slug, id) in STITCH_SLUG_MAP {
        if id == story_id {
            return slug.to_owned();
        }
    }
    story_id.replace('/', "_")
}

/// Resolves a user query (Stitch slug or story ID) to a canonical Storybook story ID.
#[must_use]
pub fn resolve_story_id(query: &str) -> &str {
    for &(slug, id) in STITCH_SLUG_MAP {
        if slug == query {
            return id;
        }
    }
    query
}

/// Parses a `WxH` canvas size string (e.g. `"1600x1000"`).
///
/// # Errors
///
/// Returns an error string if the format is invalid or either dimension is zero.
pub fn parse_canvas_size(raw: &str) -> Result<(u32, u32), String> {
    let Some((w_str, h_str)) = raw.split_once('x').or_else(|| raw.split_once('X')) else {
        return Err(format!(
            "invalid --size '{raw}', expected WxH (e.g. 1600x1000)"
        ));
    };
    let w = w_str
        .trim()
        .parse::<u32>()
        .map_err(|e| format!("invalid width in --size '{raw}': {e}"))?;
    let h = h_str
        .trim()
        .parse::<u32>()
        .map_err(|e| format!("invalid height in --size '{raw}': {e}"))?;
    if w == 0 || h == 0 {
        return Err(format!("--size dimensions must be > 0, got {w}x{h}"));
    }
    Ok((w, h))
}

#[cfg(test)]
mod tests {
    use super::{output_slug_for_story, parse_canvas_size, resolve_story_id};

    #[test]
    fn maps_stitch_slugs_and_parses_canvas_size() -> Result<(), String> {
        assert_eq!(
            output_slug_for_story("pages/screen-01-live-studio"),
            "vrm_live_studio_desktop_vr"
        );
        assert_eq!(
            resolve_story_id("vrm_live_studio_desktop_vr"),
            "pages/screen-01-live-studio"
        );
        assert_eq!(parse_canvas_size("1600x1000")?, (1600, 1000));
        assert!(parse_canvas_size("0x1000").is_err());
        assert!(parse_canvas_size("invalid").is_err());
        Ok(())
    }
}
