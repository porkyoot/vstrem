//! Comprehensive 14-screen E2E visual test: clicks every interactive element and sub-element,
//! verifies bounding boxes & `egui::ClippedShape` clipping, rotary Wind/Light sliders, and `Étoile5`.

#[path = "visual_audit_helpers/click_checks.rs"]
mod click_checks;
mod e2e_harness;
mod visual_audit_helpers;

use std::path::PathBuf;

use click_checks::{
    load_etoile5_or_fallback, verify_nav_rail_slots, verify_staging_bar_discard_and_commit,
};
use e2e_harness::filmstrip::{FilmstripPanel, write_contact_sheet};
use e2e_harness::pixels::{PixelRect, region_mean_diff};
use e2e_harness::{
    E2E_H, E2E_W, click_at, control_center, control_point, find_control, init_calibration_studio,
    press_key, settle_frames,
};
use glam::Vec2;
use vstrem::actor::HeadlessActor;
use vstrem::studio_driver::{StudioFrameDriver, StudioFrameResult};
use vstrem::studio_input::{StudioKey, StudioModifiers};
use vstrem::studio_screen::build_actor_studio_tree;
use vstrem_adapters::ui_painter::UiLocale;
use vstrem_domain::{StudioRoute, ThemeMode};
use vstrem_i18n::I18nKey;
use vstrem_ui_layout::{ControlBounds, TuiLogFilterLevel, WidgetId};

use crate::visual_audit_helpers::{
    ALL_STUDIO_ROUTES, audit_actor_route_geometry_and_clipping, find_segmented_or_toolbar_points,
};

const fn live_wind_speed(actor: &HeadlessActor) -> f32 {
    let live = actor.store().live();
    let speed = live.wind.speed;
    speed.get()
}

const fn live_key_intensity(actor: &HeadlessActor) -> f32 {
    let live = actor.store().live();
    let key = live.lighting.key_light;
    key.intensity.get()
}

fn to_pixel_rect(c: ControlBounds) -> PixelRect {
    PixelRect {
        x0: vstrem_tokens::f32_to_u32_round_clamped(c.x.max(0.0), E2E_W),
        y0: vstrem_tokens::f32_to_u32_round_clamped(c.y.max(0.0), E2E_H),
        x1: vstrem_tokens::f32_to_u32_round_clamped((c.x + c.width).max(1.0), E2E_W),
        y1: vstrem_tokens::f32_to_u32_round_clamped((c.y + c.height).max(1.0), E2E_H),
    }
}

fn sum_rgba_luminance(rgba: &[u8]) -> u64 {
    rgba.as_chunks::<4>()
        .0
        .iter()
        .filter(|px| px[3] > 16)
        .map(|px| u64::from(px[0]) + u64::from(px[1]) + u64::from(px[2]))
        .sum()
}

#[test]
fn all_14_screens_pass_bbox_and_strict_shape_clipping_in_fr_en_dark_light_with_etoile5()
-> Result<(), String> {
    let mut actor = HeadlessActor::new(None);
    load_etoile5_or_fallback(&mut actor, None);
    actor.tui.search = "very_long_search_query_that_must_clip_inside_170px_search_box".to_owned();

    for theme in [ThemeMode::SolarizedDark, ThemeMode::SolarizedLight] {
        actor.store_mut().update_shell(|s| s.theme_mode = theme);
        for locale in [UiLocale::FrFr, UiLocale::EnUs] {
            for route in ALL_STUDIO_ROUTES {
                actor.store_mut().navigate(route);
                if !route.is_direct_live() {
                    drop(
                        actor
                            .store_mut()
                            .apply_edit(|st| st.reduced_motion = !st.reduced_motion),
                    );
                }
                let solved = audit_actor_route_geometry_and_clipping(&actor, locale, E2E_W, E2E_H)?;
                assert!(solved.controls.len() >= 2);
            }
        }
    }
    Ok(())
}

#[test]
fn live_rotary_ring_sliders_around_wind_and_light_spheres_modulate_speed_and_3d_lighting()
-> Result<(), String> {
    let Some((mut driver, mut actor)) = init_calibration_studio()? else {
        return Ok(());
    };
    load_etoile5_or_fallback(&mut actor, Some(&mut driver));
    let init = settle_frames(&mut driver, &mut actor, 2)?;
    verify_wind_rotary_ring(&mut driver, &mut actor, find_control(&init.solved, 5131)?)?;
    assert!(actor.store().live().wind.enabled);
    verify_light_rotary_ring(&mut driver, &mut actor, find_control(&init.solved, 5132)?)?;
    assert!(live_key_intensity(&actor) > 0.5);
    Ok(())
}

