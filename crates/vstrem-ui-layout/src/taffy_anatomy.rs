//! Composite `taffy` subtree builders and `AnatomyPart` population for `UnambiguousSwitch` and `SliderMolecule`.

use std::collections::{BTreeMap, BTreeSet};

use taffy::{NodeId, Style, TaffyTree};
use vstrem_tokens::M3eDimensions;

use super::molecules::SliderKind;
use super::roles::{AnatomyPart, WidgetId};
use super::taffy_specs::LeafSpec;

fn switch_style(spec: LeafSpec, gap: f32) -> Style {
    Style {
        flex_direction: taffy::FlexDirection::Row,
        align_items: taffy::AlignItems::CENTER,
        align_self: Some(taffy::AlignSelf::STRETCH),
        size: taffy::Size {
            width: taffy::prelude::auto(),
            height: taffy::prelude::length(spec.height),
        },
        min_size: taffy::Size {
            width: taffy::prelude::length(spec.width),
            height: taffy::prelude::length(spec.height),
        },
        gap: taffy::Size {
            width: taffy::prelude::length(gap),
            height: taffy::prelude::length(0.0),
        },
        ..Style::default()
    }
}

/// Builds a composite `taffy` subtree for `UnambiguousSwitch` with real `VisibleLabel` + thumb geometry.
fn build_switch_node(
    tree: &mut TaffyTree<()>,
    spec: LeafSpec,
    dims: &M3eDimensions,
    anatomy: &mut BTreeMap<WidgetId, BTreeSet<AnatomyPart>>,
) -> Result<NodeId, taffy::TaffyError> {
    let hit = dims.split_stage.vr_min_hit_target;
    let label_leaf = tree.new_leaf(Style {
        flex_grow: 1.0,
        flex_shrink: 1.0,
        size: taffy::Size {
            width: taffy::prelude::auto(),
            height: taffy::prelude::length(hit),
        },
        min_size: taffy::Size {
            width: taffy::prelude::length(hit),
            height: taffy::prelude::length(hit),
        },
        ..Style::default()
    })?;
    let thumb_leaf = tree.new_leaf(Style {
        flex_shrink: 0.0,
        size: taffy::Size {
            width: taffy::prelude::length(hit),
            height: taffy::prelude::length(hit),
        },
        ..Style::default()
    })?;
    let node_id = tree.new_with_children(
        switch_style(spec, dims.spacing.friend_tight),
        &[label_leaf, thumb_leaf],
    )?;
    anatomy.insert(spec.id, BTreeSet::from([AnatomyPart::VisibleLabel]));
    Ok(node_id)
}

/// Specification for building a composite `SliderMolecule` node.
struct SliderBuildSpec<'a> {
    pub leaf: LeafSpec,
    pub kind: &'a SliderKind,
    pub dims: &'a M3eDimensions,
}

fn slider_sub_leaf(hit: f32, grow: bool) -> Style {
    Style {
        flex_grow: if grow { 1.0 } else { 0.0 },
        flex_shrink: if grow { 1.0 } else { 0.0 },
        min_size: taffy::Size {
            width: taffy::prelude::length(hit),
            height: taffy::prelude::length(hit * 0.5),
        },
        ..Style::default()
    }
}

fn slider_style(slider: &SliderBuildSpec<'_>) -> Style {
    let vertical = matches!(slider.kind, SliderKind::VrStepperVertical { .. });
    let spec = slider.leaf;
    Style {
        flex_direction: if vertical {
            taffy::FlexDirection::Column
        } else {
            taffy::FlexDirection::Row
        },
        align_items: taffy::AlignItems::CENTER,
        align_self: Some(taffy::AlignSelf::STRETCH),
        size: taffy::Size {
            width: if vertical {
                taffy::prelude::length(spec.width)
            } else {
                taffy::prelude::auto()
            },
            height: taffy::prelude::length(spec.height),
        },
        min_size: taffy::Size {
            width: taffy::prelude::length(spec.width),
            height: taffy::prelude::length(spec.height),
        },
        gap: taffy::Size {
            width: taffy::prelude::length(slider.dims.spacing.friend_tight),
            height: taffy::prelude::length(slider.dims.spacing.friend_tight),
        },
        ..Style::default()
    }
}

