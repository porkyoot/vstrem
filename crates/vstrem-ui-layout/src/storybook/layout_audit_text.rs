//! Rule 2 (`TextTruncationViolation`): checks translated text + icon + padding fit within solved bounds.

use std::collections::BTreeMap;

use vstrem_domain::I18nKey;
use vstrem_tokens::M3eDimensions;

use super::layout_audit_types::TextTruncationViolation;
use crate::molecules::SegmentedGroupMolecule;
use crate::roles::{ControlBounds, WidgetId};
use crate::tree::LayoutNode;

const EPS: f32 = 0.01;
const CHAR_WIDTH_RATIO: f32 = 0.56;

fn count_f32(n: usize) -> f32 {
    f32::from(u16::try_from(n).unwrap_or(u16::MAX))
}

fn estimate_text_px(text: &str, font_size: f32) -> f32 {
    count_f32(text.chars().count()) * font_size * CHAR_WIDTH_RATIO
}

pub fn walk_nodes<'a>(node: &'a LayoutNode, visit: &mut impl FnMut(&'a LayoutNode)) {
    visit(node);
    let children: &[LayoutNode] = match node {
        LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => children,
        LayoutNode::TonalInspectorCard(card) => &card.children,
        _ => &[],
    };
    for child in children {
        walk_nodes(child, visit);
    }
}

struct TextAuditCtx<'a> {
    controls: &'a BTreeMap<WidgetId, ControlBounds>,
    font_size: f32,
    pad_h: f32,
    icon_w: f32,
    gap: f32,
    resolve: &'a dyn Fn(I18nKey) -> String,
    out: Vec<TextTruncationViolation>,
}

impl TextAuditCtx<'_> {
    fn push_if_overflow(&mut self, id: WidgetId, label: I18nKey, required: f32, available: f32) {
        if required > available + EPS {
            self.out.push(TextTruncationViolation {
                id,
                label,
                required_width: required,
                available_width: available,
            });
        }
    }

    fn text_px(&self, key: I18nKey) -> f32 {
        estimate_text_px(&(self.resolve)(key), self.font_size)
    }

    fn check_box(&mut self, id: WidgetId, label: I18nKey, required: f32) {
        if let Some(c) = self.controls.get(&id) {
            self.push_if_overflow(id, label, required, c.width);
        }
    }

    fn check_segmented(&mut self, group: &SegmentedGroupMolecule) {
        let Some(c) = self.controls.get(&group.id) else {
            return;
        };
        let seg_w = c.width / count_f32(group.items.len().max(1));
        for item in &group.items {
            let req = self.gap.mul_add(2.0, self.icon_w) + self.text_px(item.label);
            self.push_if_overflow(item.id, item.label, req, seg_w);
        }
    }

    fn check_node(&mut self, node: &LayoutNode) {
        match node {
            LayoutNode::DecoratorButton(b) => {
                let req = self.pad_h + self.icon_w + self.gap + self.text_px(b.label);
                self.check_box(b.id, b.label, req);
            }
            LayoutNode::MaterialChip(ch) => {
                let icon = if ch.icon.is_some() {
                    self.icon_w + self.gap
                } else {
                    0.0
                };
                let req = self.pad_h + icon + self.text_px(ch.label);
                self.check_box(ch.id, ch.label, req);
            }
            LayoutNode::TelemetryBadge(b) => {
                let val_px = estimate_text_px(&b.value_text, self.font_size);
                let req = self.pad_h + self.gap + self.text_px(b.label) + val_px;
                self.check_box(b.id, b.label, req);
            }
            LayoutNode::ExpressionDetectEditTile(t) => {
                let req = self.pad_h + self.gap + self.text_px(t.label);
                self.check_box(t.id, t.label, req);
            }
            LayoutNode::StagingCommitBar(b) => {
                let discard = self.text_px(I18nKey::StagingDiscardDraft);
                let commit = self.text_px(I18nKey::StagingCommitToLive);
                let req = (self.pad_h + self.icon_w + self.gap).mul_add(2.0, discard) + commit;
                self.check_box(b.id, I18nKey::StagingCommitToLive, req);
            }
            LayoutNode::SegmentedGroup(g) => self.check_segmented(g),
            _ => {}
        }
    }
}

pub fn check_text_truncation(
    root: &LayoutNode,
    controls: &BTreeMap<WidgetId, ControlBounds>,
    dims: &M3eDimensions,
    resolve_text: &dyn Fn(I18nKey) -> String,
) -> Vec<TextTruncationViolation> {
    let typo_scale = dims.typography.scale;
    let mut ctx = TextAuditCtx {
        controls,
        font_size: typo_scale.label_large.size_px,
        pad_h: dims.spacing.friend_group * 2.0,
        icon_w: dims.spacing.section_gap,
        gap: dims.spacing.friend_tight,
        resolve: resolve_text,
        out: Vec::new(),
    };
    walk_nodes(root, &mut |node| ctx.check_node(node));
    ctx.out
}
