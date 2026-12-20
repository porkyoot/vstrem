//! Lot 6 TDD verification of Studio UI event routing for Live, Avatar, Wind, and Props screens.

use vstrem::studio_events::dispatch_studio_ui_events;
use vstrem_adapters::ui_painter::UiInteractionEvent;
use vstrem_core::BroadcastStore;
use vstrem_domain::{
    AmbianceSubView, AppEffect, AppState, AvatarSubView, BoneGizmoMode, CameraPresetSlot,
    PropGizmoMode, PropSlot, PropsFxSubView, StudioRoute,
};
use vstrem_i18n::{AmbianceI18nKey, I18nKey, PageI18nKey, PropsFxI18nKey};
use vstrem_ui_layout::WidgetId;

#[test]
fn live_rotary_spheres_props_and_camera_presets_route_cleanly() {
    let mut store = BroadcastStore::new(AppState::default());
    drop(dispatch_studio_ui_events(
        &mut store,
        &[
            UiInteractionEvent::SliderDragged(
                WidgetId(5131),
                I18nKey::Ambiance(AmbianceI18nKey::WindBaseStrength),
                0.70,
            ),
            UiInteractionEvent::SliderDragged(
                WidgetId(5132),
                I18nKey::Ambiance(AmbianceI18nKey::LightMainKeyStrength),
                0.35,
            ),
            UiInteractionEvent::Clicked(
                WidgetId(5113),
                I18nKey::Page(PageI18nKey::LivePropGlasses),
            ),
            UiInteractionEvent::Clicked(
                WidgetId(5103),
                I18nKey::Page(PageI18nKey::LivePresetCloseUp),
            ),
        ],
    ));
    assert!(store.live().wind.enabled);
    assert!((store.live().wind.speed.get() - 0.70).abs() < 1e-4);
    assert!((store.live().lighting.key_light.intensity.get() - 0.35).abs() < 1e-4);
    assert!(store.live().props.is_visible("glasses"));
    assert_eq!(
        store.live().camera.active_preset,
        Some(CameraPresetSlot::Slot2)
    );
}

#[test]
fn screen_02_avatar_library_filters_thumbnails_and_import_emit_load_effect() {
    let mut store = BroadcastStore::new(AppState::default());
    store.navigate(StudioRoute::Avatar(AvatarSubView::Library));
    drop(dispatch_studio_ui_events(
        &mut store,
        &[UiInteractionEvent::Clicked(
            WidgetId(5204),
            I18nKey::Page(PageI18nKey::AvatarFilterVrm0x),
        )],
    ));
    assert!(!store.staged().avatar_library.show_vrm0x);

    let fx_ignored = dispatch_studio_ui_events(
        &mut store,
        &[UiInteractionEvent::Clicked(
            WidgetId(5207),
            I18nKey::Page(PageI18nKey::AvatarFilterVrm0x),
        )],
    );
    assert_eq!(fx_ignored, Vec::<AppEffect>::new());

    let expected_vrm = store.staged().avatar_library.entries[2].path.clone();
    let fx_thumb = dispatch_studio_ui_events(
        &mut store,
        &[UiInteractionEvent::Clicked(
            WidgetId(5208),
            I18nKey::Page(PageI18nKey::AvatarFilterVrm10),
        )],
    );
    assert_eq!(
        fx_thumb,
        vec![AppEffect::LoadVrmFromDisk(expected_vrm.clone())]
    );
    assert_eq!(store.staged().avatar_path.as_ref(), Some(&expected_vrm));

    let lib = &store.staged().avatar_library;
    let import_cand = lib.import_candidate.clone();
    let fx_import = dispatch_studio_ui_events(
        &mut store,
        &[UiInteractionEvent::Clicked(
            WidgetId(5201),
            I18nKey::Page(PageI18nKey::AvatarImportVrm),
        )],
    );
    assert_eq!(fx_import, vec![AppEffect::LoadVrmFromDisk(import_cand)]);
}

