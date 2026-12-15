//! Serde JSON schema for legacy VRM 0.x (`VRM`).

use std::collections::BTreeMap;

use serde::Deserialize;
use vstrem_domain::UnitFloat;

use super::bones::{normalize_vrm0x_preset_name, parse_humanoid_bone_name};
use super::types::{ExtractedExtParts, MorphBind, ParsedSpringChain, VrmExpressionBinding};

#[derive(Deserialize, Default)]
pub(super) struct Vrm0xExt {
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
    #[serde(default)]
    binds: Vec<Vrm0xMorphBind>,
}

#[derive(Deserialize)]
struct Vrm0xMorphBind {
    mesh: usize,
    index: usize,
    #[serde(default = "default_hundred")]
    weight: f32,
}

#[derive(Deserialize, Default)]
struct Vrm0xSecondary {
    #[serde(rename = "boneGroups", default)]
    bone_groups: Vec<Vrm0xBoneGroup>,
}

#[derive(Deserialize, Default)]
struct Vrm0xBoneGroup {
    comment: Option<String>,
    #[serde(default)]
    bones: Vec<usize>,
    #[serde(default = "default_half")]
    stiffiness: f32,
    #[serde(rename = "dragForce", default = "default_drag")]
    drag_force: f32,
    #[serde(rename = "gravityPower", default = "default_gravity")]
    gravity_power: f32,
}

impl Vrm0xExt {
    pub(super) fn into_parts(self) -> ExtractedExtParts {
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
        let expressions = convert_vrm0x_expressions(self.blend_shape_master);
        let springs = convert_vrm0x_springs(self.secondary_animation);
        ExtractedExtParts {
            name,
            bones,
            expressions,
            springs,
        }
    }
}

fn convert_vrm0x_expressions(master: Option<Vrm0xBlendMaster>) -> Vec<VrmExpressionBinding> {
    master.map_or_else(Vec::new, |m| {
        m.blend_shape_groups
            .into_iter()
            .filter_map(|g| {
                let raw = g.preset_name.or(g.name)?;
                Some(VrmExpressionBinding {
                    name: normalize_vrm0x_preset_name(&raw),
                    morph_binds: g
                        .binds
                        .into_iter()
                        .map(|b| MorphBind {
                            target_node_or_mesh: b.mesh,
                            morph_index: b.index,
                            weight: (b.weight / 100.0).clamp(0.0, 1.0),
                        })
                        .collect(),
                })
            })
            .collect()
    })
}

fn convert_vrm0x_springs(sec: Option<Vrm0xSecondary>) -> Vec<ParsedSpringChain> {
    sec.map_or_else(Vec::new, |s| {
        s.bone_groups
            .into_iter()
            .enumerate()
            .filter(|(_, g)| !g.bones.is_empty())
            .map(|(idx, g)| ParsedSpringChain {
                name: g
                    .comment
                    .filter(|c| !c.trim().is_empty())
                    .unwrap_or_else(|| format!("spring_{idx}")),
                joint_nodes: g.bones,
                stiffness: UnitFloat::clamped(g.stiffiness),
                drag_force: UnitFloat::clamped(g.drag_force),
                gravity_power: UnitFloat::clamped(g.gravity_power),
            })
            .collect()
    })
}

const fn default_half() -> f32 {
    0.5
}
const fn default_drag() -> f32 {
    0.4
}
const fn default_gravity() -> f32 {
    0.1
}
const fn default_hundred() -> f32 {
    100.0
}

#[cfg(test)]
mod tests {
    use super::Vrm0xExt;

    #[test]
    fn converts_vrm0x_schema_into_parts() -> Result<(), serde_json::Error> {
        let ext: Vrm0xExt = serde_json::from_str(r#"{"meta":{"title":"Legacy"}}"#)?;
        let parts = ext.into_parts();
        assert_eq!(parts.name, "Legacy");
        Ok(())
    }
}
