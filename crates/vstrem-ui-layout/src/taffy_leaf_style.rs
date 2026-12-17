//! Pure `taffy::Style` leaf-node mapping for shell regions and stretchable controls.

use taffy::prelude::*;

use super::taffy_specs::LeafSpec;
use super::tree::LayoutNode;

fn stretch_row_style(spec: LeafSpec) -> Style {
    Style {
        flex_shrink: 0.0,
        align_self: Some(AlignSelf::STRETCH),
        size: Size {
            width: auto(),
            height: length(spec.height),
        },
        min_size: Size {
            width: length(spec.width),
            height: length(spec.height),
        },
        ..Style::default()
    }
}

fn stage_style(spec: LeafSpec) -> Style {
    Style {
        flex_grow: 1.0,
        flex_shrink: 1.0,
        align_self: Some(AlignSelf::STRETCH),
        size: Size {
            width: auto(),
            height: auto(),
        },
        min_size: Size {
            width: length(spec.width),
            height: length(spec.height),
        },
        ..Style::default()
    }
}

fn staging_bar_style(spec: LeafSpec) -> Style {
    Style {
        flex_shrink: 1.0,
        align_self: Some(AlignSelf::STRETCH),
        size: Size {
            width: length(spec.width),
            height: length(spec.height),
        },
        min_size: Size {
            width: length(spec.min_hit_height * 5.0),
            height: length(spec.height),
        },
        max_size: Size {
            width: percent(1.0),
            height: auto(),
        },
        ..Style::default()
    }
}

/// Computes the `taffy::Style` for a leaf node, enabling honest stretching for shell and full-row controls.
pub fn leaf_style(node: &LayoutNode, spec: LeafSpec) -> Style {
    match node {
        LayoutNode::StudioNavRail(_) => Style {
            flex_shrink: 0.0,
            align_self: Some(AlignSelf::STRETCH),
            size: Size {
                width: length(spec.width),
                height: auto(),
            },
            min_size: Size {
                width: length(spec.width),
                height: length(spec.height),
            },
            ..Style::default()
        },
        LayoutNode::StageViewportSlot(_) | LayoutNode::KittyCompatibleTuiLogTerminal(_) => {
            stage_style(spec)
        }
        LayoutNode::StagingCommitBar(_) => staging_bar_style(spec),
        LayoutNode::DecoratorButton(_)
        | LayoutNode::SegmentedGroup(_)
        | LayoutNode::TelemetryBadge(_)
        | LayoutNode::SpringSpeedCurveEditor(_)
        | LayoutNode::CielabRadialColorPicker(_) => stretch_row_style(spec),
        _ => Style {
            flex_shrink: 0.0,
            size: Size {
                width: length(spec.width),
                height: length(spec.height),
            },
            min_size: Size {
                width: length(spec.width),
                height: length(spec.height),
            },
            ..Style::default()
        },
    }
}

#[cfg(test)]
mod tests {
    use vstrem_i18n::I18nKey;

    use super::leaf_style;
    use crate::atoms::IconButton;
    use crate::roles::{IconGlyph, InteractionState, WidgetId};
    use crate::taffy_specs::LeafSpec;
    use crate::tree::LayoutNode;

    #[test]
    fn non_stretch_leaf_keeps_fixed_dimensions() {
        let spec = LeafSpec {
            id: WidgetId(3),
            width: 56.0,
            height: 56.0,
            min_hit_height: 56.0,
            label: I18nKey::ShellThemeToggle,
        };
        let btn = LayoutNode::IconButton(IconButton {
            id: WidgetId(3),
            label: I18nKey::ShellThemeToggle,
            icon: IconGlyph::ThemeMode,
            state: InteractionState::Resting,
        });
        assert_eq!(leaf_style(&btn, spec).flex_shrink, 0.0);
    }
}
