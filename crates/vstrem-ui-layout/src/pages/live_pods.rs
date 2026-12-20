//! Helper pods, `2x2` grids, and toolbars for `screen-01-live-studio`.

use vstrem_i18n::{I18nKey, PageI18nKey};

use crate::molecules::{SegmentedItem, SliderKind, SliderMolecule};
use crate::organisms::{CielabRadialColorPicker, OrbitalDirectionSphere};
use crate::roles::{
    IconGlyph, InteractionState, SegmentedGroupKind, SegmentedSeparator, SurfaceRole, WidgetId,
};
use crate::templates::{
    StudioViewProps, assist_chip, filter_chip, floating_pod_col, grid_2x2, seg_group, switch_atom,
};
use crate::tree::LayoutNode;

const fn pkey(k: PageI18nKey) -> I18nKey {
    I18nKey::Page(k)
}

/// Builds the `2x2` Camera Presets grid (`Bust`, `Close-Up`, `Full Body`, `Desk`).
#[must_use]
pub fn build_camera_presets_grid() -> LayoutNode {
    grid_2x2(
        5101,
        [5106, 5107],
        SurfaceRole::InspectorCard,
        [
            filter_chip(5102, pkey(PageI18nKey::LivePresetBust), None, true),
            filter_chip(5103, pkey(PageI18nKey::LivePresetCloseUp), None, false),
            filter_chip(5104, pkey(PageI18nKey::LivePresetFullBody), None, false),
            filter_chip(5105, pkey(PageI18nKey::LivePresetDesk), None, false),
        ],
    )
}

/// Builds the `2x2` Instant FX trigger pads grid (`Confetti`, `Sparkles`, `Spotlight`, `Hearts`).
#[must_use]
pub fn build_fx_pads_grid() -> LayoutNode {
    grid_2x2(
        5120,
        [5125, 5126],
        SurfaceRole::InspectorCard,
        [
            assist_chip(5121, pkey(PageI18nKey::LiveFxConfetti), None),
            assist_chip(5122, pkey(PageI18nKey::LiveFxSparkles), None),
            assist_chip(5123, pkey(PageI18nKey::LiveFxSpotlight), None),
            assist_chip(5124, pkey(PageI18nKey::LiveFxHearts), None),
        ],
    )
}

/// Builds the `Top-Left` compact Environment Pod (`Auto (Screen)` switch + CIELAB radial picker).
#[must_use]
pub fn build_env_pod(props: &StudioViewProps, state: InteractionState) -> LayoutNode {
    floating_pod_col(
        5130,
        vec![
            switch_atom(
                5134,
                pkey(PageI18nKey::LiveAutoScreenSync),
                props.switch_checked,
                state,
            ),
            LayoutNode::CielabRadialColorPicker(CielabRadialColorPicker {
                id: WidgetId(5133),
                live_color: props.live_color,
                staged_color: props.staged_color,
                state,
            }),
        ],
    )
}

/// Builds the `Top-Right` Telemetry Segmented Chip (`PipeWire`, `FPS`, `OSC`).
#[must_use]
pub fn build_telemetry_chip() -> LayoutNode {
    seg_group(
        5140,
        SegmentedGroupKind::CustomChip(SegmentedSeparator::SplitCut),
        vec![
            SegmentedItem {
                id: WidgetId(5141),
                label: I18nKey::StatusPipeWireLive,
                icon: IconGlyph::Camera,
            },
            SegmentedItem {
                id: WidgetId(5142),
                label: I18nKey::PipFpsLabel,
                icon: IconGlyph::Play,
            },
            SegmentedItem {
                id: WidgetId(5143),
                label: I18nKey::StatusOscReceiving,
                icon: IconGlyph::Face,
            },
        ],
        0,
    )
}

/// Builds the `Right-Center` vertical Camera Floating Toolbar (`Orbital Sphere` + `Vertical Zoom`).
#[must_use]
pub fn build_camera_vertical_pod(props: &StudioViewProps, state: InteractionState) -> LayoutNode {
    floating_pod_col(
        5150,
        vec![
            LayoutNode::OrbitalDirectionSphere(OrbitalDirectionSphere {
                id: WidgetId(5152),
                label: I18nKey::OrbitalElevationLabel,
                direction: props.orbital_direction,
                state,
            }),
            LayoutNode::Slider(SliderMolecule {
                id: WidgetId(5153),
                label: pkey(PageI18nKey::LiveCameraZoom),
                kind: SliderKind::VrStepperVertical {
                    value: props.slider_value,
                },
                state,
                scroll_wheel_first: true,
            }),
        ],
    )
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{
        build_camera_presets_grid, build_camera_vertical_pod, build_env_pod, build_fx_pads_grid,
        build_telemetry_chip,
    };
    use crate::roles::InteractionState;
    use crate::templates::StudioViewProps;
    use crate::tree::LayoutNode;

    #[test]
    fn builds_live_grids_and_z1_hud_pods() -> Result<(), vstrem_tokens::TokenError> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let props = StudioViewProps::default_with_tokens(&p, &d);
        assert!(
            matches!(build_camera_presets_grid(), LayoutNode::Box { children, .. } if children.len() == 2)
        );
        assert!(
            matches!(build_fx_pads_grid(), LayoutNode::Box { children, .. } if children.len() == 2)
        );
        assert!(
            matches!(build_env_pod(&props, InteractionState::Resting), LayoutNode::Box { children, .. } if children.len() == 2)
        );
        assert!(
            matches!(build_telemetry_chip(), LayoutNode::SegmentedGroup(g) if g.items.len() == 3)
        );
        assert!(
            matches!(build_camera_vertical_pod(&props, InteractionState::Resting), LayoutNode::Box { children, .. } if children.len() == 2)
        );
        Ok(())
    }
}
