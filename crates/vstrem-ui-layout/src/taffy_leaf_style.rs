//! Pure `taffy::Style` leaf-node mapping for shell regions and stretchable controls.

use taffy::prelude::*;

use super::organisms::CielabPickerVariant;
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
        align_self: Some(AlignSelf::STRETCH),
        min_size: Size {
            width: length(spec.width),
            height: length(spec.height),
        },
        ..Style::default()
    }
}

fn staging_bar_style(spec: LeafSpec) -> Style {
    Style {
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
        | LayoutNode::SpringSpeedCurveEditor(_) => stretch_row_style(spec),
        LayoutNode::CielabRadialColorPicker(p) if p.variant == CielabPickerVariant::Full => {
            stretch_row_style(spec)
        }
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
    use crate::molecules::StagingCommitBar;
    use crate::organisms::{StageOverlayMode, StageViewportSlot};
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
        let btn_st = leaf_style(&btn, spec);
        assert_eq!(btn_st.flex_shrink, 0.0);
        assert_ne!(btn_st.min_size.height, taffy::prelude::auto());

        let stage = LayoutNode::StageViewportSlot(StageViewportSlot {
            id: WidgetId(4),
            label: I18nKey::NavLive,
            aspect_ratio: 16.0 / 9.0,
            overlay_mode: StageOverlayMode::default(),
        });
        let stage_st = leaf_style(&stage, spec);
        assert_eq!(stage_st.flex_shrink, 1.0);
        assert_eq!(stage_st.align_self, Some(taffy::AlignSelf::STRETCH));
        assert_eq!(stage_st.size.width, taffy::prelude::auto());
        assert_ne!(stage_st.min_size.height, taffy::prelude::auto());

        let bar = LayoutNode::StagingCommitBar(StagingCommitBar {
            id: WidgetId(5),
            pending_count: 2,
            state: InteractionState::Resting,
        });
        let bar_st = leaf_style(&bar, spec);
        assert_eq!(bar_st.flex_shrink, 1.0);
        assert_eq!(bar_st.align_self, Some(taffy::AlignSelf::STRETCH));
        assert_eq!(bar_st.size.width, taffy::prelude::length(spec.width));
        assert_eq!(bar_st.size.height, taffy::prelude::length(spec.height));
        assert_eq!(bar_st.min_size.width, taffy::prelude::length(280.0));
    }

    #[test]
    fn stretch_row_and_nav_rail_keep_stretch_and_no_shrink() -> Result<(), vstrem_tokens::TokenError>
    {
        let spec = LeafSpec {
            id: WidgetId(6),
            width: 56.0,
            height: 56.0,
            min_hit_height: 56.0,
            label: I18nKey::ShellThemeToggle,
        };
        let dec = LayoutNode::DecoratorButton(crate::atoms::DecoratorButton {
            id: WidgetId(6),
            label: I18nKey::ShellThemeToggle,
            icon: IconGlyph::ThemeMode,
            variant: crate::roles::DecoratorButtonVariant::PrimaryFilled,
            state: InteractionState::Resting,
        });
        let dec_st = leaf_style(&dec, spec);
        assert_eq!(dec_st.flex_shrink, 0.0);
        assert_eq!(dec_st.align_self, Some(taffy::AlignSelf::STRETCH));

        let rail = LayoutNode::StudioNavRail(crate::organisms::StudioNavRail {
            id: WidgetId(7),
            shell: vstrem_domain::RailShellState::default(),
        });
        let rail_st = leaf_style(&rail, spec);
        assert_eq!(rail_st.flex_shrink, 0.0);
        assert_eq!(rail_st.align_self, Some(taffy::AlignSelf::STRETCH));

        let lab = vstrem_tokens::LabColor::new(50.0, 0.0, 0.0)?;
        let full_pk =
            LayoutNode::CielabRadialColorPicker(crate::organisms::CielabRadialColorPicker {
                id: WidgetId(8),
                live_color: lab,
                staged_color: lab,
                variant: crate::organisms::CielabPickerVariant::Full,
                state: InteractionState::Resting,
            });
        let compact_pk =
            LayoutNode::CielabRadialColorPicker(crate::organisms::CielabRadialColorPicker {
                id: WidgetId(9),
                live_color: lab,
                staged_color: lab,
                variant: crate::organisms::CielabPickerVariant::Compact,
                state: InteractionState::Resting,
            });
        assert_eq!(
            leaf_style(&full_pk, spec).align_self,
            Some(taffy::AlignSelf::STRETCH)
        );
        assert_eq!(leaf_style(&compact_pk, spec).align_self, None);
        Ok(())
    }
}
