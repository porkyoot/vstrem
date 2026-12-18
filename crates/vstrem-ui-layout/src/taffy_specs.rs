//! Pure `taffy` leaf-size specifications derived from `M3eDimensions`.

use std::collections::{BTreeMap, BTreeSet};

use vstrem_i18n::I18nKey;
use vstrem_tokens::M3eDimensions;

use super::atoms::M3ChipKind;
use super::layout_box::SurfaceBounds;
use super::molecules::SliderKind;
use super::roles::{AnatomyPart, ControlBounds, MediaAspect, WidgetId};
use super::taffy_measure::{count_to_f32, estimate_raw_text_px, hug_key_text_px};
use super::tree::LayoutNode;

/// Result of solving a [`LayoutNode`] tree against a viewport and [`M3eDimensions`].
#[derive(Debug, Clone, PartialEq)]
pub struct SolvedLayout {
    /// Computed root bounding width and height.
    pub root_size: (f32, f32),
    /// Flattened list of all interactive control bounding boxes in absolute coordinates.
    pub controls: Vec<ControlBounds>,
    /// Pre-order list of tonal container/card surfaces rendered behind nested children.
    pub surfaces: Vec<SurfaceBounds>,
    /// Anatomical sub-boxes emitted for composite controls (`UnambiguousSwitch`, `SliderMolecule`).
    pub anatomy: BTreeMap<WidgetId, BTreeSet<AnatomyPart>>,
}

pub fn dim_to_f32(v: u32) -> f32 {
    f32::from(u16::try_from(v).unwrap_or(u16::MAX))
}

#[derive(Clone, Copy)]
pub struct LeafSpec {
    pub id: WidgetId,
    pub width: f32,
    pub height: f32,
    pub min_hit_height: f32,
    pub label: I18nKey,
}

fn spec_atom_controls(node: &LayoutNode, hit: f32) -> Option<LeafSpec> {
    match node {
        LayoutNode::DecoratorButton(b) => {
            let w = 80.0 + hug_key_text_px(b.label, 15.0);
            Some(org_spec(b.id, OrgBox::new(w, hit, hit), b.label))
        }
        LayoutNode::IconButton(b) => Some(org_spec(b.id, OrgBox::new(hit, hit, hit), b.label)),
        LayoutNode::UnambiguousSwitch(s) => {
            let w = (88.0 + hug_key_text_px(s.label, 15.0)).max(hit * 3.6);
            Some(org_spec(s.id, OrgBox::new(w, hit, hit), s.label))
        }
        LayoutNode::ComparatorButton(c) => Some(org_spec(
            c.id,
            OrgBox::new(hit, hit, hit),
            c.accessible_label(),
        )),
        LayoutNode::MaterialChip(c) => {
            let icon_w = if c.icon.is_some() || c.kind == M3ChipKind::Filter {
                32.0
            } else {
                0.0
            };
            let close_w = if c.kind == M3ChipKind::Input {
                24.0
            } else {
                0.0
            };
            let w = (32.0 + icon_w + close_w + hug_key_text_px(c.label, 15.0)).max(hit * 1.8);
            Some(org_spec(c.id, OrgBox::new(w, hit, hit), c.label))
        }
        _ => None,
    }
}

fn spec_atom_media(node: &LayoutNode, hit: f32) -> Option<LeafSpec> {
    match node {
        LayoutNode::RoundedMediaThumbnail(t) => {
            let min_w = hug_key_text_px(t.label, 10.5) + 64.0;
            let (w, th) = match t.aspect {
                MediaAspect::Ratio16x9 => (min_w.max(hit * 3.4), hit * 2.0),
                MediaAspect::Square1x1 => {
                    let side = min_w.max(hit * 2.9);
                    (side, side)
                }
            };
            Some(org_spec(t.id, OrgBox::new(w, th, hit), t.label))
        }
        LayoutNode::TelemetryBadge(b) => {
            let val_px = estimate_raw_text_px(&b.value_text, 15.0).max(52.0);
            let w = (52.0 + hug_key_text_px(b.label, 15.0) + val_px).max(hit * 3.2);
            Some(org_spec(b.id, OrgBox::new(w, hit, hit), b.label))
        }
        LayoutNode::AnchoredBadge(b) => Some(org_spec(
            b.id,
            OrgBox::new(hit * 1.4, hit * 1.25, hit),
            b.label,
        )),
        LayoutNode::ShapeCrop(s) => Some(org_spec(
            s.id,
            OrgBox::new(hit * 1.66, hit * 1.55, hit),
            s.label,
        )),
        LayoutNode::MaterialIcon(m) => Some(org_spec(
            m.id,
            OrgBox::new(hit * 3.0, hit * 1.85, hit),
            m.label,
        )),
        _ => None,
    }
}

pub fn spec_atom(node: &LayoutNode, hit: f32) -> Option<LeafSpec> {
    spec_atom_controls(node, hit).or_else(|| spec_atom_media(node, hit))
}

