//! Pure `taffy` leaf-size specifications for UI molecules (`Slider`, `SegmentedGroup`, `ExpressionTile`, `StagingCommitBar`).

use vstrem_i18n::I18nKey;

use super::molecules::{SegmentedGroupMolecule, SliderKind, SliderMolecule};
use super::roles::{SegmentedGroupKind, SegmentedSeparator};
use super::taffy_measure::{count_to_f32, hug_key_text_px};
use super::taffy_specs::LeafSpec;
use super::tree::LayoutNode;

fn spec_slider(s: &SliderMolecule, hit: f32) -> LeafSpec {
    let h_slider_height = (22.0 + 8.0 + hit).max(86.0);
    let (width, height) = match &s.kind {
        SliderKind::VrStepperVertical { .. } => (hit.max(72.0).max(hit * 1.35), hit * 3.4),
        SliderKind::DiscreteNotchedIcon { notches, .. } => {
            (hit * count_to_f32(notches.len().max(3)), hit * 1.3)
        }
        SliderKind::VrStepperHorizontal { .. } => (hit * 4.0, h_slider_height),
        SliderKind::GhostThresholdComparator { .. } => (hit * 5.5, h_slider_height),
    };
    LeafSpec {
        id: s.id,
        width,
        height,
        min_hit_height: hit,
        label: s.label,
    }
}

fn spec_segmented_group(g: &SegmentedGroupMolecule, hit: f32) -> LeafSpec {
    let dot_w = if matches!(
        g.kind,
        SegmentedGroupKind::CustomChip(SegmentedSeparator::Dot)
    ) {
        20.0 * count_to_f32(g.items.len().saturating_sub(1))
    } else {
        0.0
    };
    let max_item_w = g
        .items
        .iter()
        .map(|item| 42.0 + hug_key_text_px(item.label, 15.0))
        .fold(0.0_f32, f32::max);
    let count = count_to_f32(g.items.len().max(1));
    let w = max_item_w
        .mul_add(count, dot_w)
        .max(hit * 1.65 * count_to_f32(g.items.len().max(2)));
    LeafSpec {
        id: g.id,
        width: w,
        height: hit,
        min_hit_height: hit,
        label: g.role_label,
    }
}

