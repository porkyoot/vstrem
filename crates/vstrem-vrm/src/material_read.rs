//! Pure glTF 2.0 / `KHR_texture_transform` / `VRMC_materials_mtoon` / VRM 0.x material readers.

use serde_json::Value;

use super::material_read_vrm0x::{apply_vrm0x_mtoon, as_f32, as_usize, parse_vec3};
pub use super::material_types::ParsedMaterialProps;
use super::types::{MaterialAlphaMode, UvTransform};

/// Extracts `KHR_texture_transform`, `VRMC_materials_mtoon`, VRM 0.x `materialProperties`,
/// and `alphaMode` for every material in the glTF root JSON `materials` array.
#[must_use]
pub fn parse_materials_meta(root: &Value) -> Vec<ParsedMaterialProps> {
    let Some(materials) = root.get("materials").and_then(Value::as_array) else {
        return Vec::new();
    };
    let vrm0_mats = root
        .get("extensions")
        .and_then(|e| e.get("VRM"))
        .and_then(|v| v.get("materialProperties"))
        .and_then(Value::as_array);
    materials
        .iter()
        .enumerate()
        .map(|(idx, mat)| {
            let vrm0 = vrm0_mats.and_then(|arr| arr.get(idx));
            parse_single_material(mat, vrm0)
        })
        .collect()
}

fn parse_single_material(mat: &Value, vrm0_prop: Option<&Value>) -> ParsedMaterialProps {
    let mut props = ParsedMaterialProps {
        uv_transform: mat
            .get("pbrMetallicRoughness")
            .and_then(|pbr| pbr.get("baseColorTexture"))
            .and_then(|tex| tex.get("extensions"))
            .and_then(|ext| ext.get("KHR_texture_transform"))
            .map_or_else(UvTransform::default, parse_khr_texture_transform),
        alpha_mode: parse_alpha_mode(mat),
        emissive_tex_index: tex_index(mat.get("emissiveTexture")),
        ..ParsedMaterialProps::default()
    };
    props.mtoon.double_sided = mat
        .get("doubleSided")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if let Some(em) = mat.get("emissiveFactor").and_then(parse_vec3) {
        let strength = mat
            .get("extensions")
            .and_then(|ext| ext.get("KHR_materials_emissive_strength"))
            .and_then(|s| s.get("emissiveStrength"))
            .and_then(as_f32)
            .unwrap_or(1.0)
            .clamp(0.0, 10.0);
        props.mtoon.emissive_factor = [em[0] * strength, em[1] * strength, em[2] * strength];
    }
    if let Some(mtoon) = mat
        .get("extensions")
        .and_then(|ext| ext.get("VRMC_materials_mtoon"))
    {
        apply_vrm10_mtoon(mtoon, &mut props);
    } else if let Some(v0) = vrm0_prop {
        apply_vrm0x_mtoon(v0, &mut props);
    }
    props
}

fn apply_vrm10_mtoon(mtoon: &Value, props: &mut ParsedMaterialProps) {
    props.is_mtoon = true;
    props.mtoon_shade_rgb = mtoon.get("shadeColorFactor").and_then(parse_vec3);
    props.shade_tex_index = tex_index(mtoon.get("shadeMultiplyTexture"));
    props.matcap_tex_index = tex_index(mtoon.get("matcapTexture"));
    let m = &mut props.mtoon;
    m.shading_toony = field_f32(mtoon, "shadingToonyFactor", 0.9).clamp(0.0, 1.0);
    m.shading_shift = field_f32(mtoon, "shadingShiftFactor", 0.0).clamp(-1.0, 1.0);
    m.gi_equalization = field_f32(mtoon, "giEqualizationFactor", 0.9).clamp(0.0, 1.0);
    m.rim_color = mtoon
        .get("parametricRimColorFactor")
        .and_then(parse_vec3)
        .unwrap_or([0.0, 0.0, 0.0]);
    m.rim_fresnel_power =
        field_f32(mtoon, "parametricRimFresnelPowerFactor", 5.0).clamp(0.01, 100.0);
    m.rim_lift = field_f32(mtoon, "parametricRimLiftFactor", 0.0).clamp(0.0, 1.0);
    m.rim_lighting_mix = field_f32(mtoon, "rimLightingMixFactor", 1.0).clamp(0.0, 1.0);
    m.matcap_factor = mtoon
        .get("matcapFactor")
        .and_then(parse_vec3)
        .unwrap_or_else(|| {
            if props.matcap_tex_index.is_some() {
                [1.0, 1.0, 1.0]
            } else {
                [0.0, 0.0, 0.0]
            }
        });
    m.transparent_with_z_write = mtoon
        .get("transparentWithZWrite")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    m.render_queue_offset = mtoon
        .get("renderQueueOffsetNumber")
        .and_then(Value::as_i64)
        .and_then(|v| i32::try_from(v).ok())
        .unwrap_or(0)
        .clamp(-9, 9);
}

