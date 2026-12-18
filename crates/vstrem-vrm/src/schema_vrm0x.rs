//! Serde JSON schema for legacy VRM 0.x (`VRM`).

use std::collections::BTreeMap;

use serde::Deserialize;

use super::bones::{normalize_vrm0x_preset_name, parse_humanoid_bone_name};
use super::schema_spring::{Vrm0xSecondary, convert_vrm0x_springs};
use super::types::{
    ExtractedExtParts, MaterialColorBind, MaterialColorChannel, MorphBind, TextureTransformBind,
    VrmExpressionBinding,
};

#[derive(Deserialize, Default)]
pub struct Vrm0xExt {
    meta: Option<Vrm0xMeta>,
    humanoid: Option<Vrm0xHumanoid>,
    #[serde(rename = "blendShapeMaster")]
    blend_shape_master: Option<Vrm0xBlendMaster>,
    #[serde(rename = "secondaryAnimation")]
    secondary_animation: Option<Vrm0xSecondary>,
}

#[derive(Deserialize, Default)]
struct Vrm0xMeta {
    title: Option<String>,
}

#[derive(Deserialize, Default)]
struct Vrm0xHumanoid {
    #[serde(rename = "humanBones", default)]
    human_bones: Vec<Vrm0xBoneEntry>,
}

#[derive(Deserialize)]
struct Vrm0xBoneEntry {
    bone: String,
    node: usize,
}

#[derive(Deserialize, Default)]
struct Vrm0xBlendMaster {
    #[serde(rename = "blendShapeGroups", default)]
    blend_shape_groups: Vec<Vrm0xBlendGroup>,
}

#[derive(Deserialize, Default)]
struct Vrm0xBlendGroup {
    #[serde(rename = "presetName")]
    preset_name: Option<String>,
    name: Option<String>,
    #[serde(rename = "isBinary", default)]
    is_binary: bool,
    #[serde(default)]
    binds: Vec<Vrm0xMorphBind>,
    #[serde(rename = "materialValues", default)]
    material_values: Vec<Vrm0xMaterialValue>,
}

#[derive(Deserialize)]
struct Vrm0xMorphBind {
    mesh: usize,
    index: usize,
    #[serde(default = "default_hundred")]
    weight: f32,
}

#[derive(Deserialize)]
struct Vrm0xMaterialValue {
    #[serde(rename = "materialName")]
    material_name: String,
    #[serde(rename = "propertyName")]
    property_name: String,
    #[serde(rename = "targetValue", default)]
    target_value: Vec<f32>,
}

impl Vrm0xExt {
    pub(super) fn into_parts(self, mat_names: &BTreeMap<String, usize>) -> ExtractedExtParts {
        let name = self
            .meta
            .and_then(|m| m.title)
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "VRM 0.x Avatar".to_owned());
        let bones = self.humanoid.map_or_else(BTreeMap::new, |h| {
            h.human_bones
                .into_iter()
                .filter_map(|e| parse_humanoid_bone_name(&e.bone).map(|b| (b, e.node)))
                .collect()
        });
        let expressions = convert_vrm0x_expressions(self.blend_shape_master, mat_names);
        let springs = convert_vrm0x_springs(self.secondary_animation);
        ExtractedExtParts {
            name,
            bones,
            expressions,
            springs,
        }
    }
}

fn convert_vrm0x_expressions(
    master: Option<Vrm0xBlendMaster>,
    mat_names: &BTreeMap<String, usize>,
) -> Vec<VrmExpressionBinding> {
    master.map_or_else(Vec::new, |m| {
        m.blend_shape_groups
            .into_iter()
            .filter_map(|g| convert_vrm0x_group(g, mat_names))
            .collect()
    })
}

