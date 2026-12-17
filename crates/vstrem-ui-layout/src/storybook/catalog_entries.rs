//! Static Storybook story descriptor table across all 5 chapters.

use vstrem_domain::{
    AmbianceI18nKey, FaceI18nKey, I18nKey, PageI18nKey, PropsFxI18nKey, SystemI18nKey,
};

use super::catalog_chapters::{StoryChapter, StoryDescriptor};
use super::{
    catalog_atoms, catalog_molecules, catalog_organisms, catalog_pages, catalog_shapes,
    pages_ambiance_env, pages_ambiance_lighting, pages_ambiance_shader, pages_avatar_physics,
    pages_avatar_rig, pages_face_eyes, pages_face_spring, pages_face_tracking, pages_live,
    pages_props_anchors, pages_props_particles, pages_system_tui,
};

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
        pages_live::build_screen_01_live_studio,
    ),
    StoryDescriptor::new(
        "pages/screen-02-avatar-library",
        StoryChapter::PagesSandbox,
        I18nKey::Page(PageI18nKey::AvatarTabLibrary),
        pages_avatar_rig::build_screen_02_avatar_library,
    ),
    StoryDescriptor::new(
        "pages/screen-03-avatar-osc-kalman",
        StoryChapter::PagesSandbox,
        I18nKey::Page(PageI18nKey::AvatarTabOscKalman),
        pages_avatar_rig::build_screen_03_avatar_osc_kalman,
    ),
    StoryDescriptor::new(
        "pages/screen-04-avatar-bone-offsets",
        StoryChapter::PagesSandbox,
        I18nKey::Page(PageI18nKey::AvatarTabBoneOffsets),
        pages_avatar_physics::build_screen_04_avatar_bone_offsets,
    ),
    StoryDescriptor::new(
        "pages/screen-05-avatar-spring-bones",
        StoryChapter::PagesSandbox,
        I18nKey::Page(PageI18nKey::AvatarTabSpringBones),
        pages_avatar_physics::build_screen_05_avatar_spring_bones,
    ),
    StoryDescriptor::new(
        "pages/screen-06-face-camera-thresholds",
        StoryChapter::PagesSandbox,
        I18nKey::Face(FaceI18nKey::TabCameraThresholds),
        pages_face_tracking::build_screen_06_face_camera_thresholds,
    ),
    StoryDescriptor::new(
        "pages/screen-07-face-eyes-blink",
        StoryChapter::PagesSandbox,
        I18nKey::Face(FaceI18nKey::TabEyesBlink),
        pages_face_eyes::build_screen_07_face_eyes_blink,
    ),
    StoryDescriptor::new(
        "pages/screen-08-face-transitions-spring",
        StoryChapter::PagesSandbox,
        I18nKey::Face(FaceI18nKey::TabTransitionsSpring),
        pages_face_spring::build_screen_08_face_transitions_spring,
    ),
    StoryDescriptor::new(
        "pages/screen-09-ambiance-wind",
        StoryChapter::PagesSandbox,
        I18nKey::Ambiance(AmbianceI18nKey::TabWind),
        pages_ambiance_env::build_screen_09_ambiance_wind,
    ),
    StoryDescriptor::new(
        "pages/screen-10-ambiance-cielab-lighting",
        StoryChapter::PagesSandbox,
        I18nKey::Ambiance(AmbianceI18nKey::TabCielabLighting),
        pages_ambiance_lighting::build_screen_10_ambiance_cielab_lighting,
    ),
    StoryDescriptor::new(
        "pages/screen-11-ambiance-mtoon-shader",
        StoryChapter::PagesSandbox,
        I18nKey::Ambiance(AmbianceI18nKey::TabMToonShader),
        pages_ambiance_shader::build_screen_11_ambiance_mtoon_shader,
    ),
    StoryDescriptor::new(
        "pages/screen-12-props-anchors",
        StoryChapter::PagesSandbox,
        I18nKey::PropsFx(PropsFxI18nKey::TabPropsAnchors),
        pages_props_anchors::build_screen_12_props_anchors,
    ),
    StoryDescriptor::new(
        "pages/screen-13-particle-fx-creator",
        StoryChapter::PagesSandbox,
        I18nKey::PropsFx(PropsFxI18nKey::TabParticleFx),
        pages_props_particles::build_screen_13_particle_fx_creator,
    ),
    StoryDescriptor::new(
        "pages/screen-14-system-telemetry-tui",
        StoryChapter::PagesSandbox,
        I18nKey::System(SystemI18nKey::InspectorTitle),
        pages_system_tui::build_screen_14_system_telemetry_tui,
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
