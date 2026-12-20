//! Unit tests for `taffy_anatomy` composite builders and `taffy_specs` sizing.

use std::collections::BTreeMap;

use taffy::TaffyTree;
use vstrem_domain::UnitFloat;
use vstrem_i18n::I18nKey;
use vstrem_tokens::M3eDimensions;

use super::super::atoms::UnambiguousSwitch;
use super::super::molecules::{NotchSpec, SliderKind, SliderMolecule};
use super::super::organisms::{StageOverlayMode, StageViewportSlot};
use super::super::roles::{AnatomyPart, IconGlyph, InteractionState, WidgetId};
use super::super::taffy_specs::{LeafSpec, spec_atom, spec_organism};
use super::super::taffy_specs_molecules::spec_molecule;
use super::super::tree::LayoutNode;
use super::{SliderBuildSpec, build_leaf_node, build_slider_node, build_switch_node};

#[test]
fn populates_anatomy_for_switch() -> Result<(), Box<dyn std::error::Error>> {
    let dims = M3eDimensions::embedded()?;
    let mut tree = TaffyTree::new();
    let mut anatomy = BTreeMap::new();
    let sw_spec = LeafSpec {
        id: WidgetId(1),
        width: 112.0,
        height: 56.0,
        min_hit_height: 56.0,
        label: I18nKey::AtomSwitchRole,
    };
    let sw_id = build_switch_node(&mut tree, sw_spec, &dims, &mut anatomy)?;
    assert!(anatomy[&WidgetId(1)].contains(&AnatomyPart::VisibleLabel));
    let sw_style = tree.style(sw_id)?;
    assert_eq!(sw_style.flex_direction, taffy::FlexDirection::Row);
    assert_eq!(sw_style.align_items, taffy::AlignItems::CENTER);
    assert_eq!(sw_style.align_self, Some(taffy::AlignSelf::STRETCH));
    assert_ne!(sw_style.size.height, taffy::prelude::auto());
    assert_ne!(sw_style.min_size.height, taffy::prelude::auto());
    assert_eq!(
        sw_style.gap.width,
        taffy::prelude::length(dims.spacing.friend_tight)
    );
    let sw_children = tree.children(sw_id)?;
    let sw_label_st = tree.style(sw_children[0])?;
    let sw_track_st = tree.style(sw_children[1])?;
    assert_eq!(sw_label_st.flex_grow, 1.0);
    assert_eq!(sw_label_st.flex_shrink, 1.0);
    assert_ne!(sw_label_st.size.height, taffy::prelude::auto());
    assert_ne!(sw_label_st.min_size.width, taffy::prelude::auto());
    assert_eq!(sw_track_st.flex_shrink, 0.0);
    assert_ne!(sw_track_st.size.width, taffy::prelude::auto());
    Ok(())
}

fn assert_slider_rows(
    tree: &TaffyTree<()>,
    slider_node: taffy::NodeId,
    dims: &M3eDimensions,
) -> Result<(), Box<dyn std::error::Error>> {
    let slider_children = tree.children(slider_node)?;
    assert_eq!(slider_children.len(), 2);
    let header_st = tree.style(slider_children[0])?;
    assert_eq!(header_st.flex_direction, taffy::FlexDirection::Row);
    assert_eq!(
        header_st.justify_content,
        taffy::JustifyContent::SPACE_BETWEEN
    );
    assert_eq!(header_st.size.height, taffy::prelude::length(22.0));
    assert_eq!(header_st.gap.width, taffy::prelude::length(12.0));
    let control_row_st = tree.style(slider_children[1])?;
    assert_eq!(control_row_st.flex_direction, taffy::FlexDirection::Row);
    assert_eq!(
        control_row_st.size.height,
        taffy::prelude::length(dims.split_stage.vr_min_hit_target)
    );
    let row_children = tree.children(slider_children[1])?;
    assert_eq!(row_children.len(), 3);
    assert_eq!(tree.style(row_children[1])?.flex_grow, 1.0);
    Ok(())
}