pub fn spec_molecule(node: &LayoutNode, hit: f32) -> Option<LeafSpec> {
    match node {
        LayoutNode::Slider(s) => {
            let (width, height) = match &s.kind {
                SliderKind::VrStepperVertical { .. } => (hit, hit * 3.0),
                SliderKind::DiscreteNotchedIcon { notches, .. } => {
                    (hit * count_to_f32(notches.len().max(3)), hit)
                }
                SliderKind::VrStepperHorizontal { .. }
                | SliderKind::GhostThresholdComparator { .. } => (hit * 4.0, hit),
            };
            Some(LeafSpec {
                id: s.id,
                width,
                height,
                min_hit_height: hit,
                label: s.label,
            })
        }
        LayoutNode::SegmentedGroup(g) => Some(LeafSpec {
            id: g.id,
            width: hit * 1.65 * count_to_f32(g.items.len().max(2)), 
            height: hit,
            min_hit_height: hit,
            label: g.role_label,
        }),
        LayoutNode::ExpressionDetectEditTile(t) => Some(LeafSpec {
            id: t.id,
            width: hit * 5.1,
            height: hit,
            min_hit_height: hit,
            label: t.label,
        }),
        LayoutNode::StagingCommitBar(b) => Some(LeafSpec {
            id: b.id,
            width: hit * 8.25,
            height: hit,
            min_hit_height: hit,
            label: I18nKey::StagingCommitToLive,
        }),
        _ => None,
    }
}

#[derive(Clone, Copy)]
struct OrgBox {
    w: f32,
    h: f32,
    hit: f32,
}

impl OrgBox {
    const fn new(w: f32, h: f32, hit: f32) -> Self {
        Self { w, h, hit }
    }
}

const fn org_spec(id: WidgetId, box_dim: OrgBox, label: I18nKey) -> LeafSpec {
    LeafSpec {
        id,
        width: box_dim.w,
        height: box_dim.h,
        min_hit_height: box_dim.hit,
        label,
    }
}

pub fn spec_organism(node: &LayoutNode, dims: &M3eDimensions) -> Option<LeafSpec> {
    let hit = dims.split_stage.vr_min_hit_target;
    match node {
        LayoutNode::StudioNavRail(r) => {
            let b = OrgBox::new(dims.split_stage.nav_rail_width, hit * 6.0, hit);
            Some(org_spec(r.id, b, I18nKey::NavLive))
        }
        LayoutNode::FloatingToolbar(tb) => {
            let tb_h = dims.split_stage.floating_toolbar_height;
            let span = tb_h * count_to_f32(tb.items.len().max(1));
            let b = if tb.horizontal {
                OrgBox::new(span, tb_h, tb_h)
            } else {
                OrgBox::new(tb_h, span, tb_h)
            };
            Some(org_spec(tb.id, b, tb.label))
        }
        LayoutNode::LivePiPMonitorFrame(p) => Some(org_spec(
            p.id,
            OrgBox::new(hit * 3.5, hit * 2.0, hit),
            I18nKey::PipLiveBadge,
        )),
        LayoutNode::OrbitalDirectionSphere(o) => Some(org_spec(
            o.id,
            OrgBox::new(hit * 2.5, hit * 2.5, hit),
            o.label,
        )),
        LayoutNode::CielabRadialColorPicker(p) => Some(org_spec(
            p.id,
            OrgBox::new(hit * 4.5, hit * 5.5, hit),
            I18nKey::ColorPickerChromaticDisc,
        )),
        LayoutNode::SpringSpeedCurveEditor(c) => Some(org_spec(
            c.id,
            OrgBox::new(hit * 4.0, hit * 3.0, hit),
            c.label,
        )),
        LayoutNode::StageViewportSlot(s) => Some(org_spec(
            s.id,
            OrgBox::new(hit * 6.5, hit * 8.0, hit),
            s.label,
        )),
        LayoutNode::KittyCompatibleTuiLogTerminal(t) => Some(org_spec(
            t.id,
            OrgBox::new(hit * 14.0, hit * 8.5, hit),
            t.label,
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use vstrem_i18n::I18nKey;
    use vstrem_tokens::M3eDimensions;

    use super::super::atoms::IconButton;
    use super::super::roles::{IconGlyph, InteractionState, WidgetId};
    use super::super::tree::LayoutNode;
    use super::{spec_atom, spec_molecule, spec_organism};

    #[test]
    fn resolves_leaf_spec_without_overlap() -> Result<(), vstrem_tokens::TokenError> {
        let dims = M3eDimensions::embedded()?;
        let btn = LayoutNode::IconButton(IconButton {
            id: WidgetId(1),
            label: I18nKey::ShellThemeToggle,
            icon: IconGlyph::ThemeMode,
            state: InteractionState::Resting,
        });
        let spec = spec_atom(&btn, dims.split_stage.vr_min_hit_target);
        assert!(spec.is_some());
        assert!(spec_molecule(&btn, 56.0).is_none());
        assert!(spec_organism(&btn, &dims).is_none());
        assert!((super::dim_to_f32(800) - 800.0).abs() < f32::EPSILON);
        Ok(())
    }
}