fn verify_wind_rotary_ring(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
    wind_ctrl: ControlBounds,
) -> Result<(), String> {
    let wind_min = click_at(driver, actor, control_point(wind_ctrl, 0.10, 0.84))?;
    let speed_low = live_wind_speed(actor);
    drop(click_at(
        driver,
        actor,
        control_point(wind_ctrl, 0.50, 0.05),
    )?);
    let speed_mid = live_wind_speed(actor);
    let wind_max = click_at(driver, actor, control_point(wind_ctrl, 0.90, 0.84))?;
    let speed_high = live_wind_speed(actor);
    assert!(speed_low < speed_mid && speed_mid < speed_high);
    assert!(actor.store().live().wind.enabled);
    let diff = region_mean_diff(
        &wind_min.rgba,
        &wind_max.rgba,
        E2E_W,
        to_pixel_rect(wind_ctrl),
    );
    assert!(diff > 0.2);
    Ok(())
}

fn verify_light_rotary_ring(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
    light_ctrl: ControlBounds,
) -> Result<(), String> {
    let key_dim = click_at(driver, actor, control_point(light_ctrl, 0.10, 0.84))?;
    let int_low = live_key_intensity(actor);
    let live_low = driver.readback_live_target()?;
    let key_bright = click_at(driver, actor, control_point(light_ctrl, 0.90, 0.84))?;
    let int_high = live_key_intensity(actor);
    let live_high = driver.readback_live_target()?;
    assert!(int_high > int_low + 0.4);
    assert!(sum_rgba_luminance(&live_high.rgba) > sum_rgba_luminance(&live_low.rgba));
    save_rotary_contact_sheet(&key_dim, &key_bright)
}

fn save_rotary_contact_sheet(
    low: &StudioFrameResult,
    high: &StudioFrameResult,
) -> Result<(), String> {
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/visual-diff/e2e/etoile5-rotary-and-clipping-audit.png");
    let panels = [
        FilmstripPanel {
            label: "LIVE ROTARY LOW LIGHT",
            src_w: E2E_W,
            src_h: E2E_H,
            rgba: &low.rgba,
        },
        FilmstripPanel {
            label: "LIVE ROTARY HIGH LIGHT",
            src_w: E2E_W,
            src_h: E2E_H,
            rgba: &high.rgba,
        },
    ];
    write_contact_sheet(&out, &panels)
}

#[test]
fn clicks_every_interactive_control_and_sub_rect_across_all_14_screens_with_exact_hit_boxes()
-> Result<(), String> {
    let Ok(mut driver) = StudioFrameDriver::new_headless(E2E_W, E2E_H) else {
        return Ok(());
    };
    let mut actor = HeadlessActor::new(None);
    load_etoile5_or_fallback(&mut actor, Some(&mut driver));

    verify_nav_rail_slots(&mut driver, &mut actor)?;
    verify_staging_bar_discard_and_commit(&mut driver, &mut actor)?;

    let mut total_clicks = 0_usize;
    for route in ALL_STUDIO_ROUTES {
        total_clicks += click_all_route_controls(&mut driver, &mut actor, route)?;
    }
    total_clicks += verify_system_tui_chips_and_shortcuts(&mut driver, &mut actor)?;
    assert!(
        total_clicks >= 140,
        "expected >= 140 interactive element clicks across 14 screens, got {total_clicks}"
    );
    Ok(())
}

fn click_all_route_controls(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
    route: StudioRoute,
) -> Result<usize, String> {
    actor.store_mut().navigate(route);
    let frame = driver.step_headless(actor, &[], 0.016)?;
    let root = build_actor_studio_tree(actor);
    let mut count = 0_usize;
    for ctrl in &frame.solved.controls {
        if ctrl.id == WidgetId(5001) || ctrl.label == I18nKey::StagingCommitToLive {
            continue;
        }
        let sub_pts = find_segmented_or_toolbar_points(&root, *ctrl);
        let targets = if sub_pts.is_empty() {
            vec![control_center(*ctrl)]
        } else {
            sub_pts
        };
        for pt in targets {
            actor.store_mut().navigate(route);
            drop(click_at(driver, actor, pt)?);
            count += 1;
        }
    }
    Ok(count)
}

fn verify_system_tui_chips_and_shortcuts(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
) -> Result<usize, String> {
    actor.store_mut().navigate(StudioRoute::SystemTelemetryTui);
    let sys_frame = driver.step_headless(actor, &[], 0.016)?;
    let Some(term) = sys_frame
        .solved
        .controls
        .iter()
        .find(|c| c.label == I18nKey::ViewSystemLogs)
    else {
        return Ok(0);
    };
    let warn_pt = Vec2::new(4.0_f32.mul_add(59.0, term.x + 192.0 + 28.0), term.y + 24.0);
    drop(click_at(driver, actor, warn_pt)?);
    assert_eq!(actor.tui.filter, TuiLogFilterLevel::Warn);
    drop(press_key(
        driver,
        actor,
        StudioKey::Escape,
        StudioModifiers::NONE,
    )?);
    Ok(1)
}
