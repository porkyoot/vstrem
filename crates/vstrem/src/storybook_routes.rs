//! Declarative route lookup tables mapping Pages Sandbox stories and navigation keys to [`StudioRoute`].

use vstrem_domain::{AmbianceSubView, AvatarSubView, FaceSubView, PropsFxSubView, StudioRoute};
use vstrem_i18n::{AmbianceI18nKey, FaceI18nKey, I18nKey, PageI18nKey, PropsFxI18nKey};

const STORY_ROUTE_TABLE: &[(&str, StudioRoute)] = &[
    ("pages/screen-01-live-studio", StudioRoute::LiveStudio),
    (
        "pages/screen-02-avatar-library",
        StudioRoute::Avatar(AvatarSubView::Library),
    ),
    (
        "pages/screen-03-avatar-osc-kalman",
        StudioRoute::Avatar(AvatarSubView::OscKalman),
    ),
    (
        "pages/screen-04-avatar-bone-offsets",
        StudioRoute::Avatar(AvatarSubView::BoneOffsets),
    ),
    (
        "pages/screen-05-avatar-spring-bones",
        StudioRoute::Avatar(AvatarSubView::SpringBones),
    ),
    (
        "pages/screen-06-face-camera-thresholds",
        StudioRoute::Face(FaceSubView::CameraThresholds),
    ),
    (
        "pages/screen-07-face-eyes-blink",
        StudioRoute::Face(FaceSubView::EyesBlink),
    ),
    (
        "pages/screen-08-face-transitions-spring",
        StudioRoute::Face(FaceSubView::TransitionsSpring),
    ),
    (
        "pages/screen-09-ambiance-wind",
        StudioRoute::Ambiance(AmbianceSubView::Wind),
    ),
    (
        "pages/screen-10-ambiance-cielab-lighting",
        StudioRoute::Ambiance(AmbianceSubView::CielabLighting),
    ),
    (
        "pages/screen-11-ambiance-mtoon-shader",
        StudioRoute::Ambiance(AmbianceSubView::MToonShader),
    ),
    (
        "pages/screen-12-props-anchors",
        StudioRoute::PropsFx(PropsFxSubView::PropsAnchors),
    ),
    (
        "pages/screen-13-particle-fx-creator",
        StudioRoute::PropsFx(PropsFxSubView::ParticleFxCreator),
    ),
    (
        "pages/screen-14-system-telemetry-tui",
        StudioRoute::SystemTelemetryTui,
    ),
];

const KEY_ROUTE_TABLE: &[(I18nKey, StudioRoute)] = &[
    (I18nKey::NavLive, StudioRoute::LiveStudio),
    (
        I18nKey::NavAvatar,
        StudioRoute::Avatar(AvatarSubView::Library),
    ),
    (
        I18nKey::Page(PageI18nKey::AvatarTabLibrary),
        StudioRoute::Avatar(AvatarSubView::Library),
    ),
    (
        I18nKey::Page(PageI18nKey::AvatarTabOscKalman),
        StudioRoute::Avatar(AvatarSubView::OscKalman),
    ),
    (
        I18nKey::Page(PageI18nKey::AvatarTabBoneOffsets),
        StudioRoute::Avatar(AvatarSubView::BoneOffsets),
    ),
    (
        I18nKey::Page(PageI18nKey::AvatarTabSpringBones),
        StudioRoute::Avatar(AvatarSubView::SpringBones),
    ),
    (
        I18nKey::NavFace,
        StudioRoute::Face(FaceSubView::CameraThresholds),
    ),
    (
        I18nKey::Face(FaceI18nKey::TabCameraThresholds),
        StudioRoute::Face(FaceSubView::CameraThresholds),
    ),
    (
        I18nKey::Face(FaceI18nKey::TabEyesBlink),
        StudioRoute::Face(FaceSubView::EyesBlink),
    ),
    (
        I18nKey::Face(FaceI18nKey::TabTransitionsSpring),
        StudioRoute::Face(FaceSubView::TransitionsSpring),
    ),
    (
        I18nKey::NavAmbiance,
        StudioRoute::Ambiance(AmbianceSubView::Wind),
    ),
    (
        I18nKey::Ambiance(AmbianceI18nKey::TabWind),
        StudioRoute::Ambiance(AmbianceSubView::Wind),
    ),
    (
        I18nKey::Ambiance(AmbianceI18nKey::TabCielabLighting),
        StudioRoute::Ambiance(AmbianceSubView::CielabLighting),
    ),
    (
        I18nKey::Ambiance(AmbianceI18nKey::TabMToonShader),
        StudioRoute::Ambiance(AmbianceSubView::MToonShader),
    ),
    (
        I18nKey::NavPropsFx,
        StudioRoute::PropsFx(PropsFxSubView::PropsAnchors),
    ),
    (
        I18nKey::PropsFx(PropsFxI18nKey::TabPropsAnchors),
        StudioRoute::PropsFx(PropsFxSubView::PropsAnchors),
    ),
    (
        I18nKey::PropsFx(PropsFxI18nKey::TabParticleFx),
        StudioRoute::PropsFx(PropsFxSubView::ParticleFxCreator),
    ),
    (I18nKey::NavSystem, StudioRoute::SystemTelemetryTui),
];

/// Maps a Pages Sandbox story ID to its initial [`StudioRoute`].
#[must_use]
pub fn route_for_story(story_id: &str) -> Option<StudioRoute> {
    STORY_ROUTE_TABLE
        .iter()
        .find_map(|(id, route)| if *id == story_id { Some(*route) } else { None })
}

/// Maps a [`StudioRoute`] back to its Pages Sandbox story ID.
#[must_use]
pub fn story_for_route(route: StudioRoute) -> Option<&'static str> {
    STORY_ROUTE_TABLE
        .iter()
        .find_map(|(id, r)| if *r == route { Some(*id) } else { None })
}

/// Maps a clicked navigation rail or sub-tab [`I18nKey`] to its destination [`StudioRoute`].
#[must_use]
pub fn next_route_for_key(key: I18nKey) -> Option<StudioRoute> {
    KEY_ROUTE_TABLE
        .iter()
        .find_map(|(k, r)| if *k == key { Some(*r) } else { None })
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{AmbianceSubView, FaceSubView, StudioRoute};
    use vstrem_i18n::{AmbianceI18nKey, I18nKey};

    use super::{next_route_for_key, route_for_story, story_for_route};

    #[test]
    fn route_tables_round_trip_batch_a_and_b_screens() {
        let face_route = StudioRoute::Face(FaceSubView::CameraThresholds);
        assert_eq!(
            route_for_story("pages/screen-06-face-camera-thresholds"),
            Some(face_route)
        );
        assert_eq!(
            story_for_route(face_route),
            Some("pages/screen-06-face-camera-thresholds")
        );
        assert_eq!(
            next_route_for_key(I18nKey::Ambiance(AmbianceI18nKey::TabMToonShader)),
            Some(StudioRoute::Ambiance(AmbianceSubView::MToonShader))
        );
        for route in StudioRoute::ALL {
            let sid = story_for_route(route);
            assert!(sid.is_some());
            assert_eq!(sid.and_then(route_for_story), Some(route));
        }
        assert_eq!(route_for_story("atoms/decorator-buttons"), None);
    }
}