fn parse_khr_texture_transform(val: &Value) -> UvTransform {
    let offset = val.get("offset").and_then(parse_vec2).unwrap_or([0.0, 0.0]);
    let scale = val.get("scale").and_then(parse_vec2).unwrap_or([1.0, 1.0]);
    let rotation = val.get("rotation").and_then(as_f32).unwrap_or(0.0);
    UvTransform {
        offset,
        scale,
        rotation,
    }
}

fn parse_alpha_mode(mat: &Value) -> MaterialAlphaMode {
    match mat.get("alphaMode").and_then(Value::as_str) {
        Some("MASK") => MaterialAlphaMode::Mask {
            cutoff: field_f32(mat, "alphaCutoff", 0.5).clamp(0.0, 1.0),
        },
        Some("BLEND") => MaterialAlphaMode::Blend,
        _ => MaterialAlphaMode::Opaque,
    }
}

fn tex_index(val: Option<&Value>) -> Option<usize> {
    val.and_then(|v| v.get("index")).and_then(as_usize)
}

fn field_f32(obj: &Value, key: &str, default: f32) -> f32 {
    obj.get(key).and_then(as_f32).unwrap_or(default)
}

fn parse_vec2(val: &Value) -> Option<[f32; 2]> {
    let arr = val.as_array()?;
    Some([as_f32(arr.first()?)?, as_f32(arr.get(1)?)?])
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{MaterialAlphaMode, parse_materials_meta};

    #[test]
    fn parses_khr_texture_transform_and_full_mtoon_10_fields() {
        let root = json!({
            "materials": [
                {
                    "name": "EyeIris",
                    "alphaMode": "BLEND",
                    "emissiveFactor": [0.1, 0.2, 0.3],
                    "emissiveTexture": { "index": 4 },
                    "pbrMetallicRoughness": {
                        "baseColorTexture": {
                            "index": 0,
                            "extensions": {
                                "KHR_texture_transform": { "offset": [0.25, 0.5], "scale": [0.25, 0.5] }
                            }
                        }
                    },
                    "extensions": {
                        "KHR_materials_emissive_strength": { "emissiveStrength": 2.0 },
                        "VRMC_materials_mtoon": {
                            "shadeColorFactor": [0.2, 0.4, 0.3],
                            "shadeMultiplyTexture": { "index": 1 },
                            "matcapTexture": { "index": 2 },
                            "shadingToonyFactor": 0.85,
                            "shadingShiftFactor": -0.1,
                            "transparentWithZWrite": false,
                            "renderQueueOffsetNumber": 3
                        }
                    }
                }
            ]
        });
        let metas = parse_materials_meta(&root);
        assert_eq!(metas.len(), 1);
        assert_eq!(metas[0].uv_transform.scale, [0.25, 0.5]);
        assert_eq!(metas[0].alpha_mode, MaterialAlphaMode::Blend);
        assert_eq!(metas[0].shade_tex_index, Some(1));
        assert_eq!(metas[0].matcap_tex_index, Some(2));
        assert_eq!(metas[0].emissive_tex_index, Some(4));
        assert_eq!(metas[0].mtoon.render_queue_offset, 3);
        assert!(!metas[0].mtoon.transparent_with_z_write);
        assert!((metas[0].mtoon.emissive_factor[0] - 0.2).abs() < 1e-5);
        assert!((metas[0].mtoon.emissive_factor[1] - 0.4).abs() < 1e-5);
        assert!((metas[0].mtoon.shading_toony - 0.85).abs() < 1e-5);
        assert!((metas[0].mtoon.shading_shift - (-0.1)).abs() < 1e-5);
        assert!((metas[0].mtoon.emissive_factor[2] - 0.6).abs() < 1e-5);
    }

    #[test]
    fn parses_mask_alpha_cutoff_mode() {
        let mask_root = serde_json::json!({
            "materials": [{ "alphaMode": "MASK", "alphaCutoff": 0.35 }]
        });
        let mask_metas = parse_materials_meta(&mask_root);
        assert_eq!(
            mask_metas[0].alpha_mode,
            MaterialAlphaMode::Mask { cutoff: 0.35 }
        );
    }
}
