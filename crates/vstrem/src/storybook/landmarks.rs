//! Landmark extraction and JSON dump types for `vstrem storybook --dump-landmarks`.

use std::collections::BTreeMap;

use serde::Serialize;
use vstrem_ui_layout::storybook::LayoutAuditReport;
use vstrem_ui_layout::{ControlBounds, LayoutNode, SolvedLayout, SurfaceRole, WidgetId};

use crate::storybook_slugs::output_slug_for_story;

/// Bounding rectangle `(x, y, w, h)` for a semantic UI landmark.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
struct LandmarkRect {
    /// Left X coordinate in pixels.
    pub x: f32,
    /// Top Y coordinate in pixels.
    pub y: f32,
    /// Width in pixels.
    pub w: f32,
    /// Height in pixels.
    pub h: f32,
}

/// Target canvas viewport dimensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ViewportSize {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

/// Compact summary counts plus full strict [`LayoutAuditReport`] details.
#[derive(Debug, Clone, Serialize)]
struct ViolationSummary {
    /// Total violations across base X-Ray and all 5 strict rules.
    pub total: usize,
    /// `< 56px` VR hit-target violations.
    pub hit_target: usize,
    /// Pairwise control collisions.
    pub collisions: usize,
    /// Nodes extending beyond `0..window_width` or `0..window_height`.
    pub window_bounds_overflow: usize,
    /// Translated text exceeding available control width.
    pub text_truncation: usize,
    /// `NavRail` or `StageViewport`/TUI failing minimum occupation ratios.
    pub shell_occupation: usize,
    /// Switches or sliders missing visible label or slider anatomy.
    pub orphan_control: usize,
    /// Full-row inspector controls occupying `< 85%` of inspector inner width.
    pub inspector_width_waste: usize,
    /// Full typed violation list.
    pub details: LayoutAuditReport,
}

/// Complete `<id>.landmarks.json` payload written by `vstrem storybook --dump-landmarks`.
#[derive(Debug, Clone, Serialize)]
struct LandmarksDump {
    /// Canonical Stitch or story slug.
    pub id: String,
    /// Internal Storybook story ID.
    pub story_id: String,
    /// Producer identifier (`"vstrem"`).
    pub source: &'static str,
    /// Rendered canvas dimensions.
    pub viewport: ViewportSize,
    /// Key semantic region rectangles (`nav_rail`, `inspector`, `stage_viewport`, `hud_*`, `staging_bar`, `pip_monitor`).
    pub landmarks: BTreeMap<String, LandmarkRect>,
    /// Strict geometric audit violations.
    pub violations: ViolationSummary,
}

struct LandmarkWalker<'a> {
    controls: BTreeMap<WidgetId, ControlBounds>,
    solved: &'a SolvedLayout,
    out: BTreeMap<String, LandmarkRect>,
}

impl LandmarkWalker<'_> {
    fn insert_ctrl(&mut self, key: String, id: WidgetId) {
        if let Some(c) = self.controls.get(&id) {
            self.out.insert(
                key,
                LandmarkRect {
                    x: c.x,
                    y: c.y,
                    w: c.width,
                    h: c.height,
                },
            );
        }
    }

    fn insert_surface(&mut self, key: String, id: WidgetId) {
        if let Some(s) = self.solved.surfaces.iter().find(|s| s.id == id) {
            self.out.insert(
                key,
                LandmarkRect {
                    x: s.x,
                    y: s.y,
                    w: s.width,
                    h: s.height,
                },
            );
        }
    }

    fn record_leaf(&mut self, node: &LayoutNode) {
        match node {
            LayoutNode::StudioNavRail(r) => self.insert_ctrl("nav_rail".to_owned(), r.id),
            LayoutNode::StageViewportSlot(s) => {
                self.insert_ctrl("stage_viewport".to_owned(), s.id);
            }
            LayoutNode::KittyCompatibleTuiLogTerminal(t) => {
                self.insert_ctrl("stage_viewport".to_owned(), t.id);
            }
            LayoutNode::StagingCommitBar(b) => self.insert_ctrl("staging_bar".to_owned(), b.id),
            LayoutNode::LivePiPMonitorFrame(p) => self.insert_ctrl("pip_monitor".to_owned(), p.id),
            LayoutNode::FloatingToolbar(tb) => {
                self.insert_ctrl(format!("hud_toolbar_{}", tb.id.0), tb.id);
            }
            LayoutNode::SegmentedGroup(g) if g.id.0 == 5140 => {
                self.insert_ctrl("hud_telemetry_chip".to_owned(), g.id);
            }
            _ => {}
        }
    }

    fn record_box(&mut self, id: WidgetId, surface: SurfaceRole, children: &[LayoutNode]) {
        if surface == SurfaceRole::FloatingToolbar {
            let key = match id.0 {
                5130 => "hud_env_pod".to_owned(),
                5150 => "hud_camera_toolbar".to_owned(),
                other => format!("hud_pod_{other}"),
            };
            self.insert_surface(key, id);
        }
        for child in children {
            self.walk(child);
        }
    }

    fn walk(&mut self, node: &LayoutNode) {
        match node {
            LayoutNode::TonalInspectorCard(c) => {
                self.insert_surface("inspector".to_owned(), c.id);
                for child in &c.children {
                    self.walk(child);
                }
            }
            LayoutNode::Box {
                id,
                surface,
                children,
                ..
            } => self.record_box(*id, *surface, children),
            LayoutNode::Container { children, .. } => {
                for child in children {
                    self.walk(child);
                }
            }
            other => self.record_leaf(other),
        }
    }
}

