//! Storybook layout builders for expression tiles, switch row, and staging commit bar.

use vstrem_i18n::I18nKey;

use super::fixtures::StoryFixtureState;
use crate::atoms::{DecoratorButton, UnambiguousSwitch};
use crate::molecules::{ExpressionDetectEditTile, StagingCommitBar};
use crate::roles::{DecoratorButtonVariant, IconGlyph, InteractionState, SurfaceRole, WidgetId};
use crate::tree::{LayoutNode, StackDirection};

struct ExpressionTileSpec {
    id: u64,
    detected: bool,
    target: bool,
    label: I18nKey,
}

const EXPRESSION_TILE_SPECS: [ExpressionTileSpec; 4] = [
    ExpressionTileSpec {
        id: 2201,
        detected: false,
        target: false,
        label: I18nKey::StorybookStateResting,
    },
    ExpressionTileSpec {
        id: 2202,
        detected: true,
        target: false,
        label: I18nKey::ExpressionLiveDetected,
    },
    ExpressionTileSpec {
        id: 2203,
        detected: false,
        target: true,
        label: I18nKey::ExpressionEditTarget,
    },
    ExpressionTileSpec {
        id: 2204,
        detected: true,
        target: true,
        label: I18nKey::ExpressionLiveDetected,
    },
];

const fn make_expression_tile(
    spec: &ExpressionTileSpec,
    fixture: &StoryFixtureState,
) -> LayoutNode {
    LayoutNode::ExpressionDetectEditTile(ExpressionDetectEditTile {
        id: WidgetId(spec.id),
        label: spec.label,
        live_intensity: if spec.detected {
            fixture.live_wave_value
        } else {
            vstrem_domain::UnitFloat::clamped(0.0)
        },
        live_detected: spec.detected,
        is_edit_target: spec.target,
    })
}

fn build_staging_row(pending_count: usize, st: InteractionState) -> LayoutNode {
    LayoutNode::Container {
        id: WidgetId(2212),
        direction: StackDirection::Row,
        surface: SurfaceRole::Canvas,
        children: vec![
            LayoutNode::StagingCommitBar(StagingCommitBar {
                id: WidgetId(2205),
                pending_count,
                state: st,
            }),
            LayoutNode::DecoratorButton(DecoratorButton {
                id: WidgetId(2207),
                label: I18nKey::StorybookSimulateEdit,
                icon: IconGlyph::Plus,
                variant: DecoratorButtonVariant::TertiaryExpressive,
                state: st,
            }),
        ],
    }
}

pub fn build_molecules_expression_staging(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let st = forced.unwrap_or(InteractionState::Resting);
    let tiles: Vec<LayoutNode> = EXPRESSION_TILE_SPECS
        .iter()
        .map(|spec| make_expression_tile(spec, fixture))
        .collect();
    let switch_row = LayoutNode::UnambiguousSwitch(UnambiguousSwitch {
        id: WidgetId(2206),
        label: I18nKey::AtomSwitchRole,
        checked: true,
        state: st,
    });
    LayoutNode::Container {
        id: WidgetId(2200),
        direction: StackDirection::Column,
        surface: SurfaceRole::InspectorCard,
        children: vec![
            LayoutNode::Container {
                id: WidgetId(2210),
                direction: StackDirection::Row,
                surface: SurfaceRole::Canvas,
                children: tiles[..2].to_vec(),
            },
            LayoutNode::Container {
                id: WidgetId(2211),
                direction: StackDirection::Row,
                surface: SurfaceRole::Canvas,
                children: tiles[2..].to_vec(),
            },
            switch_row,
            build_staging_row(fixture.staged_diff_count, st),
        ],
    }
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::build_molecules_expression_staging;
    use crate::storybook::fixtures::{StoryFixtureState, StoryPreset};
    use crate::tree::LayoutNode;

    #[test]
    fn builds_four_orthogonal_tiles_switch_and_staging_bar() -> Result<(), vstrem_tokens::TokenError>
    {
        let p = PaletteTokens::embedded()?;
        let d = M3eDimensions::embedded()?;
        let fix = StoryFixtureState::from_preset(StoryPreset::OscCalibrationWave, &p, &d);
        let root = build_molecules_expression_staging(&fix, None);
        if let LayoutNode::Container { children, .. } = root {
            assert_eq!(children.len(), 4);
        }
        Ok(())
    }
}