fn convert_vrm0x_group(
    group: Vrm0xBlendGroup,
    mat_names: &BTreeMap<String, usize>,
) -> Option<VrmExpressionBinding> {
    let raw = group.preset_name.or(group.name)?;
    let morph_binds = group
        .binds
        .into_iter()
        .map(|b| MorphBind {
            target_node_or_mesh: b.mesh,
            morph_index: b.index,
            weight: (b.weight / 100.0).clamp(0.0, 1.0),
        })
        .collect();
    let (texture_transform_binds, material_color_binds) =
        convert_vrm0x_material_values(group.material_values, mat_names);
    Some(VrmExpressionBinding {
        name: normalize_vrm0x_preset_name(&raw),
        is_binary: group.is_binary,
        morph_binds,
        texture_transform_binds,
        material_color_binds,
    })
}

fn convert_vrm0x_material_values(
    values: Vec<Vrm0xMaterialValue>,
    mat_names: &BTreeMap<String, usize>,
) -> (Vec<TextureTransformBind>, Vec<MaterialColorBind>) {
    let mut tex_binds = Vec::new();
    let mut color_binds = Vec::new();
    for mv in values {
        let Some(&mat_idx) = mat_names.get(&mv.material_name) else {
            continue;
        };
        let Some(&[v0, v1, v2, v3]) = mv.target_value.first_chunk::<4>() else {
            continue;
        };
        match mv.property_name.as_str() {
            "_MainTex_ST" => tex_binds.push(TextureTransformBind {
                material_index: mat_idx,
                scale: [v0, v1],
                offset: [v2, 1.0 - v1 - v3],
            }),
            "_Color" => color_binds.push(MaterialColorBind {
                material_index: mat_idx,
                channel: MaterialColorChannel::BaseColor,
                target_value: [v0, v1, v2, v3],
            }),
            "_ShadeColor" => color_binds.push(MaterialColorBind {
                material_index: mat_idx,
                channel: MaterialColorChannel::ShadeColor,
                target_value: [v0, v1, v2, v3],
            }),
            _ => {}
        }
    }
    (tex_binds, color_binds)
}

const fn default_hundred() -> f32 {
    100.0
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::Vrm0xExt;
    use crate::types::MaterialColorChannel;

    #[test]
    fn converts_vrm0x_schema_and_uv_material_values() -> Result<(), serde_json::Error> {
        let json = r#"{"meta":{"title":"Legacy"},"blendShapeMaster":{"blendShapeGroups":[{"presetName":"Joy","isBinary":true,"binds":[{"mesh":0,"index":1,"weight":50.0},{"mesh":0,"index":2}],"materialValues":[{"materialName":"ScarfMat","propertyName":"_MainTex_ST","targetValue":[0.25,0.5,0.25,0.25]},{"materialName":"ScarfMat","propertyName":"_Color","targetValue":[1.0,0.5,0.25,1.0]},{"materialName":"ScarfMat","propertyName":"_ShadeColor","targetValue":[0.2,0.3,0.4,1.0]}]}]}}"#;
        let ext: Vrm0xExt = serde_json::from_str(json)?;
        let mut mats = BTreeMap::new();
        mats.insert("ScarfMat".to_owned(), 3);
        let parts = ext.into_parts(&mats);
        assert_eq!(parts.name, "Legacy");
        let joy = &parts.expressions[0];
        assert_eq!(joy.name, "happy");
        assert!(joy.is_binary);
        assert!((joy.morph_binds[0].weight - 0.5).abs() < 1e-6);
        assert!((joy.morph_binds[1].weight - 1.0).abs() < 1e-6);
        assert_eq!(joy.texture_transform_binds[0].material_index, 3);
        assert_eq!(joy.texture_transform_binds[0].offset, [0.25, 0.25]);
        assert_eq!(
            joy.material_color_binds[0].channel,
            MaterialColorChannel::BaseColor
        );
        assert_eq!(
            joy.material_color_binds[1].channel,
            MaterialColorChannel::ShadeColor
        );
        Ok(())
    }
}
