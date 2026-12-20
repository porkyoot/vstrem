//! Composite `taffy` 2-row anatomy builder for horizontal `SliderMolecule` variants.

use taffy::{NodeId, Style, TaffyTree};

use super::molecules::SliderKind;

fn slider_header_row(tree: &mut TaffyTree<()>, hit: f32) -> Result<NodeId, taffy::TaffyError> {
    let label_leaf = tree.new_leaf(Style {
        flex_grow: 1.0,
        min_size: taffy::Size {
            width: taffy::prelude::length(hit),
            height: taffy::prelude::length(22.0),
        },
        ..Style::default()
    })?;
    let badge_leaf = tree.new_leaf(Style {
        flex_shrink: 0.0,
        size: taffy::Size {
            width: taffy::prelude::length(48.0),
            height: taffy::prelude::length(22.0),
        },
        ..Style::default()
    })?;
    tree.new_with_children(
        Style {
            justify_content: taffy::JustifyContent::SPACE_BETWEEN,
            align_items: taffy::AlignItems::CENTER,
            size: taffy::Size {
                width: taffy::prelude::percent(1.0),
                height: taffy::prelude::length(22.0),
            },
            gap: taffy::Size {
                width: taffy::prelude::length(12.0),
                height: taffy::prelude::length(0.0),
            },
            ..Style::default()
        },
        &[label_leaf, badge_leaf],
    )
}

fn slider_control_row(
    tree: &mut TaffyTree<()>,
    kind: &SliderKind,
    hit: f32,
) -> Result<NodeId, taffy::TaffyError> {
    let btn_style = Style {
        flex_shrink: 0.0,
        size: taffy::Size {
            width: taffy::prelude::length(hit),
            height: taffy::prelude::length(hit),
        },
        ..Style::default()
    };
    let track_leaf = tree.new_leaf(Style {
        flex_grow: 1.0,
        min_size: taffy::Size {
            width: taffy::prelude::length(40.0),
            height: taffy::prelude::length(28.0),
        },
        size: taffy::Size {
            width: taffy::prelude::auto(),
            height: taffy::prelude::length(28.0),
        },
        ..Style::default()
    })?;
    let mut row_children = Vec::with_capacity(4);
    if matches!(kind, SliderKind::GhostThresholdComparator { .. }) {
        row_children.push(tree.new_leaf(btn_style.clone())?);
    }
    row_children.push(tree.new_leaf(btn_style.clone())?);
    row_children.push(track_leaf);
    row_children.push(tree.new_leaf(btn_style)?);
    tree.new_with_children(
        Style {
            align_items: taffy::AlignItems::CENTER,
            size: taffy::Size {
                width: taffy::prelude::percent(1.0),
                height: taffy::prelude::length(hit),
            },
            gap: taffy::Size {
                width: taffy::prelude::length(8.0),
                height: taffy::prelude::length(0.0),
            },
            ..Style::default()
        },
        &row_children,
    )
}

/// Builds `[HeaderRow, ControlRow]` for horizontal and ghost-threshold `SliderMolecule` variants.
pub fn build_horizontal_slider_rows(
    tree: &mut TaffyTree<()>,
    kind: &SliderKind,
    hit: f32,
) -> Result<[NodeId; 2], taffy::TaffyError> {
    let header_row = slider_header_row(tree, hit)?;
    let control_row = slider_control_row(tree, kind, hit)?;
    Ok([header_row, control_row])
}

#[cfg(test)]
mod tests {
    use taffy::TaffyTree;
    use vstrem_domain::{GhostThreshold, ThresholdComparator, UnitFloat};

    use super::build_horizontal_slider_rows;
    use crate::molecules::SliderKind;

    #[test]
    fn ghost_control_row_includes_comparator_slot() -> Result<(), taffy::TaffyError> {
        let mut tree = TaffyTree::new();
        let ghost = SliderKind::GhostThresholdComparator {
            live_value: UnitFloat::clamped(0.4),
            rule: GhostThreshold {
                comparator: ThresholdComparator::GreaterOrEqual,
                threshold: UnitFloat::clamped(0.5),
                disable_blink_while_active: false,
            },
        };
        let [header, controls] = build_horizontal_slider_rows(&mut tree, &ghost, 56.0)?;
        let header_st = tree.style(header)?;
        assert_eq!(header_st.flex_direction, taffy::FlexDirection::Row);
        assert_eq!(header_st.align_items, taffy::AlignItems::CENTER);
        let h_kids = tree.children(header)?;
        assert_eq!(h_kids.len(), 2);
        let label_st = tree.style(h_kids[0])?;
        assert_eq!(label_st.flex_grow, 1.0);
        assert_eq!(label_st.min_size.height, taffy::prelude::length(22.0));
        let badge_st = tree.style(h_kids[1])?;
        assert_eq!(badge_st.flex_shrink, 0.0);
        assert_eq!(badge_st.size.width, taffy::prelude::length(48.0));

        let ctrl_st = tree.style(controls)?;
        assert_eq!(ctrl_st.flex_direction, taffy::FlexDirection::Row);
        assert_eq!(ctrl_st.align_items, taffy::AlignItems::CENTER);
        assert_eq!(ctrl_st.gap.width, taffy::prelude::length(8.0));
        let c_kids = tree.children(controls)?;
        assert_eq!(c_kids.len(), 4);
        assert_eq!(tree.style(c_kids[0])?.flex_shrink, 0.0);
        assert_eq!(
            tree.style(c_kids[0])?.size.width,
            taffy::prelude::length(56.0)
        );
        let track_st = tree.style(c_kids[2])?;
        assert_eq!(track_st.flex_shrink, 1.0);
        assert_eq!(track_st.min_size.height, taffy::prelude::length(28.0));
        assert_eq!(track_st.size.height, taffy::prelude::length(28.0));
        Ok(())
    }
}
