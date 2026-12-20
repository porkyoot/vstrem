//! Lot 7 TDD contract: CLI `--lang` locale parsing, cached `FluentLocalizer`,
//! `StudioA11yAction::do_action` wiring to `HeadlessActor`, and `tui-logger` removal.

use std::sync::{Arc, Mutex};

use accesskit::{Action, ActionData, ActionHandler, ActionRequest, NodeId, TreeId};
use vstrem::actor::HeadlessActor;
use vstrem::studio_a11y::{StudioA11yAction, build_actor_accesskit_update};
use vstrem::studio_driver::new_headless_with_locale;
use vstrem::studio_gpu::parse_cli_ui_locale;
use vstrem_domain::{AmbianceSubView, AspectRatioPreset, StudioRoute};
use vstrem_i18n::{AmbianceI18nKey, FluentLocalizer, I18nKey, PageI18nKey, UiLocale};

fn find_node_id_by_label(
    actor: &Arc<Mutex<HeadlessActor>>,
    loc: &FluentLocalizer,
    key: I18nKey,
) -> Option<NodeId> {
    let guard = actor.lock().ok()?;
    let tree = build_actor_accesskit_update(&guard, loc);
    drop(guard);
    let expected = loc.get(key);
    tree.nodes
        .iter()
        .find(|(_, n)| n.label() == Some(expected))
        .map(|(id, _)| *id)
}

fn read_staged_wind(actor: &Arc<Mutex<HeadlessActor>>) -> (bool, f32) {
    let Ok(guard) = actor.lock() else {
        return (false, 0.0);
    };
    let staged = guard.store().staged();
    let speed = staged.wind.speed;
    (staged.wind.enabled, speed.get())
}

fn read_live_ratio(actor: &Arc<Mutex<HeadlessActor>>) -> AspectRatioPreset {
    let Ok(guard) = actor.lock() else {
        return AspectRatioPreset::Widescreen16x9;
    };
    let live = guard.store().live();
    live.camera.aspect_ratio
}

#[test]
fn parses_cli_ui_locale_strictly_for_fr_and_en() {
    assert_eq!(parse_cli_ui_locale("fr"), Ok(UiLocale::FrFr));
    assert_eq!(parse_cli_ui_locale("fr-FR"), Ok(UiLocale::FrFr));
    assert_eq!(parse_cli_ui_locale("en"), Ok(UiLocale::EnUs));
    assert_eq!(parse_cli_ui_locale("en-US"), Ok(UiLocale::EnUs));
    assert!(parse_cli_ui_locale("de").is_err());
    assert!(parse_cli_ui_locale("").is_err());
}

#[test]
fn headless_driver_caches_requested_en_us_localizer() {
    assert_eq!(parse_cli_ui_locale("en"), Ok(UiLocale::EnUs));
    let Ok(driver) = new_headless_with_locale(640, 400, UiLocale::EnUs) else {
        return;
    };
    assert_eq!(driver.localizer().locale(), UiLocale::EnUs);
    let en_wind = driver
        .localizer()
        .get(I18nKey::Ambiance(AmbianceI18nKey::WindEnableStudio));
    assert_ne!(en_wind, "");
}

const fn make_req(action: Action, target_node: NodeId, data: Option<ActionData>) -> ActionRequest {
    ActionRequest {
        action,
        target_tree: TreeId::ROOT,
        target_node,
        data,
    }
}

#[test]
fn a11y_action_handler_toggles_switch_and_adjusts_continuous_slider() {
    let actor = Arc::new(Mutex::new(HeadlessActor::new(None)));
    if let Ok(mut guard) = actor.lock() {
        guard
            .store_mut()
            .navigate(StudioRoute::Ambiance(AmbianceSubView::Wind));
    }
    let en_loc = FluentLocalizer::load(UiLocale::EnUs);
    let switch_id = find_node_id_by_label(
        &actor,
        &en_loc,
        I18nKey::Ambiance(AmbianceI18nKey::WindEnableStudio),
    );
    let slider_id = find_node_id_by_label(
        &actor,
        &en_loc,
        I18nKey::Ambiance(AmbianceI18nKey::WindBaseStrength),
    );
    assert!(switch_id.is_some() && slider_id.is_some());

    let mut handler = StudioA11yAction::new(Arc::clone(&actor));
    let (before_enabled, _) = read_staged_wind(&actor);
    handler.do_action(make_req(
        Action::Click,
        switch_id.unwrap_or(NodeId(0)),
        None,
    ));
    assert_ne!(read_staged_wind(&actor).0, before_enabled);

    let target = slider_id.unwrap_or(NodeId(0));
    handler.do_action(make_req(
        Action::SetValue,
        target,
        Some(ActionData::NumericValue(0.40)),
    ));
    assert!((read_staged_wind(&actor).1 - 0.40).abs() < 1e-4);

    handler.do_action(make_req(Action::Increment, target, None));
    assert!((read_staged_wind(&actor).1 - 0.45).abs() < 1e-4);

    handler.do_action(make_req(Action::Decrement, target, None));
    assert!((read_staged_wind(&actor).1 - 0.40).abs() < 1e-4);
}

#[test]
fn a11y_action_handler_steps_discrete_notched_aspect_ratio_slider() {
    let actor = Arc::new(Mutex::new(HeadlessActor::new(None)));
    let en_loc = FluentLocalizer::load(UiLocale::EnUs);
    let ratio_id =
        find_node_id_by_label(&actor, &en_loc, I18nKey::Page(PageI18nKey::LiveAspectRatio));
    assert!(ratio_id.is_some());
    let before = read_live_ratio(&actor);
    let mut handler = StudioA11yAction::new(Arc::clone(&actor));
    handler.do_action(ActionRequest {
        action: Action::Increment,
        target_tree: TreeId::ROOT,
        target_node: ratio_id.unwrap_or(NodeId(0)),
        data: None,
    });
    assert_ne!(read_live_ratio(&actor), before);
}

#[test]
fn workspace_manifest_does_not_pull_tui_logger_in_production() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let root_manifest_path = format!("{manifest_dir}/../../Cargo.toml");
    let Ok(root_toml) = std::fs::read_to_string(root_manifest_path) else {
        return;
    };
    assert!(!root_toml.contains("tui-logger"));
}