#[test]
fn populates_anatomy_for_slider() -> Result<(), Box<dyn std::error::Error>> {
    let dims = M3eDimensions::embedded()?;
    let mut tree = TaffyTree::new();
    let mut anatomy = BTreeMap::new();
    let slider_spec = LeafSpec {
        id: WidgetId(2),
        width: 224.0,
        height: 80.0,
        min_hit_height: 56.0,
        label: I18nKey::AtomSwitchRole,
    };
    let kind = SliderKind::VrStepperHorizontal {
        value: UnitFloat::ONE,
    };
    let slider_node = build_slider_node(
        &mut tree,
        &SliderBuildSpec {
            leaf: slider_spec,
            kind: &kind,
            dims: &dims,
        },
        &mut anatomy,
    )?;
    let slider_style_res = tree.style(slider_node)?;
    assert_eq!(
        slider_style_res.flex_direction,
        taffy::FlexDirection::Column
    );
    assert_eq!(slider_style_res.align_items, taffy::AlignItems::STRETCH);
    assert_eq!(slider_style_res.align_self, Some(taffy::AlignSelf::STRETCH));
    assert_ne!(slider_style_res.min_size.height, taffy::prelude::auto());
    assert_eq!(
        slider_style_res.gap.height,
        taffy::prelude::length(dims.spacing.friend_tight)
    );
    assert_slider_rows(&tree, slider_node, &dims)?;
    assert!(anatomy[&WidgetId(2)].contains(&AnatomyPart::SliderTrack));
    assert!(anatomy[&WidgetId(2)].contains(&AnatomyPart::SliderSteppers));
    Ok(())
}

#[test]
fn vertical_slider_direction_is_column() -> Result<(), Box<dyn std::error::Error>> {
    let dims = M3eDimensions::embedded()?;
    let mut tree = TaffyTree::new();
    let mut anatomy = BTreeMap::new();
    let v_slider = LayoutNode::Slider(SliderMolecule::new(
        WidgetId(10),
        I18nKey::SliderValueRole,
        SliderKind::VrStepperVertical {
            value: UnitFloat::clamped(0.5),
        },
    ));
    let (v_id, _) = build_leaf_node(&mut tree, &v_slider, &dims, &mut anatomy)?;
    assert_eq!(
        tree.style(v_id)?.flex_direction,
        taffy::FlexDirection::Column
    );
    let children = tree.children(v_id)?;
    let mid_st = tree.style(children[1])?;
    let hit = dims.split_stage.vr_min_hit_target;
    assert_eq!(mid_st.flex_grow, 1.0);
    assert_eq!(mid_st.flex_shrink, 1.0);
    assert_eq!(mid_st.min_size.width, taffy::prelude::length(hit));
    assert_eq!(mid_st.min_size.height, taffy::prelude::length(hit * 0.5));
    Ok(())
}

#[test]
fn exact_taffy_specs_scale_with_hit() -> Result<(), Box<dyn std::error::Error>> {
    let dims = M3eDimensions::embedded()?;
    let hit = dims.split_stage.vr_min_hit_target;
    let sw = LayoutNode::UnambiguousSwitch(UnambiguousSwitch {
        id: WidgetId(11),
        label: I18nKey::AtomSwitchRole,
        checked: false,
        state: InteractionState::Resting,
    });
    assert!(spec_atom(&sw, hit).ok_or("sw")?.width >= hit * 3.6);

    let notched = LayoutNode::Slider(SliderMolecule::new(
        WidgetId(12),
        I18nKey::SliderValueRole,
        SliderKind::DiscreteNotchedIcon {
            notches: vec![
                NotchSpec {
                    icon: IconGlyph::AspectRatio,
                    caption: I18nKey::NavLive,
                };
                4
            ],
            selected_index: 0,
        },
    ));
    assert!(
        f32::mul_add(
            hit,
            -4.0,
            spec_molecule(&notched, hit).ok_or("notched")?.width
        )
        .abs()
            < 1e-4
    );

    let h_sl = LayoutNode::Slider(SliderMolecule::new(
        WidgetId(13),
        I18nKey::SliderValueRole,
        SliderKind::VrStepperHorizontal {
            value: UnitFloat::clamped(0.5),
        },
    ));
    assert!(f32::mul_add(hit, -4.0, spec_molecule(&h_sl, hit).ok_or("h_sl")?.width).abs() < 1e-4);
    Ok(())
}

#[test]
fn stage_viewport_spec_scales_with_hit() -> Result<(), Box<dyn std::error::Error>> {
    let dims = M3eDimensions::embedded()?;
    let hit = dims.split_stage.vr_min_hit_target;
    let st = LayoutNode::StageViewportSlot(StageViewportSlot {
        id: WidgetId(14),
        label: I18nKey::NavLive,
        aspect_ratio: 16.0 / 9.0,
        overlay_mode: StageOverlayMode::default(),
    });
    let st_spec = spec_organism(&st, &dims).ok_or("st")?;
    assert!(f32::mul_add(hit, -6.5, st_spec.width).abs() < 1e-4);
    assert!(f32::mul_add(hit, -8.0, st_spec.height).abs() < 1e-4);
    Ok(())
}
