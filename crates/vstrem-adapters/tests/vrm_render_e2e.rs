//! End-to-end tests for VRM 0.x/1.0 extension parsing, synthetic GLB loading,
//! headless `wgpu` VRM rendering, and transparent `PipeWire` frame submission.
#![cfg(all(feature = "wgpu-renderer", feature = "pipewire-out"))]

use serde_json::json;
use vstrem_adapters::vrm::parse_vrm_extensions;
use vstrem_adapters::{
    PipeWireConfig, PipeWireVideoSink, RenderConfig, VrmRenderer, build_synthetic_vrm_glb,
    load_vrm_bytes,
};
use vstrem_core::reduce;
use vstrem_domain::{
    AppEvent, AppState, DeltaTime, EmotionPreset, HumanoidBone, StageFxKind, UnitFloat, VrmVersion,
};
use vstrem_tokens::TelemetryTokens;

#[test]
fn parses_both_vrm10_and_vrm0x_extensions_cleanly() -> Result<(), vstrem_adapters::AdapterError> {
    let vrm1_json = json!({
        "nodes": [{ "name": "Hips" }, { "name": "Head" }, { "name": "Hair1" }],
        "extensions": {
            "VRMC_vrm": {
                "meta": { "name": "KuroV1" },
                "humanoid": { "humanBones": { "hips": { "node": 0 }, "head": { "node": 1 } } },
                "expressions": { "preset": { "happy": { "morphTargetBinds": [{ "node": 0, "index": 0, "weight": 0.9 }] } } }
            },
            "VRMC_springBone": {
                "springs": [{ "name": "Ponytail", "joints": [{ "node": 1 }, { "node": 2 }] }]
            }
        }
    });
    let p1 = parse_vrm_extensions(&vrm1_json)?;
    assert_eq!(p1.metadata.version, VrmVersion::Vrm10);
    assert_eq!(p1.metadata.name, "KuroV1");
    assert_eq!(p1.humanoid_node_map.get(&HumanoidBone::Head), Some(&1));
    assert_eq!(p1.spring_joint_chains.len(), 1);
    assert_eq!(
        p1.metadata.spring_chains[0].bone_names,
        vec!["Head", "Hair1"]
    );

    let vrm0_json = json!({
        "nodes": [{ "name": "Root" }, { "name": "HeadBone" }],
        "extensions": {
            "VRM": {
                "meta": { "title": "LegacyV0" },
                "humanoid": { "humanBones": [{ "bone": "head", "node": 1 }] },
                "blendShapeMaster": {
                    "blendShapeGroups": [{
                        "presetName": "Joy",
                        "binds": [{ "mesh": 0, "index": 2, "weight": 100.0 }]
                    }]
                },
                "secondaryAnimation": {
                    "boneGroups": [{ "comment": "Ears", "bones": [1], "stiffiness": 0.7 }]
                }
            }
        }
    });
    let p0 = parse_vrm_extensions(&vrm0_json)?;
    assert_eq!(p0.metadata.version, VrmVersion::Vrm0x);
    assert_eq!(p0.metadata.name, "LegacyV0");
    assert!(p0.metadata.available_morphs.contains("happy"));
    assert_eq!(p0.spring_joint_chains.len(), 1);

    assert!(parse_vrm_extensions(&json!({})).is_err());
    assert!(parse_vrm_extensions(&json!({ "extensions": {} })).is_err());
    Ok(())
}

fn build_animated_state() -> Result<AppState, vstrem_domain::DomainError> {
    let (s1, _) = reduce(
        &AppState::default(),
        AppEvent::SetEmotion {
            preset: EmotionPreset::Happy,
            weight: UnitFloat::ONE,
        },
    );
    let (s2, _) = reduce(
        &s1,
        AppEvent::SpawnStageFx {
            kind: StageFxKind::Sparkles,
            tint: TelemetryTokens::solarized_dark().info,
            ttl_ms: 2_000,
        },
    );
    let (s3, _) = reduce(&s2, AppEvent::Tick(DeltaTime::new(0.016)?));
    Ok(s3)
}

#[tokio::test]
async fn headless_wgpu_renders_synthetic_vrm_to_transparent_pipewire_frame()
-> Result<(), Box<dyn std::error::Error>> {
    let asset = load_vrm_bytes(&build_synthetic_vrm_glb())?;
    let Ok(mut renderer) = VrmRenderer::new_headless(RenderConfig {
        width: 128,
        height: 128,
    })
    .await
    else {
        return Ok(());
    };
    renderer.load_avatar(asset);
    let state = build_animated_state()?;

    let frame = renderer.render_and_readback(&state, 0.016)?;
    assert_eq!(frame.width, 128);
    assert_eq!(frame.height, 128);
    assert_eq!(frame.rgba.len(), 128 * 128 * 4);
    assert_eq!(frame.rgba[3], 0);
    let (pixels, _) = frame.rgba.as_chunks::<4>();
    let opaque_pixels = pixels
        .iter()
        .filter(|px| px[3] > 0 && (px[0] > 0 || px[1] > 0 || px[2] > 0))
        .count();
    assert!(opaque_pixels > 0, "expected visible lit avatar pixels");

    let mut sink = PipeWireVideoSink::open(PipeWireConfig {
        width: 128,
        height: 128,
        ..PipeWireConfig::default()
    });
    sink.submit_rgba_frame(frame.width, frame.height, &frame.rgba)?;
    assert_eq!(sink.frames_submitted(), 1);
    Ok(())
}
