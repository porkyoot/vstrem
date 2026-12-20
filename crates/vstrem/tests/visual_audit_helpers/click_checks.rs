//! Navigation Rail and Safe-Stream Staging Bar sub-rectangle click verifiers.

use std::path::Path;

use glam::Vec2;
use vstrem::actor::HeadlessActor;
use vstrem::studio_driver::StudioFrameDriver;
use vstrem_adapters::{
    build_asymmetric_calibration_vrm, load_vrm_bytes, load_vrm_file,
    ui_painter::compute_nav_rail_rects,
};
use vstrem_core::dispatch_event;
use vstrem_domain::{AmbianceSubView, AppEvent, AvatarAssetPath, StudioRoute};
use vstrem_i18n::I18nKey;

use crate::e2e_harness::{click_at, find_control};
use crate::visual_audit_helpers::ctrl_to_egui_rect;

pub fn load_etoile5_or_fallback(actor: &mut HeadlessActor, driver: Option<&mut StudioFrameDriver>) {
    let etoile_path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../avatars/Etoile5_VTuber.vrm");
    let asset = if etoile_path.exists() {
        load_vrm_file(&etoile_path).ok()
    } else {
        load_vrm_bytes(&build_asymmetric_calibration_vrm()).ok()
    };
    let Some(loaded) = asset else {
        return;
    };
    if let Ok(path) = AvatarAssetPath::new("avatars/Etoile5_VTuber.vrm") {
        let ev = AppEvent::AvatarLoaded {
            path,
            metadata: loaded.metadata.clone(),
        };
        drop(dispatch_event(actor.store_mut(), ev));
    }
    if let Some(d) = driver {
        d.load_avatar(loaded);
    }
}

pub fn verify_nav_rail_slots(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
) -> Result<(), String> {
    let f0 = driver.step_headless(actor, &[], 0.016)?;
    let slots = compute_nav_rail_rects(ctrl_to_egui_rect(find_control(&f0.solved, 5001)?));
    let pt = |r: egui::Rect| Vec2::new(r.center().x, r.center().y);

    let vcam_before = actor.store().shell().virtual_camera_enabled;
    drop(click_at(driver, actor, pt(slots.vcam))?);
    assert_ne!(actor.store().shell().virtual_camera_enabled, vcam_before);

    let col_before = actor.store().shell().inspector_collapsed;
    drop(click_at(driver, actor, pt(slots.collapse))?);
    assert_ne!(actor.store().shell().inspector_collapsed, col_before);
    drop(click_at(driver, actor, pt(slots.collapse))?);

    let theme_before = actor.store().shell().theme_mode;
    drop(click_at(driver, actor, pt(slots.theme))?);
    assert_ne!(actor.store().shell().theme_mode, theme_before);

    for (key, cell) in slots.dests {
        drop(click_at(driver, actor, pt(cell))?);
        if key == I18nKey::NavSystem {
            assert_eq!(actor.store().shell().route, StudioRoute::SystemTelemetryTui);
        }
    }
    Ok(())
}

pub fn verify_staging_bar_discard_and_commit(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
) -> Result<(), String> {
    actor
        .store_mut()
        .navigate(StudioRoute::Ambiance(AmbianceSubView::Wind));
    drop(actor.store_mut().apply_edit(|st| st.reduced_motion = true));
    let staged_frame = driver.step_headless(actor, &[], 0.016)?;
    let bar = staged_frame
        .solved
        .controls
        .iter()
        .find(|c| c.label == I18nKey::StagingCommitToLive)
        .copied()
        .ok_or_else(|| "StagingCommitBar missing".to_owned())?;
    let right_edge_of_discard = Vec2::new(
        bar.width.mul_add(0.5, bar.x) + 8.0,
        bar.height.mul_add(0.5, bar.y),
    );
    drop(click_at(driver, actor, right_edge_of_discard)?);
    assert_eq!(actor.store().staged_diff_count(), 0);
    assert!(!actor.store().live().reduced_motion);

    drop(actor.store_mut().apply_edit(|st| st.reduced_motion = true));
    drop(driver.step_headless(actor, &[], 0.016)?);
    let commit_pt = Vec2::new(bar.x + bar.width - 48.0, bar.height.mul_add(0.5, bar.y));
    drop(click_at(driver, actor, commit_pt)?);
    assert_eq!(actor.store().staged_diff_count(), 0);
    assert!(actor.store().live().reduced_motion);
    Ok(())
}

#[test]
fn nav_rail_computed_slots_contain_six_destinations() {
    let rail = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::new(88.0, 900.0));
    assert_eq!(compute_nav_rail_rects(rail).dests.len(), 6);
}