pub fn spec_molecule(node: &LayoutNode, hit: f32) -> Option<LeafSpec> {
    match node {
        LayoutNode::Slider(s) => Some(spec_slider(s, hit)),
        LayoutNode::SegmentedGroup(g) => Some(spec_segmented_group(g, hit)),
        LayoutNode::ExpressionDetectEditTile(t) => Some(LeafSpec {
            id: t.id,
            width: (48.0 + hug_key_text_px(t.label, 15.0)).max(hit * 3.3),
            height: hit,
            min_hit_height: hit,
            label: t.label,
        }),
        LayoutNode::StagingCommitBar(b) => {
            let count_w = if b.pending_count > 0 { 40.0 } else { 0.0 };
            let discard_w = 56.0 + hug_key_text_px(I18nKey::StagingDiscardDraft, 13.0);
            let commit_w = 56.0 + hug_key_text_px(I18nKey::StagingCommitToLive, 13.0);
            let w = (count_w + discard_w + commit_w + 40.0).max(hit * 8.25);
            Some(LeafSpec {
                id: b.id,
                width: w,
                height: hit,
                min_hit_height: hit,
                label: I18nKey::StagingCommitToLive,
            })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{GhostThreshold, ThresholdComparator, UnitFloat};
    use vstrem_i18n::I18nKey;

    use super::spec_molecule;
    use crate::molecules::{
        ExpressionDetectEditTile, SegmentedGroupMolecule, SegmentedItem, SliderKind,
        SliderMolecule, StagingCommitBar,
    };
    use crate::roles::{
        IconGlyph, InteractionState, SegmentedGroupKind, SegmentedSeparator, WidgetId,
    };
    use crate::taffy_measure::hug_key_text_px;
    use crate::tree::LayoutNode;

    #[test]
    fn ghost_slider_and_short_expression_tile_specs_match_formulas() -> Result<(), &'static str> {
        let hit = 56.0;
        let ghost = LayoutNode::Slider(SliderMolecule::new(
            WidgetId(1),
            I18nKey::SliderValueRole,
            SliderKind::GhostThresholdComparator {
                live_value: UnitFloat::clamped(0.5),
                rule: GhostThreshold {
                    comparator: ThresholdComparator::GreaterOrEqual,
                    threshold: UnitFloat::clamped(0.4),
                    disable_blink_while_active: false,
                },
            },
        ));
        let gs = spec_molecule(&ghost, hit).ok_or("ghost")?;
        assert!(f32::mul_add(hit, -5.5, gs.width).abs() < 1e-3);
        assert!((gs.height - 86.0).abs() < 1e-3);
        let gs_large = spec_molecule(&ghost, 64.0).ok_or("ghost_large")?;
        assert!((gs_large.height - 94.0).abs() < 1e-3);

        let short_tile = LayoutNode::ExpressionDetectEditTile(ExpressionDetectEditTile {
            id: WidgetId(2),
            label: I18nKey::NavLive,
            live_intensity: UnitFloat::clamped(0.0),
            live_detected: false,
            is_edit_target: false,
        });
        let ts = spec_molecule(&short_tile, hit).ok_or("tile")?;
        assert!(f32::mul_add(hit, -3.3, ts.width).abs() < 1e-3);
        Ok(())
    }

    #[test]
    fn segmented_dot_group_and_staging_bar_hug_content_accurately() -> Result<(), &'static str> {
        let hit = 56.0;
        let items = vec![
            SegmentedItem {
                id: WidgetId(10),
                label: I18nKey::StagingDiscardDraft,
                icon: IconGlyph::Discard,
            },
            SegmentedItem {
                id: WidgetId(11),
                label: I18nKey::StagingCommitToLive,
                icon: IconGlyph::Commit,
            },
            SegmentedItem {
                id: WidgetId(12),
                label: I18nKey::ExpressionLiveDetected,
                icon: IconGlyph::Face,
            },
        ];
        let dot = LayoutNode::SegmentedGroup(SegmentedGroupMolecule {
            id: WidgetId(13),
            role_label: I18nKey::SegmentedGroupRole,
            kind: SegmentedGroupKind::CustomChip(SegmentedSeparator::Dot),
            items: items.clone(),
            selected_index: 0,
            state: InteractionState::Resting,
        });
        let expected_max_w = items
            .iter()
            .map(|i| 42.0 + hug_key_text_px(i.label, 15.0))
            .fold(0.0_f32, f32::max);
        let dot_spec = spec_molecule(&dot, hit).ok_or("dot")?;
        assert!((dot_spec.width - expected_max_w.mul_add(3.0, 40.0)).abs() < 1e-3);

        let bar_zero = LayoutNode::StagingCommitBar(StagingCommitBar {
            id: WidgetId(14),
            pending_count: 0,
            state: InteractionState::Resting,
        });
        let bar_one = LayoutNode::StagingCommitBar(StagingCommitBar {
            id: WidgetId(15),
            pending_count: 1,
            state: InteractionState::Resting,
        });
        let z = spec_molecule(&bar_zero, hit).ok_or("bar0")?;
        let o = spec_molecule(&bar_one, hit).ok_or("bar1")?;
        assert!(o.width > z.width + 20.0);
        Ok(())
    }

    #[test]
    fn single_item_segmented_group_enforces_min_floor() -> Result<(), &'static str> {
        let hit = 56.0;
        let single = LayoutNode::SegmentedGroup(SegmentedGroupMolecule {
            id: WidgetId(16),
            role_label: I18nKey::SegmentedGroupRole,
            kind: SegmentedGroupKind::ExclusiveConnected,
            items: vec![SegmentedItem {
                id: WidgetId(17),
                label: I18nKey::NavLive,
                icon: IconGlyph::Camera,
            }],
            selected_index: 0,
            state: InteractionState::Resting,
        });
        let single_spec = spec_molecule(&single, hit).ok_or("single")?;
        assert!(f32::mul_add(hit * 1.65, -2.0, single_spec.width).abs() < 1e-3);
        Ok(())
    }
}
