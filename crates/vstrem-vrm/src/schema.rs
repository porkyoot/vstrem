//! Serde JSON schema for VRM 1.0 (`VRMC_vrm` + `VRMC_springBone`).

use std::collections::BTreeMap;

use serde::Deserialize;

use super::bones::parse_humanoid_bone_name;
use super::types::{
    ExtractedExtParts, MaterialColorBind, MaterialColorChannel, MorphBind, ParsedSpringChain,
    TextureTransformBind, VrmExpressionBinding,
};

#[derive(Deserialize, Default)]
pub struct Vrm10Ext {
    meta: Option<Vrm10Meta>,
    humanoid: Option<Vrm10Humanoid>,
    expressions: Option<Vrm10Expressions>,
}

#[derive(Deserialize, Default)]
struct Vrm10Meta {
    name: Option<String>,
}

#[derive(Deserialize, Default)]
struct Vrm10Humanoid {
    #[serde(rename = "humanBones", default)]
    human_bones: BTreeMap<String, Vrm10BoneEntry>,
}

#[derive(Deserialize)]
struct Vrm10BoneEntry {
    node: usize,
}

#[derive(Deserialize, Default)]
struct Vrm10Expressions {
    #[serde(default)]
    preset: BTreeMap<String, Vrm10ExpressionEntry>,
    #[serde(default)]
    custom: BTreeMap<String, Vrm10ExpressionEntry>,
}

#[derive(Deserialize, Default)]
struct Vrm10ExpressionEntry {
    #[serde(rename = "isBinary", default)]
    is_binary: bool,
    #[serde(rename = "morphTargetBinds", default)]
    morph_target_binds: Vec<Vrm10MorphBind>,
    #[serde(rename = "textureTransformBinds", default)]
    texture_transform_binds: Vec<Vrm10TexTransformBind>,
    #[serde(rename = "materialColorBinds", default)]
    material_color_binds: Vec<Vrm10MatColorBind>,
}

#[derive(Deserialize)]
struct Vrm10MorphBind {
    node: usize,
    index: usize,
    #[serde(default = "default_one")]
    weight: f32,
}

#[derive(Deserialize)]
struct Vrm10TexTransformBind {
    material: usize,
    #[serde(default = "default_scale")]
    scale: [f32; 2],
    #[serde(default)]
    offset: [f32; 2],
}

#[derive(Deserialize)]
struct Vrm10MatColorBind {
    material: usize,
    #[serde(rename = "type")]
    kind: String,
    #[serde(rename = "targetValue")]
    target_value: [f32; 4],
}

impl Vrm10Ext {
    pub(super) fn into_parts(self, springs: Vec<ParsedSpringChain>) -> ExtractedExtParts {
        let name = self
            .meta
            .and_then(|m| m.name)
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "VRM 1.0 Avatar".to_owned());
        let bones = self.humanoid.map_or_else(BTreeMap::new, |h| {
            h.human_bones
                .into_iter()
                .filter_map(|(k, v)| parse_humanoid_bone_name(&k).map(|b| (b, v.node)))
                .collect()
        });
        let expressions = self.expressions.map_or_else(Vec::new, convert_vrm10_exprs);
        ExtractedExtParts {
            name,
            bones,
            expressions,
            springs,
        }
    }
}

fn convert_vrm10_exprs(exprs: Vrm10Expressions) -> Vec<VrmExpressionBinding> {
    exprs
        .preset
        .into_iter()
        .chain(exprs.custom)
        .map(|(name, entry)| convert_vrm10_entry(name, entry))
        .collect()
}

fn convert_vrm10_entry(name: String, entry: Vrm10ExpressionEntry) -> VrmExpressionBinding {
    let morph_binds = entry
        .morph_target_binds
        .into_iter()
        .map(|b| MorphBind {
            target_node_or_mesh: b.node,
            morph_index: b.index,
            weight: b.weight.clamp(0.0, 1.0),
        })
        .collect();
    let texture_transform_binds = entry
        .texture_transform_binds
        .into_iter()
        .map(|b| TextureTransformBind {
            material_index: b.material,
            scale: b.scale,
            offset: b.offset,
        })
        .collect();
    let material_color_binds = entry
        .material_color_binds
        .into_iter()
        .filter_map(|b| {
            let channel = match b.kind.as_str() {
                "color" => MaterialColorChannel::BaseColor,
                "shadeColor" => MaterialColorChannel::ShadeColor,
                _ => return None,
            };
            Some(MaterialColorBind {
                material_index: b.material,
                channel,
                target_value: b.target_value,
            })
        })
        .collect();
    VrmExpressionBinding {
        name,
        is_binary: entry.is_binary,
        morph_binds,
        texture_transform_binds,
        material_color_binds,
    }
}

const fn default_one() -> f32 {
    1.0
}
const fn default_scale() -> [f32; 2] {
    [1.0; 2]
}

#[cfg(test)]
mod tests {
    use super::Vrm10Ext;
    use crate::types::MaterialColorChannel;

    #[test]
    fn converts_vrm10_schema_with_texture_and_color_binds() -> Result<(), serde_json::Error> {
        let ext: Vrm10Ext = serde_json::from_str(
            r#"{
                "meta": { "name": "ScarfVrm" },
                "expressions": {
                    "preset": {
                        "happy": {
                            "isBinary": true,
                            "morphTargetBinds": [
                                { "node": 0, "index": 1 }
                            ],
                            "textureTransformBinds": [
                                { "material": 2, "offset": [0.5, 0.0] }
                            ],
                            "materialColorBinds": [
                                { "material": 2, "type": "color", "targetValue": [1.0, 0.8, 0.8, 1.0] },
                                { "material": 2, "type": "shadeColor", "targetValue": [0.4, 0.5, 0.6, 1.0] }
                            ]
                        }
                    },
                    "custom": {
                        "scarfWink": {
                            "textureTransformBinds": [{ "material": 2, "scale": [0.25, 0.5], "offset": [0.75, 0.5] }]
                        }
                    }
                }
            }"#,
        )?;
        let parts = ext.into_parts(Vec::new());
        assert_eq!(parts.name, "ScarfVrm");
        assert_eq!(parts.expressions.len(), 2);
        let happy = &parts.expressions[0];
        assert!(happy.is_binary);
        assert_eq!(happy.morph_binds[0].weight, 1.0);
        assert_eq!(happy.texture_transform_binds[0].material_index, 2);
        assert_eq!(happy.texture_transform_binds[0].scale, [1.0, 1.0]);
        assert_eq!(
            happy.material_color_binds[0].channel,
            MaterialColorChannel::BaseColor
        );
        assert_eq!(
            happy.material_color_binds[1].channel,
            MaterialColorChannel::ShadeColor
        );
        assert_eq!(parts.expressions[1].name, "scarfWink");
        Ok(())
    }
}
