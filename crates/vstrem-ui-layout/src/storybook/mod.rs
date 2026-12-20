//! Pure Storybook catalog, deterministic fixtures, and `56px` VR X-Ray geometric auditor.

mod catalog;
mod catalog_atoms;
mod catalog_atoms_media;
mod catalog_chapters;
mod catalog_entries;
mod catalog_molecules;
mod catalog_molecules_staging;
mod catalog_organisms;
mod catalog_organisms_editors;
mod catalog_pages;
mod catalog_shapes;
mod fixture_props;
mod fixtures;
mod layout_audit;
mod layout_audit_rules;
mod layout_audit_text;
mod layout_audit_types;
mod playground_clicks;
mod playground_project;
mod playground_reduce;
mod playground_state;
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
pub use playground_project::project_playground_layout;
pub use playground_reduce::reduce_storybook;
pub use playground_state::{InteractionMode, PlaygroundEvent, StorybookPlaygroundState};
use vstrem_i18n::{FluentLocalizer, UiLocale};
use vstrem_tokens::M3eDimensions;
pub use xray::{
    CollisionViolation, HitTargetViolation, SpacingGuides, XRayAuditReport, audit_layout,
};

use crate::{
    a11y::build_accesskit_tree, roles::InteractionState, taffy_solve::solve_layout,
    tree::LayoutError,
};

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

/// Headless verification outcome for a single story (`taffy` + strict `audit_layout_strict` + `accesskit`).
#[derive(Debug, Clone, PartialEq)]
pub struct StoryVerificationResult {
    /// Verified story identifier.
    pub story_id: &'static str,
    /// X-Ray geometric audit report (`56px` hit targets + collisions).
    pub report: XRayAuditReport,
    /// Strict `audit_layout_strict` report for `fr-FR` (`FluentLocalizer`).
    pub strict_fr: LayoutAuditReport,
    /// Strict `audit_layout_strict` report for `en-US` (`FluentLocalizer`).
    pub strict_en: LayoutAuditReport,
    /// Number of `accesskit` nodes generated for this story.
    pub a11y_node_count: usize,
}

impl StoryVerificationResult {
    /// Returns `true` when X-Ray and both `fr-FR` / `en-US` strict audits are 100% clean.
    #[must_use]
    pub const fn is_strict_clean(&self) -> bool {
        self.report.is_clean()
            && self.strict_fr.is_strict_clean()
            && self.strict_en.is_strict_clean()
    }
}

/// Runs headless `taffy` layout, `accesskit` tree build, and strict `56px` VR audit on `story` in `fr-FR` and `en-US`.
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
    let audit_cfg = StrictAuditConfig {
        window_width: f32::from(u16::try_from(cfg.viewport_w).unwrap_or(u16::MAX)),
        window_height: f32::from(u16::try_from(cfg.viewport_h).unwrap_or(u16::MAX)),
    };
    let input = StrictAuditInput {
        root: &root,
        solved: &solved,
        dims,
        config: audit_cfg,
    };
    let fr = FluentLocalizer::load(UiLocale::FrFr);
    let en = FluentLocalizer::load(UiLocale::EnUs);
    let strict_fr = audit_layout_strict(&input, &|k| fr.get(k).to_owned());
    let strict_en = audit_layout_strict(&input, &|k| en.get(k).to_owned());
    let a11y = build_accesskit_tree(&root, &|k| fr.get(k).to_owned());
    Ok(StoryVerificationResult {
        story_id: story.id,
        report,
        strict_fr,
        strict_en,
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
        for (w, h) in [(1600, 1000), (1440, 900)] {
            let cfg = VerifyConfig {
                viewport_w: w,
                viewport_h: h,
                forced_state: None,
            };
            for story in StoryRegistry::all() {
                let res = verify_story(story, &fixture, &dims, cfg)?;
                assert_eq!(res.story_id, story.id);
                assert!(
                    res.is_strict_clean(),
                    "story {} ({w}x{h}) failed strict audit:\nFR: {:#?}\nEN: {:#?}",
                    story.id,
                    res.strict_fr,
                    res.strict_en,
                );
                assert!(res.report.control_count >= 2);
                assert!(res.a11y_node_count >= 2);

                let mut bad_hit = res;
                bad_hit.report.collisions.push(super::CollisionViolation {
                    first: crate::roles::WidgetId(1),
                    second: crate::roles::WidgetId(2),
                });
                assert!(!bad_hit.is_strict_clean());
            }
        }
        Ok(())
    }
}
