//! Architectural DAG isolation contract for `vstrem-camd` (`ADR-0003` & Lot 2).
//!
//! Verifies via `cargo metadata` (feature-resolved package graph) and `cargo tree -e normal`
//! that `vstrem-camd` never pulls GUI, GPU, glTF/VRM, or desktop input crates.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::ffi::OsString;
use std::process::Command;

use serde_json::Value;

const FORBIDDEN_NORMAL_DEPS: &[&str] = &[
    "egui",
    "egui-wgpu",
    "egui-winit",
    "wgpu",
    "vello_cpu",
    "gltf",
    "vstrem-vrm",
    "vstrem-ui-layout",
    "vstrem-ui-theme",
    "gilrs",
    "evdev",
];

#[derive(Default)]
struct PkgSpec {
    features: BTreeMap<String, Vec<String>>,
    deps: Vec<DepSpec>,
}

struct DepSpec {
    pkg_name: String,
    dep_key: String,
    optional: bool,
    uses_default: bool,
    features: Vec<String>,
}

#[derive(Default)]
struct ExpandedFeatures {
    enabled_deps: BTreeSet<String>,
    forwarded: BTreeMap<String, BTreeSet<String>>,
}

fn str_list(val: Option<&Value>) -> Vec<String> {
    val.and_then(Value::as_array).map_or_default(|arr| {
        arr.iter()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect()
    })
}

fn parse_dep_spec(d: &Value) -> Option<DepSpec> {
    if !d.get("kind").is_none_or(Value::is_null) {
        return None;
    }
    let pkg_name = d.get("name")?.as_str()?.to_owned();
    let dep_key = d
        .get("rename")
        .and_then(Value::as_str)
        .unwrap_or(&pkg_name)
        .to_owned();
    Some(DepSpec {
        pkg_name,
        dep_key,
        optional: d.get("optional").and_then(Value::as_bool).unwrap_or(false),
        uses_default: d
            .get("uses_default_features")
            .and_then(Value::as_bool)
            .unwrap_or(true),
        features: str_list(d.get("features")),
    })
}

fn parse_pkg_features(pkg: &Value) -> BTreeMap<String, Vec<String>> {
    let Some(fmap) = pkg.get("features").and_then(Value::as_object) else {
        return BTreeMap::new();
    };
    fmap.iter()
        .map(|(k, vals)| (k.clone(), str_list(Some(vals))))
        .collect()
}

fn parse_pkg_specs(meta: &Value) -> Result<BTreeMap<String, PkgSpec>, String> {
    let packages = meta
        .get("packages")
        .and_then(Value::as_array)
        .ok_or_else(|| "missing packages array".to_owned())?;
    let mut out = BTreeMap::new();
    for pkg in packages {
        let Some(name) = pkg.get("name").and_then(Value::as_str) else {
            continue;
        };
        let deps = pkg
            .get("dependencies")
            .and_then(Value::as_array)
            .map_or_default(|arr| arr.iter().filter_map(parse_dep_spec).collect());
        out.insert(
            name.to_owned(),
            PkgSpec {
                features: parse_pkg_features(pkg),
                deps,
            },
        );
    }
    Ok(out)
}

fn apply_feature_token(
    tok: &str,
    spec: &PkgSpec,
    local: &mut BTreeSet<String>,
    exp: &mut ExpandedFeatures,
) -> Option<String> {
    if let Some(dep_name) = tok.strip_prefix("dep:") {
        exp.enabled_deps.insert(dep_name.to_owned());
        return None;
    }
    if let Some((dep_part, sub)) = tok.split_once('/') {
        let dep_clean = dep_part.strip_suffix('?').unwrap_or(dep_part);
        if !dep_part.ends_with('?') {
            exp.enabled_deps.insert(dep_clean.to_owned());
        }
        exp.forwarded
            .entry(dep_clean.to_owned())
            .or_default()
            .insert(sub.to_owned());
        return None;
    }
    exp.enabled_deps.insert(tok.to_owned());
    (spec.features.contains_key(tok) && local.insert(tok.to_owned())).then(|| tok.to_owned())
}

