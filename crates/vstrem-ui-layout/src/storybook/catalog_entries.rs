//! Static Storybook story descriptor table across all 5 chapters.

use vstrem_i18n::{
    AmbianceI18nKey, FaceI18nKey, I18nKey, PageI18nKey, PropsFxI18nKey, SystemI18nKey,
};

use super::catalog_chapters::{StoryChapter, StoryDescriptor};
use super::fixtures::StoryFixtureState;
use super::{catalog_atoms, catalog_molecules, catalog_organisms, catalog_pages, catalog_shapes};
use crate::pages;
use crate::roles::InteractionState;
use crate::tree::LayoutNode;

macro_rules! page_adapter {
    ($fn_name:ident, $builder:path) => {
        fn $fn_name(fixture: &StoryFixtureState, forced: Option<InteractionState>) -> LayoutNode {
            $builder(&fixture.as_view_props(), forced)
        }
    };
}

page_adapter!(screen_01, pages::build_screen_01_live_studio);
page_adapter!(screen_02, pages::build_screen_02_avatar_library);
page_adapter!(screen_03, pages::build_screen_03_avatar_osc_kalman);
page_adapter!(screen_04, pages::build_screen_04_avatar_bone_offsets);
page_adapter!(screen_05, pages::build_screen_05_avatar_spring_bones);
page_adapter!(screen_06, pages::build_screen_06_face_camera_thresholds);
page_adapter!(screen_07, pages::build_screen_07_face_eyes_blink);
page_adapter!(screen_08, pages::build_screen_08_face_transitions_spring);
page_adapter!(screen_09, pages::build_screen_09_ambiance_wind);
page_adapter!(screen_10, pages::build_screen_10_ambiance_cielab_lighting);
page_adapter!(screen_11, pages::build_screen_11_ambiance_mtoon_shader);
page_adapter!(screen_12, pages::build_screen_12_props_anchors);
page_adapter!(screen_13, pages::build_screen_13_particle_fx_creator);
page_adapter!(screen_14, pages::build_screen_14_system_telemetry_tui);