/// Builds a composite `taffy` subtree for `SliderMolecule` with real `VisibleLabel`, `SliderTrack`, and steppers/notches.
fn build_slider_node(
    tree: &mut TaffyTree<()>,
    slider: &SliderBuildSpec<'_>,
    anatomy: &mut BTreeMap<WidgetId, BTreeSet<AnatomyPart>>,
) -> Result<NodeId, taffy::TaffyError> {
    let hit = slider.dims.split_stage.vr_min_hit_target;
    let label_leaf = tree.new_leaf(slider_sub_leaf(hit, false))?;
    let track_leaf = tree.new_leaf(slider_sub_leaf(hit, true))?;
    let secondary_leaf = tree.new_leaf(slider_sub_leaf(hit, false))?;
    let node_id = tree.new_with_children(
        slider_style(slider),
        &[label_leaf, track_leaf, secondary_leaf],
    )?;
    let secondary_part = match slider.kind {
        SliderKind::DiscreteNotchedIcon { .. } => AnatomyPart::SliderNotches,
        _ => AnatomyPart::SliderSteppers,
    };
    anatomy.insert(
        slider.leaf.id,
        BTreeSet::from([
            AnatomyPart::VisibleLabel,
            AnatomyPart::SliderTrack,
            secondary_part,
        ]),
    );
    Ok(node_id)
}

/// Resolves a leaf/composite `LayoutNode` into a `taffy::NodeId` and its [`LeafSpec`].
pub fn build_leaf_node(
    tree: &mut TaffyTree<()>,
    node: &crate::tree::LayoutNode,
    dims: &M3eDimensions,
    anatomy: &mut BTreeMap<WidgetId, BTreeSet<AnatomyPart>>,
) -> Result<(NodeId, LeafSpec), crate::tree::LayoutError> {
    let hit = dims.split_stage.vr_min_hit_target;
    let spec = super::taffy_specs::spec_atom(node, hit)
        .or_else(|| super::taffy_specs::spec_molecule(node, hit))
        .or_else(|| super::taffy_specs::spec_organism(node, dims))
        .ok_or(crate::tree::LayoutError::InvalidNode(
            "unhandled layout node",
        ))?;
    let taffy_id = match node {
        crate::tree::LayoutNode::UnambiguousSwitch(_) => {
            build_switch_node(tree, spec, dims, anatomy)
        }
        crate::tree::LayoutNode::Slider(sl) => build_slider_node(
            tree,
            &SliderBuildSpec {
                leaf: spec,
                kind: &sl.kind,
                dims,
            },
            anatomy,
        ),
        _ => tree.new_leaf(super::taffy_leaf_style::leaf_style(node, spec)),
    }
    .map_err(|e| crate::tree::LayoutError::Taffy(format!("{e:?}")))?;
    Ok((taffy_id, spec))
}

#[cfg(test)]
mod tests {
    #[test]
    fn populates_anatomy_for_switch_and_slider() -> Result<(), Box<dyn std::error::Error>> {
        let dims = super::M3eDimensions::embedded()?;
        let mut tree = super::TaffyTree::new();
        let mut anatomy = super::BTreeMap::new();
        let sw_spec = super::LeafSpec {
            id: super::WidgetId(1),
            width: 112.0,
            height: 56.0,
            min_hit_height: 56.0,
            label: vstrem_i18n::I18nKey::AtomSwitchRole,
        };
        let sw_id = super::build_switch_node(&mut tree, sw_spec, &dims, &mut anatomy)?;
        assert!(anatomy[&super::WidgetId(1)].contains(&super::AnatomyPart::VisibleLabel));
        let sw_style = tree.style(sw_id)?;
        assert_eq!(sw_style.flex_direction, taffy::FlexDirection::Row);
        assert_eq!(sw_style.align_items, taffy::AlignItems::CENTER);
        assert_eq!(
            sw_style.gap.width,
            taffy::prelude::length(dims.spacing.friend_tight)
        );

        let slider_spec = super::LeafSpec {
            id: super::WidgetId(2),
            ..sw_spec
        };
        let kind = super::SliderKind::VrStepperHorizontal {
            value: vstrem_domain::UnitFloat::ONE,
        };
        let _ = super::build_slider_node(
            &mut tree,
            &super::SliderBuildSpec {
                leaf: slider_spec,
                kind: &kind,
                dims: &dims,
            },
            &mut anatomy,
        )?;
        assert!(anatomy[&super::WidgetId(2)].contains(&super::AnatomyPart::SliderTrack));
        assert!(anatomy[&super::WidgetId(2)].contains(&super::AnatomyPart::SliderSteppers));
        Ok(())
    }
}