fn extract_landmarks(root: &LayoutNode, solved: &SolvedLayout) -> BTreeMap<String, LandmarkRect> {
    let controls = solved.controls.iter().map(|c| (c.id, *c)).collect();
    let mut walker = LandmarkWalker {
        controls,
        solved,
        out: BTreeMap::new(),
    };
    walker.walk(root);
    walker.out
}

/// Bundled inputs for [`serialize_landmarks_json`].
pub struct LandmarksInput<'a> {
    /// Internal Storybook story identifier.
    pub story_id: &'a str,
    /// Rendered canvas dimensions.
    pub viewport: ViewportSize,
    /// Declarative layout tree.
    pub root: &'a LayoutNode,
    /// Solved `taffy` geometry.
    pub solved: &'a SolvedLayout,
}

/// Serializes landmarks and strict audit violations to pretty JSON.
///
/// # Errors
///
/// Returns an error string if JSON serialization fails.
pub fn serialize_landmarks_json(
    input: &LandmarksInput<'_>,
    report: LayoutAuditReport,
) -> Result<String, String> {
    let landmarks = extract_landmarks(input.root, input.solved);
    let violations = ViolationSummary {
        total: report.total_violations(),
        hit_target: report.base.hit_target_violations.len(),
        collisions: report.base.collisions.len(),
        window_bounds_overflow: report.window_bounds_overflows.len(),
        text_truncation: report.text_truncations.len(),
        shell_occupation: report.shell_occupation_violations.len(),
        orphan_control: report.orphan_controls.len(),
        inspector_width_waste: report.inspector_width_waste.len(),
        details: report,
    };
    let dump = LandmarksDump {
        id: output_slug_for_story(input.story_id),
        story_id: input.story_id.to_owned(),
        source: "vstrem",
        viewport: input.viewport,
        landmarks,
        violations,
    };
    serde_json::to_string_pretty(&dump).map_err(|e| format!("serialize landmarks: {e}"))
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};
    use vstrem_ui_layout::solve_layout;
    use vstrem_ui_layout::storybook::{StoryFixtureState, StoryPreset, StoryRegistry};

    use super::extract_landmarks;

    #[test]
    fn extracts_live_studio_landmarks() -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let fix = StoryFixtureState::from_preset(StoryPreset::CleanIdle, &p, &d);
        let Some(story) = StoryRegistry::find("pages/screen-01-live-studio") else {
            return Err("missing story".into());
        };
        let root = story.build(&fix, None);
        let solved = solve_layout(&root, &d, 1600, 1000)?;
        let marks = extract_landmarks(&root, &solved);
        assert!(marks.contains_key("nav_rail"));
        assert!(marks.contains_key("inspector"));
        assert!(marks.contains_key("stage_viewport"));
        assert!(marks.contains_key("hud_env_pod"));
        assert!(marks.contains_key("hud_telemetry_chip"));
        assert!(marks.contains_key("hud_camera_toolbar"));
        Ok(())
    }
}