/// All registered Storybook stories across `00 Foundations` .. `04 Pages Sandbox`.
pub const STORIES: &[StoryDescriptor] = &[
    StoryDescriptor::new(
        "foundations/tokens-and-typography",
        StoryChapter::FoundationsTokens,
        I18nKey::StorybookChapterFoundations,
        catalog_pages::build_foundations,
    ),
    StoryDescriptor::new(
        "atoms/decorator-buttons",
        StoryChapter::Atoms,
        I18nKey::AtomButtonRole,
        catalog_atoms::build_atoms_buttons,
    ),
    StoryDescriptor::new(
        "atoms/icon-switch-comparator",
        StoryChapter::Atoms,
        I18nKey::AtomSwitchRole,
        catalog_atoms::build_atoms_controls,
    ),
    StoryDescriptor::new(
        "atoms/thumbnails-and-badges",
        StoryChapter::Atoms,
        I18nKey::AtomThumbnailRole,
        catalog_atoms::build_atoms_media_badges,
    ),
    StoryDescriptor::new(
        "atoms/material-shapes",
        StoryChapter::Atoms,
        I18nKey::AtomThumbnailRole,
        catalog_shapes::build_atoms_material_shapes,
    ),
    StoryDescriptor::new(
        "atoms/material-icons",
        StoryChapter::Atoms,
        I18nKey::AtomButtonRole,
        catalog_shapes::build_atoms_material_icons,
    ),
    StoryDescriptor::new(
        "molecules/sliders",
        StoryChapter::Molecules,
        I18nKey::SliderValueRole,
        catalog_molecules::build_molecules_sliders,
    ),
    StoryDescriptor::new(
        "molecules/segmented-groups",
        StoryChapter::Molecules,
        I18nKey::SegmentedGroupRole,
        catalog_molecules::build_molecules_segmented,
    ),
    StoryDescriptor::new(
        "molecules/expression-and-staging",
        StoryChapter::Molecules,
        I18nKey::StagingCommitToLive,
        catalog_molecules::build_molecules_expression_staging,
    ),
    StoryDescriptor::new(
        "organisms/nav-rail-and-toolbar",
        StoryChapter::Organisms,
        I18nKey::ToolbarFloatingRole,
        catalog_organisms::build_organisms_shell,
    ),
    StoryDescriptor::new(
        "organisms/spatial-and-color",
        StoryChapter::Organisms,
        I18nKey::OrbitalSphereRole,
        catalog_organisms::build_organisms_editors,
    ),
    StoryDescriptor::new(
        "pages/screen-01-live-studio",
        StoryChapter::PagesSandbox,
        I18nKey::Page(PageI18nKey::ScreenLiveStudio),
        screen_01,
    ),
    StoryDescriptor::new(
        "pages/screen-02-avatar-library",
        StoryChapter::PagesSandbox,
        I18nKey::Page(PageI18nKey::AvatarTabLibrary),
        screen_02,
    ),
    StoryDescriptor::new(
        "pages/screen-03-avatar-osc-kalman",
        StoryChapter::PagesSandbox,
        I18nKey::Page(PageI18nKey::AvatarTabOscKalman),
        screen_03,
    ),
    StoryDescriptor::new(
        "pages/screen-04-avatar-bone-offsets",
        StoryChapter::PagesSandbox,
        I18nKey::Page(PageI18nKey::AvatarTabBoneOffsets),
        screen_04,
    ),
    StoryDescriptor::new(
        "pages/screen-05-avatar-spring-bones",
        StoryChapter::PagesSandbox,
        I18nKey::Page(PageI18nKey::AvatarTabSpringBones),
        screen_05,
    ),
    StoryDescriptor::new(
        "pages/screen-06-face-camera-thresholds",
        StoryChapter::PagesSandbox,
        I18nKey::Face(FaceI18nKey::TabCameraThresholds),
        screen_06,
    ),
    StoryDescriptor::new(
        "pages/screen-07-face-eyes-blink",
        StoryChapter::PagesSandbox,
        I18nKey::Face(FaceI18nKey::TabEyesBlink),
        screen_07,
    ),
    StoryDescriptor::new(
        "pages/screen-08-face-transitions-spring",
        StoryChapter::PagesSandbox,
        I18nKey::Face(FaceI18nKey::TabTransitionsSpring),
        screen_08,
    ),
    StoryDescriptor::new(
        "pages/screen-09-ambiance-wind",
        StoryChapter::PagesSandbox,
        I18nKey::Ambiance(AmbianceI18nKey::TabWind),
        screen_09,
    ),
    StoryDescriptor::new(
        "pages/screen-10-ambiance-cielab-lighting",
        StoryChapter::PagesSandbox,
        I18nKey::Ambiance(AmbianceI18nKey::TabCielabLighting),
        screen_10,
    ),
    StoryDescriptor::new(
        "pages/screen-11-ambiance-mtoon-shader",
        StoryChapter::PagesSandbox,
        I18nKey::Ambiance(AmbianceI18nKey::TabMToonShader),
        screen_11,
    ),
    StoryDescriptor::new(
        "pages/screen-12-props-anchors",
        StoryChapter::PagesSandbox,
        I18nKey::PropsFx(PropsFxI18nKey::TabPropsAnchors),
        screen_12,
    ),
    StoryDescriptor::new(
        "pages/screen-13-particle-fx-creator",
        StoryChapter::PagesSandbox,
        I18nKey::PropsFx(PropsFxI18nKey::TabParticleFx),
        screen_13,
    ),
    StoryDescriptor::new(
        "pages/screen-14-system-telemetry-tui",
        StoryChapter::PagesSandbox,
        I18nKey::System(SystemI18nKey::InspectorTitle),
        screen_14,
    ),
];

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::STORIES;

    #[test]
    fn story_ids_are_unique_and_complete() {
        let ids: BTreeSet<&str> = STORIES.iter().map(|s| s.id).collect();
        assert_eq!(ids.len(), STORIES.len());
        assert_eq!(STORIES.len(), 25);
    }
}
