//! Pure Storybook catalog, deterministic fixtures, and `56px` VR X-Ray geometric auditor.

mod catalog;
mod catalog_atoms;
mod catalog_chapters;
mod catalog_entries;
mod catalog_molecules;
mod catalog_organisms;
mod catalog_pages;
mod catalog_shapes;
mod fixtures;
mod layout_audit;
mod layout_audit_rules;
mod layout_audit_text;
mod layout_audit_types;
mod pages_ambiance_env;
mod pages_ambiance_lighting;
mod pages_ambiance_shader;
mod pages_avatar_physics;
mod pages_avatar_rig;
mod pages_batch_b_helpers;
mod pages_face_eyes;
mod pages_face_spring;
mod pages_face_tracking;
mod pages_live;
mod pages_props_anchors;
mod pages_props_particles;
mod pages_shell;
mod pages_system_tui;
mod pages_widgets;
mod preset_builders;
mod xray;

pub use catalog::StoryRegistry;
pub use catalog_chapters::{StoryChapter, StoryDescriptor};
pub use fixtures::{StoryFixtureState, StoryPreset};
pub use layout_audit::{StrictAuditInput, audit_layout_strict};
pub use layout_audit_types::{
    AnatomyPart, InspectorWidthWasteViolation, LayoutAuditReport, OrphanControlKind,
    OrphanControlViolation, ShellOccupationKind, ShellOccupationViolation, StrictAuditConfig,
    TextTruncationViolation, WindowBoundsOverflow,
};
use vstrem_tokens::M3eDimensions;
pub use xray::{
    CollisionViolation, HitTargetViolation, SpacingGuides, XRayAuditReport, audit_layout,
};

use crate::a11y::build_accesskit_tree;
use crate::roles::InteractionState;
use crate::taffy_solve::solve_layout;
use crate::tree::LayoutError;

/// Parameters for headless verification of a Storybook story.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerifyConfig {
    /// Headless viewport width in logical `dp`.
    pub viewport_w: u32,
    /// Headless viewport height in logical `dp`.
    pub viewport_h: u32,
    /// Optional forced interaction state override.
    pub forced_state: Option<InteractionState>,
}

impl Default for VerifyConfig {
    fn default() -> Self {
        Self {
            viewport_w: 1440,
            viewport_h: 900,
            forced_state: None,
        }
    }
}

/// Headless verification outcome for a single story (`taffy` + X-Ray + `accesskit`).
#[derive(Debug, Clone, PartialEq)]
pub struct StoryVerificationResult {
    /// Verified story identifier.
    pub story_id: &'static str,
    /// X-Ray geometric audit report (`56px` hit targets + collisions).
    pub report: XRayAuditReport,
    /// Number of `accesskit` nodes generated for this story.
    pub a11y_node_count: usize,
}

/// Runs headless `taffy` layout, `accesskit` tree build, and X-Ray `56px` audit on `story`.
///
/// # Errors
///
/// Returns [`LayoutError`] if the viewport is invalid or `taffy` fails to solve the tree.
pub fn verify_story(
    story: &StoryDescriptor,
    fixture: &StoryFixtureState,
    dims: &M3eDimensions,
    cfg: VerifyConfig,
) -> Result<StoryVerificationResult, LayoutError> {
    let root = story.build(fixture, cfg.forced_state);
    let solved = solve_layout(&root, dims, cfg.viewport_w, cfg.viewport_h)?;
    let report = audit_layout(&solved, dims);
    let a11y = build_accesskit_tree(&root, &|k| k.ftl_id().to_owned());
    Ok(StoryVerificationResult {
        story_id: story.id,
        report,
        a11y_node_count: a11y.nodes.len(),
    })
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{StoryFixtureState, StoryPreset, StoryRegistry, VerifyConfig, verify_story};

    #[test]
    fn verify_story_succeeds_cleanly_across_all_registered_stories()
    -> Result<(), Box<dyn std::error::Error>> {
        let palettes = PaletteTokens::embedded()?;
        let dims = M3eDimensions::embedded()?;
        let fixture =
            StoryFixtureState::from_preset(StoryPreset::OscCalibrationWave, &palettes, &dims);
        for story in StoryRegistry::all() {
            let res = verify_story(story, &fixture, &dims, VerifyConfig::default())?;
            assert_eq!(res.story_id, story.id);
            assert!(res.report.is_clean());
            assert!(res.report.control_count >= 2);
            assert!(res.a11y_node_count >= 2);
        }
        Ok(())
    }
}
