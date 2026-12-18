//! Serde JSON schema for VRM 1.0 `VRMC_springBone` secondary physics chains.

use serde::Deserialize;
use vstrem_domain::UnitFloat;

use super::types::ParsedSpringChain;

#[derive(Deserialize, Default)]
pub struct Vrm10SpringExt {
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

#[derive(Deserialize, Default)]
pub struct Vrm0xSecondary {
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

pub fn convert_vrm0x_springs(sec: Option<Vrm0xSecondary>) -> Vec<ParsedSpringChain> {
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

#[cfg(test)]
mod tests {
    use super::{Vrm0xSecondary, Vrm10SpringExt, convert_vrm0x_springs};

    #[test]
    fn converts_vrm10_spring_chains() -> Result<(), serde_json::Error> {
        let ext: Vrm10SpringExt = serde_json::from_str(
            r#"{"springs":[{"name":"Hair","joints":[{"node":1},{"node":2}]}]}"#,
        )?;
        let chains = ext.into_chains();
        assert_eq!(chains.len(), 1);
        assert_eq!(chains[0].name, "Hair");
        assert_eq!(chains[0].joint_nodes, vec![1, 2]);
        Ok(())
    }

    #[test]
    fn converts_vrm0x_springs_with_defaults_and_empty_filtering() -> Result<(), serde_json::Error> {
        let sec: Vrm0xSecondary = serde_json::from_str(
            r#"{"boneGroups":[
                {"comment":"Empty","bones":[]},
                {"comment":"   ","bones":[3,4]}
            ]}"#,
        )?;
        let chains = convert_vrm0x_springs(Some(sec));
        assert_eq!(chains.len(), 1);
        assert_eq!(chains[0].name, "spring_1");
        assert_eq!(chains[0].joint_nodes, vec![3, 4]);
        assert!((chains[0].stiffness.get() - 0.5).abs() < 1e-6);
        assert!((chains[0].drag_force.get() - 0.4).abs() < 1e-6);
        assert!((chains[0].gravity_power.get() - 0.1).abs() < 1e-6);
        Ok(())
    }
}
