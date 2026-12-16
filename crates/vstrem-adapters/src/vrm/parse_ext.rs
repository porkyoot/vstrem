//! Pure JSON parsing of VRM 0.x (`VRM`) and VRM 1.0 (`VRMC_vrm`, `VRMC_springBone`) extensions.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use vstrem_domain::{HumanoidBone, SpringBoneChain, VrmMetadata, VrmVersion};

use super::schema::Vrm10Ext;
use super::schema_spring::Vrm10SpringExt;
use super::schema_vrm0x::Vrm0xExt;
use super::types::{ExtractedExtParts, ParsedSpringChain, VrmExpressionBinding};
use crate::error::AdapterError;

/// Pure structural extension data extracted from a glTF root JSON object.
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedVrmExtensions {
    /// Domain VRM metadata (`name`, `version`, `humanoid_bones`, `available_morphs`, `spring_chains`).
    pub metadata: VrmMetadata,
    /// Mapping from standard [`HumanoidBone`] to glTF node index.
    pub humanoid_node_map: BTreeMap<HumanoidBone, usize>,
    /// Mapping from VRM expression name to morph target indices.
    pub expression_bindings: Vec<VrmExpressionBinding>,
    /// Ordered glTF node index chains for `SpringBone` physics simulation.
    pub spring_joint_chains: Vec<ParsedSpringChain>,
}

/// Parses VRM 0.x (`extensions.VRM`) or VRM 1.0 (`extensions.VRMC_vrm` + `VRMC_springBone`)
/// from a glTF root JSON value.
///
/// # Errors
///
/// Returns [`AdapterError::VrmParse`] if neither `VRMC_vrm` nor `VRM` extension is present
/// or if the extension JSON is malformed.
pub fn parse_vrm_extensions(root: &Value) -> Result<ParsedVrmExtensions, AdapterError> {
    let extensions = root
        .get("extensions")
        .and_then(Value::as_object)
        .ok_or_else(|| AdapterError::VrmParse("glTF root has no extensions object".to_owned()))?;
    extensions.get("VRMC_vrm").map_or_else(
        || {
            extensions.get("VRM").map_or_else(
                || {
                    Err(AdapterError::VrmParse(
                        "glTF extensions contain neither VRMC_vrm (1.0) nor VRM (0.x)".to_owned(),
                    ))
                },
                |vrm0| parse_vrm0x(root, vrm0),
            )
        },
        |vrm1| parse_vrm10(root, vrm1, extensions.get("VRMC_springBone")),
    )
}

fn parse_vrm10(
    root: &Value,
    vrm1_val: &Value,
    spring_val: Option<&Value>,
) -> Result<ParsedVrmExtensions, AdapterError> {
    let ext: Vrm10Ext = serde_json::from_value(vrm1_val.clone())
        .map_err(|e| AdapterError::VrmParse(format!("invalid VRMC_vrm: {e}")))?;
    let springs = spring_val
        .and_then(|v| serde_json::from_value::<Vrm10SpringExt>(v.clone()).ok())
        .map_or_else(Vec::new, Vrm10SpringExt::into_chains);
    let parts = ext.into_parts(springs);
    Ok(finalize_extensions(root, VrmVersion::Vrm10, parts))
}

fn parse_vrm0x(root: &Value, vrm0_val: &Value) -> Result<ParsedVrmExtensions, AdapterError> {
    let ext: Vrm0xExt = serde_json::from_value(vrm0_val.clone())
        .map_err(|e| AdapterError::VrmParse(format!("invalid VRM 0.x: {e}")))?;
    let mat_names = collect_material_names(root);
    Ok(finalize_extensions(
        root,
        VrmVersion::Vrm0x,
        ext.into_parts(&mat_names),
    ))
}

fn collect_material_names(root: &Value) -> BTreeMap<String, usize> {
    let mut map = BTreeMap::new();
    if let Some(mats) = root.get("materials").and_then(Value::as_array) {
        for (idx, mat) in mats.iter().enumerate() {
            if let Some(name) = mat.get("name").and_then(Value::as_str) {
                map.entry(name.to_owned()).or_insert(idx);
            }
        }
    }
    map
}

fn finalize_extensions(
    root: &Value,
    version: VrmVersion,
    parts: ExtractedExtParts,
) -> ParsedVrmExtensions {
    let mut metadata = VrmMetadata::new(parts.name, version);
    metadata.humanoid_bones = parts.bones.keys().copied().collect();
    metadata.available_morphs = parts
        .expressions
        .iter()
        .map(|b| b.name.clone())
        .collect::<BTreeSet<_>>();
    metadata.spring_chains = parts
        .springs
        .iter()
        .map(|chain| SpringBoneChain {
            name: chain.name.clone(),
            bone_names: chain
                .joint_nodes
                .iter()
                .map(|&idx| node_name(root, idx))
                .collect(),
            stiffness: chain.stiffness,
            drag_force: chain.drag_force,
            gravity_power: chain.gravity_power,
        })
        .collect();
    ParsedVrmExtensions {
        metadata,
        humanoid_node_map: parts.bones,
        expression_bindings: parts.expressions,
        spring_joint_chains: parts.springs,
    }
}

fn node_name(root: &Value, index: usize) -> String {
    root.get("nodes")
        .and_then(Value::as_array)
        .and_then(|nodes| nodes.get(index))
        .and_then(|node| node.get("name"))
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .map_or_else(|| format!("node_{index}"), ToOwned::to_owned)
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use vstrem_domain::VrmVersion;

    use super::parse_vrm_extensions;
    use crate::error::AdapterError;

    #[test]
    fn rejects_missing_extensions_and_parses_vrm10_meta() -> Result<(), AdapterError> {
        assert!(parse_vrm_extensions(&json!({})).is_err());
        let parsed = parse_vrm_extensions(&json!({
            "extensions": { "VRMC_vrm": { "meta": { "name": "UnitTestVrm" } } }
        }))?;
        assert_eq!(parsed.metadata.version, VrmVersion::Vrm10);
        assert_eq!(parsed.metadata.name, "UnitTestVrm");
        Ok(())
    }
}