fn expand_pkg_features(spec: &PkgSpec, seed: &BTreeSet<String>) -> ExpandedFeatures {
    let mut local = seed.clone();
    let mut queue: VecDeque<String> = seed.iter().cloned().collect();
    let mut exp = ExpandedFeatures::default();
    while let Some(feat) = queue.pop_front() {
        let Some(tokens) = spec.features.get(&feat) else {
            continue;
        };
        for tok in tokens {
            if let Some(next_feat) = apply_feature_token(tok, spec, &mut local, &mut exp) {
                queue.push_back(next_feat);
            }
        }
    }
    exp
}

fn activate_dep_features(
    dep: &DepSpec,
    exp: &ExpandedFeatures,
    active_feats: &mut BTreeMap<String, BTreeSet<String>>,
) -> bool {
    if dep.optional && !exp.enabled_deps.contains(&dep.dep_key) {
        return false;
    }
    let entry = active_feats.entry(dep.pkg_name.clone()).or_default();
    let prev_len = entry.len();
    let first_visit = entry.is_empty();
    if dep.uses_default {
        entry.insert("default".to_owned());
    }
    entry.extend(dep.features.iter().cloned());
    if let Some(fwd) = exp.forwarded.get(&dep.dep_key) {
        entry.extend(fwd.iter().cloned());
    }
    first_visit || entry.len() != prev_len
}

fn resolve_normal_deps_from_metadata(
    specs: &BTreeMap<String, PkgSpec>,
    root_pkg: &str,
) -> BTreeSet<String> {
    let mut active_feats: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    active_feats
        .entry(root_pkg.to_owned())
        .or_default()
        .insert("default".to_owned());
    let mut queue = VecDeque::from([root_pkg.to_owned()]);
    while let Some(pkg_name) = queue.pop_front() {
        let Some(spec) = specs.get(&pkg_name) else {
            continue;
        };
        let seed = active_feats.get(&pkg_name).cloned().unwrap_or_default();
        let exp = expand_pkg_features(spec, &seed);
        for dep in &spec.deps {
            if activate_dep_features(dep, &exp, &mut active_feats) {
                queue.push_back(dep.pkg_name.clone());
            }
        }
    }
    active_feats.into_keys().collect()
}

fn cargo_cmd_stdout(args: &[&str]) -> Result<Vec<u8>, String> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"));
    let out = Command::new(cargo)
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .map_err(|e| format!("failed to run cargo {args:?}: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "cargo {args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(out.stdout)
}

fn find_leaked(pkgs: &BTreeSet<String>) -> Vec<&'static str> {
    FORBIDDEN_NORMAL_DEPS
        .iter()
        .copied()
        .filter(|&f| pkgs.contains(f))
        .collect()
}

#[test]
fn vstrem_camd_normal_dependencies_exclude_ui_gpu_vrm_and_desktop_input() -> Result<(), String> {
    let meta_bytes = cargo_cmd_stdout(&["metadata", "--format-version", "1"])?;
    let meta: Value =
        serde_json::from_slice(&meta_bytes).map_err(|e| format!("parse metadata json: {e}"))?;
    let normal_deps = resolve_normal_deps_from_metadata(&parse_pkg_specs(&meta)?, "vstrem-camd");
    assert!(normal_deps.contains("vstrem-camd") && normal_deps.contains("vstrem-adapters"));
    assert_eq!(find_leaked(&normal_deps), Vec::<&str>::new());

    let tree_bytes = cargo_cmd_stdout(&[
        "tree",
        "-p",
        "vstrem-camd",
        "-e",
        "normal",
        "--prefix",
        "none",
    ])?;
    let tree_pkgs: BTreeSet<String> = String::from_utf8_lossy(&tree_bytes)
        .lines()
        .filter_map(|line| line.split_whitespace().next().map(str::to_owned))
        .collect();
    assert_eq!(find_leaked(&tree_pkgs), Vec::<&str>::new());
    Ok(())
}
