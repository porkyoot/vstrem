//! Serde JSON schema for VRM 1.0 (`VRMC_vrm` + `VRMC_springBone`).

use std::collections::BTreeMap;

use serde::Deserialize;
use vstrem_domain::UnitFloat;

use super::bones::parse_humanoid_bone_name;
use super::types::{ExtractedExtParts, MorphBind, ParsedSpringChain, VrmExpressionBinding};

#[derive(Deserialize, Default)]
pub(super) struct Vrm10Ext {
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
}

#[derive(Deserialize, Default)]
struct Vrm10ExpressionEntry {
    #[serde(rename = "morphTargetBinds", default)]
    morph_target_binds: Vec<Vrm10MorphBind>,
}

#[derive(Deserialize)]
struct Vrm10MorphBind {
    node: usize,
    index: usize,
    #[serde(default = "default_one")]
    weight: f32,
}

#[derive(Deserialize, Default)]
pub(super) struct Vrm10SpringExt {
    #[serde(default)]
    springs: Vec<Vrm10Spring>,
}

#[derive(Deserialize, Default)]
struct Vrm10Spring {
    name: Option<String>,
    #[serde(default)]
    joints: Vec<Vrm10SpringJoint>,
}

#[derive(Deserialize)]
struct Vrm10SpringJoint {
    node: usize,
    #[serde(default = "default_half")]
    stiffness: f32,
    #[serde(rename = "dragForce", default = "default_drag")]
    drag_force: f32,
    #[serde(rename = "gravityPower", default = "default_gravity")]
    gravity_power: f32,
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
        let expressions = self.expressions.map_or_else(Vec::new, |e| {
            e.preset
                .into_iter()
                .map(|(k, v)| VrmExpressionBinding {
                    name: k,
                    morph_binds: v
                        .morph_target_binds
                        .into_iter()
                        .map(|b| MorphBind {
                            target_node_or_mesh: b.node,
                            morph_index: b.index,
                            weight: b.weight.clamp(0.0, 1.0),
                        })
                        .collect(),
                })
                .collect()
        });
        ExtractedExtParts {
            name,
            bones,
            expressions,
            springs,
        }
    }
}

impl Vrm10SpringExt {
    pub(super) fn into_chains(self) -> Vec<ParsedSpringChain> {
        self.springs
            .into_iter()
            .enumerate()
            .filter_map(|(idx, s)| {
                let first = s.joints.first()?;
                let name = s
                    .name
                    .filter(|n| !n.trim().is_empty())
                    .unwrap_or_else(|| format!("spring_{idx}"));
                Some(ParsedSpringChain {
                    name,
                    stiffness: UnitFloat::clamped(first.stiffness),
                    drag_force: UnitFloat::clamped(first.drag_force),
                    gravity_power: UnitFloat::clamped(first.gravity_power),
                    joint_nodes: s.joints.into_iter().map(|j| j.node).collect(),
                })
            })
            .collect()
    }
}

const fn default_one() -> f32 {
    1.0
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

#[cfg(test)]
mod tests {
    use super::{Vrm10Ext, Vrm10SpringExt};

    #[test]
    fn converts_vrm10_schema_into_parts() -> Result<(), serde_json::Error> {
        let ext: Vrm10Ext = serde_json::from_str(r#"{"meta":{"name":"A"}}"#)?;
        let springs: Vrm10SpringExt = serde_json::from_str(r#"{"springs":[]}"#)?;
        let parts = ext.into_parts(springs.into_chains());
        assert_eq!(parts.name, "A");
        Ok(())
    }
}
