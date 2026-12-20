//! Lot 7 TDD verification of shared pure hit-testing (`StudioNavRail`, `SegmentedGroup`)
//! and true camera-facing SDF particle billboards in `VrmRenderer`.

#![cfg(all(feature = "egui-painter", feature = "wgpu-renderer"))]

use core::f32::consts::FRAC_PI_2;

use egui::{Pos2, Rect, Vec2};
use glam::Vec3;
use vstrem_adapters::{
    RenderConfig, VrmRenderer,
    ui_painter::{
        compute_nav_rail_rects, compute_segmented_rects, hit_test_nav_rail,
        hit_test_segmented_group,
    },
};
use vstrem_domain::{AppState, StageFxInstance, StageFxKind};
use vstrem_i18n::I18nKey;
use vstrem_ui_layout::{
    IconGlyph, InteractionState, SegmentedGroupKind, SegmentedGroupMolecule, SegmentedItem,
    SegmentedSeparator, WidgetId,
};

#[test]
fn nav_rail_shared_geometry_hits_full_56px_vcam_collapse_theme_and_6_destinations() {
    let rail = Rect::from_min_size(Pos2::ZERO, Vec2::new(88.0, 900.0));
    let slots = compute_nav_rail_rects(rail);

    // Bottom edge of 56x56 VCam FAB (y = 68, previously broken by < 56 cutoff):
    assert!(slots.vcam.contains(Pos2::new(44.0, 68.0)));
    assert_eq!(
        hit_test_nav_rail(rail, Pos2::new(44.0, 68.0)),
        I18nKey::ShellVirtualCamera
    );

    // Bottom half of 56x56 Collapse button (y = 130, previously misrouted to NavLive!):
    assert!(slots.collapse.contains(Pos2::new(44.0, 130.0)));
    assert_eq!(
        hit_test_nav_rail(rail, Pos2::new(44.0, 130.0)),
        I18nKey::ShellInspectorCollapse
    );

    // Top half of 56x56 Theme button (y = 900 - 68 = 832, previously misrouted to NavSystem!):
    assert!(slots.theme.contains(Pos2::new(44.0, 832.0)));
    assert_eq!(
        hit_test_nav_rail(rail, Pos2::new(44.0, 832.0)),
        I18nKey::ShellThemeToggle
    );

    for (expected_key, dest_rect) in slots.dests {
        assert_eq!(hit_test_nav_rail(rail, dest_rect.center()), expected_key);
    }
}

fn sample_three_segment_items() -> Vec<SegmentedItem> {
    vec![
        SegmentedItem {
            id: WidgetId(10),
            label: I18nKey::NavLive,
            icon: IconGlyph::Camera,
        },
        SegmentedItem {
            id: WidgetId(11),
            label: I18nKey::NavAvatar,
            icon: IconGlyph::Avatar,
        },
        SegmentedItem {
            id: WidgetId(12),
            label: I18nKey::NavFace,
            icon: IconGlyph::Face,
        },
    ]
}

#[test]
fn connected_segmented_group_respects_15pct_selected_expansion() {
    let connected = SegmentedGroupMolecule {
        id: WidgetId(100),
        role_label: I18nKey::NavLive,
        kind: SegmentedGroupKind::ExclusiveConnected,
        items: sample_three_segment_items(),
        selected_index: 0,
        state: InteractionState::Resting,
    };
    let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(300.0, 56.0));
    let seg_rects = compute_segmented_rects(rect, &connected);
    assert_eq!(seg_rects.len(), 3);
    assert!(seg_rects[0].max.x > 104.0);
    let edge_pt = Pos2::new(seg_rects[0].max.x - 1.5, rect.center().y);
    assert_eq!(
        hit_test_segmented_group(rect, &connected, edge_pt),
        Some((WidgetId(10), I18nKey::NavLive))
    );
}

#[test]
fn dot_segmented_chip_respects_20px_gaps_across_all_segments() {
    let items = sample_three_segment_items();
    let dot_chip = SegmentedGroupMolecule {
        id: WidgetId(101),
        role_label: I18nKey::NavLive,
        kind: SegmentedGroupKind::CustomChip(SegmentedSeparator::Dot),
        items: items.clone(),
        selected_index: 2,
        state: InteractionState::Resting,
    };
    let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(300.0, 56.0));
    let dot_rects = compute_segmented_rects(rect, &dot_chip);
    assert!(((dot_rects[1].min.x - dot_rects[0].max.x) - 20.0).abs() < 1e-4);
    for (idx, r) in dot_rects.iter().enumerate() {
        assert_eq!(
            hit_test_segmented_group(rect, &dot_chip, r.center()),
            Some((items[idx].id, items[idx].label))
        );
    }
}

#[tokio::test]
async fn particle_quads_orient_as_camera_facing_circular_sdf_billboards_from_side_yaw()
-> Result<(), Box<dyn std::error::Error>> {
    let Ok(mut renderer) = VrmRenderer::new_headless(RenderConfig {
        width: 240,
        height: 240,
    })
    .await
    else {
        return Ok(());
    };
    let mut state = AppState::default();
    state.camera.yaw_rad = FRAC_PI_2;
    state.camera.pitch_rad = 0.0;
    state.camera.target = Vec3::new(0.0, 1.35, 0.0);
    state.camera.distance = 1.2;
    state.stage_fx.active.push(StageFxInstance {
        id: 1,
        kind: StageFxKind::Sparkles,
        position: Vec3::new(0.0, 1.35, 0.0),
        velocity: Vec3::ZERO,
        tint: state.lighting.key_light.color,
        ttl_ms: 1_000,
    });
    let frame = renderer.render_and_readback(&state, 0.0)?;
    let visible_px = frame
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|px| px[3] > 24)
        .count();
    assert!(
        visible_px >= 40,
        "side-view camera (yaw=90deg) must see true camera-facing billboard, got {visible_px} px"
    );
    Ok(())
}
