//! Storybook layout builders for Chapter `02 — Molecules`.

use vstrem_domain::I18nKey;

use super::fixtures::StoryFixtureState;
use crate::molecules::{
    ExpressionDetectEditTile, NotchSpec, SegmentedGroupMolecule, SegmentedItem, SliderKind,
    SliderMolecule, StagingCommitBar,
};
use crate::roles::{
    IconGlyph, InteractionState, SegmentedGroupKind, SegmentedSeparator, SurfaceRole, WidgetId,
};
use crate::tree::{LayoutNode, StackDirection};

const fn make_slider(id: u64, kind: SliderKind, state: InteractionState) -> LayoutNode {
    let mut slider = SliderMolecule::new(WidgetId(id), I18nKey::SliderValueRole, kind);
    slider.state = state;
    LayoutNode::Slider(slider)
}

fn default_notches() -> Vec<NotchSpec> {
    vec![
        NotchSpec {
            icon: IconGlyph::AspectRatio,
            caption: I18nKey::NavLive,
        },
        NotchSpec {
            icon: IconGlyph::Wind,
            caption: I18nKey::NavAmbiance,
        },
        NotchSpec {
            icon: IconGlyph::Light,
            caption: I18nKey::NavFace,
        },
        NotchSpec {
            icon: IconGlyph::Particles,
            caption: I18nKey::NavPropsFx,
        },
    ]
}

pub fn build_molecules_sliders(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let st = forced.unwrap_or(InteractionState::Resting);
    LayoutNode::Container {
        id: WidgetId(2000),
        direction: StackDirection::Column,
        surface: SurfaceRole::InspectorCard,
        children: vec![
            make_slider(
                2001,
                SliderKind::VrStepperHorizontal {
                    value: fixture.slider_value,
                },
                st,
            ),
            make_slider(
                2003,
                SliderKind::DiscreteNotchedIcon {
                    selected_index: fixture.selected_notch.min(3),
                    notches: default_notches(),
                },
                st,
            ),
            make_slider(
                2004,
                SliderKind::GhostThresholdComparator {
                    live_value: fixture.live_wave_value,
                    rule: fixture.threshold_rule,
                },
                st,
            ),
            make_slider(
                2002,
                SliderKind::VrStepperVertical {
                    value: fixture.slider_value,
                },
                st,
            ),
        ],
    }
}

fn make_segments(base_id: u64) -> Vec<SegmentedItem> {
    vec![
        SegmentedItem {
            id: WidgetId(base_id + 1),
            label: I18nKey::NavLive,
            icon: IconGlyph::Camera,
        },
        SegmentedItem {
            id: WidgetId(base_id + 2),
            label: I18nKey::NavAvatar,
            icon: IconGlyph::Avatar,
        },
        SegmentedItem {
            id: WidgetId(base_id + 3),
            label: I18nKey::NavFace,
            icon: IconGlyph::Face,
        },
    ]
}

pub fn build_molecules_segmented(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let st = forced.unwrap_or(InteractionState::Resting);
    let sel = fixture.selected_segment.min(2);
    let specs = [
        (2100_u64, SegmentedGroupKind::ExclusiveConnected),
        (
            2110_u64,
            SegmentedGroupKind::CustomChip(SegmentedSeparator::Hairline),
        ),
        (
            2120_u64,
            SegmentedGroupKind::CustomChip(SegmentedSeparator::Dot),
        ),
        (
            2130_u64,
            SegmentedGroupKind::CustomChip(SegmentedSeparator::SplitCut),
        ),
    ];
    let mut children = Vec::with_capacity(specs.len());
    for (base, kind) in specs {
        children.push(LayoutNode::SegmentedGroup(SegmentedGroupMolecule {
            id: WidgetId(base),
            role_label: I18nKey::SegmentedGroupRole,
            kind,
            items: make_segments(base),
            selected_index: sel,
            state: st,
        }));
    }
    LayoutNode::Container {
        id: WidgetId(2199),
        direction: StackDirection::Column,
        surface: SurfaceRole::InspectorCard,
        children,
    }
}

pub fn build_molecules_expression_staging(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let st = forced.unwrap_or(InteractionState::Resting);
    let active_tile = LayoutNode::ExpressionDetectEditTile(ExpressionDetectEditTile {
        id: WidgetId(2201),
        label: I18nKey::ExpressionLiveDetected,
        live_intensity: fixture.live_wave_value,
        live_detected: fixture.live_detected,
        is_edit_target: true,
    });
    let resting_tile = LayoutNode::ExpressionDetectEditTile(ExpressionDetectEditTile {
        id: WidgetId(2202),
        label: I18nKey::ExpressionEditTarget,
        live_intensity: fixture.slider_value,
        live_detected: false,
        is_edit_target: false,
    });
    let commit_bar = LayoutNode::StagingCommitBar(StagingCommitBar {
        id: WidgetId(2203),
        pending_count: fixture.staged_diff_count,
        state: st,
    });
    LayoutNode::Container {
        id: WidgetId(2200),
        direction: StackDirection::Column,
        surface: SurfaceRole::InspectorCard,
        children: vec![active_tile, resting_tile, commit_bar],
    }
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{
        SliderKind, build_molecules_expression_staging, build_molecules_segmented,
        build_molecules_sliders,
    };
    use crate::storybook::fixtures::{StoryFixtureState, StoryPreset};
    use crate::tree::LayoutNode;

    #[test]
    fn builds_all_slider_and_segmented_molecule_variants() -> Result<(), vstrem_tokens::TokenError>
    {
        let p = PaletteTokens::embedded()?;
        let d = M3eDimensions::embedded()?;
        let fix = StoryFixtureState::from_preset(StoryPreset::OscCalibrationWave, &p, &d);
        if let LayoutNode::Container { children, .. } = build_molecules_sliders(&fix, None) {
            assert_eq!(children.len(), 4);
            let has_notches = children.iter().any(|c| {
                matches!(
                    c,
                    LayoutNode::Slider(s)
                        if matches!(&s.kind, SliderKind::DiscreteNotchedIcon { notches, .. } if notches.len() == 4)
                )
            });
            assert!(has_notches);
        }
        if let LayoutNode::Container { children, .. } = build_molecules_segmented(&fix, None) {
            assert_eq!(children.len(), 4);
            let all_three = children
                .iter()
                .all(|c| matches!(c, LayoutNode::SegmentedGroup(g) if g.items.len() == 3));
            assert!(all_three);
        }
        if let LayoutNode::Container { children, .. } =
            build_molecules_expression_staging(&fix, None)
        {
            assert_eq!(children.len(), 3);
        }
        Ok(())
    }
}