#[test]
fn screens_04_and_05_route_bone_gizmo_and_independent_spring_group_controls() {
    let mut store = BroadcastStore::new(AppState::default());
    store.navigate(StudioRoute::Avatar(AvatarSubView::BoneOffsets));
    drop(dispatch_studio_ui_events(
        &mut store,
        &[UiInteractionEvent::Clicked(
            WidgetId(5404),
            I18nKey::Page(PageI18nKey::BoneGizmoModeTranslate),
        )],
    ));
    assert_eq!(
        store.staged().tracking_tuning.bone_gizmo_mode,
        BoneGizmoMode::Translate
    );

    store.navigate(StudioRoute::Avatar(AvatarSubView::SpringBones));
    drop(dispatch_studio_ui_events(
        &mut store,
        &[
            UiInteractionEvent::Clicked(
                WidgetId(5504),
                I18nKey::Page(PageI18nKey::SpringGroupEars),
            ),
            UiInteractionEvent::SliderDragged(
                WidgetId(5506),
                I18nKey::Page(PageI18nKey::SpringStiffness),
                0.28,
            ),
            UiInteractionEvent::Clicked(
                WidgetId(5509),
                I18nKey::Page(PageI18nKey::SpringAffectedByWind),
            ),
        ],
    ));
    assert_eq!(store.staged().tracking_tuning.selected_spring_group, 1);
    assert!((store.staged().spring_groups[1].stiffness.get() - 0.28).abs() < 1e-4);
    assert!(!store.staged().spring_groups[1].affected_by_wind);
    assert!(!store.staged().wind.enabled);
}

#[test]
fn screen_09_routes_wind_and_gust_controls() {
    let mut store = BroadcastStore::new(AppState::default());
    store.navigate(StudioRoute::Ambiance(AmbianceSubView::Wind));
    drop(dispatch_studio_ui_events(
        &mut store,
        &[
            UiInteractionEvent::Clicked(
                WidgetId(5903),
                I18nKey::Ambiance(AmbianceI18nKey::WindEnableStudio),
            ),
            UiInteractionEvent::Clicked(
                WidgetId(5907),
                I18nKey::Ambiance(AmbianceI18nKey::WindPeriodicGusts),
            ),
            UiInteractionEvent::SliderDragged(
                WidgetId(5905),
                I18nKey::Ambiance(AmbianceI18nKey::WindBaseStrength),
                0.41,
            ),
            UiInteractionEvent::SliderDragged(
                WidgetId(5908),
                I18nKey::Ambiance(AmbianceI18nKey::WindGustPeak),
                0.82,
            ),
            UiInteractionEvent::SliderDragged(
                WidgetId(5909),
                I18nKey::Ambiance(AmbianceI18nKey::WindGustInterval),
                0.64,
            ),
        ],
    ));
    assert!(store.staged().wind.enabled && !store.staged().wind.periodic_gusts);
    assert!((store.staged().wind.speed.get() - 0.41).abs() < 1e-4);
    assert!((store.staged().wind.gust_peak.get() - 0.82).abs() < 1e-4);
    assert!((store.staged().wind.gust_interval.get() - 0.64).abs() < 1e-4);
}

const fn prop_anchor_edit_events() -> [UiInteractionEvent; 6] {
    [
        UiInteractionEvent::Clicked(
            WidgetId(6207),
            I18nKey::PropsFx(PropsFxI18nKey::PropsThumbPlushie),
        ),
        UiInteractionEvent::Clicked(
            WidgetId(6210),
            I18nKey::PropsFx(PropsFxI18nKey::PropsAnchorHead),
        ),
        UiInteractionEvent::Clicked(
            WidgetId(6213),
            I18nKey::PropsFx(PropsFxI18nKey::PropsPhysicsLag),
        ),
        UiInteractionEvent::Clicked(
            WidgetId(6217),
            I18nKey::PropsFx(PropsFxI18nKey::PropsGizmoMoveScale),
        ),
        UiInteractionEvent::SliderDragged(
            WidgetId(6218),
            I18nKey::PropsFx(PropsFxI18nKey::PropsUniformScale),
            0.5,
        ),
        UiInteractionEvent::Scrolled(
            WidgetId(6219),
            I18nKey::PropsFx(PropsFxI18nKey::PropsOffsetX),
            0.15,
        ),
    ]
}

#[test]
fn screen_12_routes_prop_anchor_transforms() {
    let mut store = BroadcastStore::new(AppState::default());
    store.navigate(StudioRoute::PropsFx(PropsFxSubView::PropsAnchors));
    drop(dispatch_studio_ui_events(
        &mut store,
        &prop_anchor_edit_events(),
    ));
    let props = &store.staged().props;
    assert_eq!(
        (
            props.selected_prop_id.as_str(),
            props.physics_lag,
            props.gizmo_mode
        ),
        ("plushie", true, PropGizmoMode::MoveScale)
    );
    assert!(
        props
            .props
            .get("plushie")
            .is_some_and(|p| p.slot == PropSlot::Head
                && (p.scale - 1.5).abs() < 1e-4
                && (p.local_offset.x - 0.15).abs() < 1e-4)
    );
}
