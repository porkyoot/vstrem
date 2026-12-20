//! Pure geometry & pointer mapping for the CIELAB radial color picker.

use std::f32::consts::PI;

use egui::{Pos2, Rect, Response, Ui};
use vstrem_tokens::LabColor;
use vstrem_ui_layout::{CielabPickerVariant, LayoutNode, WidgetId};

use super::events::UiInteractionEvent;

const RING_R_MID: f32 = 0.83;
const DISC_R: f32 = 0.64;
const AB_MAX: f32 = 128.0;
const THETA_START_DEG: f32 = 45.0;
const ARC_SPAN_DEG: f32 = 270.0;

/// Live and staged CIELAB colors for a [`CielabRadialColorPicker`](vstrem_ui_layout::CielabRadialColorPicker).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PickerColors {
    /// Widget identifier.
    pub id: WidgetId,
    /// Current live broadcast color.
    pub live: LabColor,
    /// Current staged draft color.
    pub staged: LabColor,
    /// Visual/size variant (`Full` vs `Compact` `80x80`).
    pub variant: CielabPickerVariant,
}

/// Finds [`PickerColors`] for `target` inside a declarative [`LayoutNode`] tree.
#[must_use]
pub fn find_picker_colors(node: &LayoutNode, target: WidgetId) -> Option<PickerColors> {
    match node {
        LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
            children.iter().find_map(|c| find_picker_colors(c, target))
        }
        LayoutNode::TonalInspectorCard(card) => card
            .children
            .iter()
            .find_map(|c| find_picker_colors(c, target)),
        LayoutNode::CielabRadialColorPicker(p) if p.id == target => Some(PickerColors {
            id: p.id,
            live: p.live_color,
            staged: p.staged_color,
            variant: p.variant,
        }),
        _ => None,
    }
}

fn map_disc_pointer_to_lab(px: f32, py_down: f32, current: LabColor) -> Option<LabColor> {
    let r = px.hypot(py_down);
    if (0.68..=1.08).contains(&r) {
        let raw_deg = (-px).atan2(py_down) * (180.0 / PI);
        let deg_cw = if raw_deg < 0.0 {
            raw_deg + 360.0
        } else {
            raw_deg
        };
        let frac = ((deg_cw - THETA_START_DEG) / ARC_SPAN_DEG).clamp(0.0, 1.0);
        return LabColor::new(frac * 100.0, current.a(), current.b()).ok();
    }
    if r < 0.68 {
        let scale = if r > DISC_R { DISC_R / r } else { 1.0 };
        let a_star = ((px * scale) / DISC_R) * AB_MAX;
        let b_star = -((py_down * scale) / DISC_R) * AB_MAX;
        return LabColor::new(current.l(), a_star, b_star).ok();
    }
    None
}

pub fn l_star_to_ring_pos(center: Pos2, half: f32, l_star: f32) -> Pos2 {
    let frac = (l_star / 100.0).clamp(0.0, 1.0);
    let rad = frac.mul_add(ARC_SPAN_DEG, THETA_START_DEG) * (PI / 180.0);
    let ring_r = half * RING_R_MID;
    Pos2::new(
        ring_r.mul_add(-rad.sin(), center.x),
        ring_r.mul_add(rad.cos(), center.y),
    )
}

pub fn ab_to_disc_pos(center: Pos2, half: f32, lab: LabColor) -> Pos2 {
    let disc_r = half * DISC_R;
    let nx = (lab.a() / AB_MAX).clamp(-1.0, 1.0);
    let ny = (-lab.b() / AB_MAX).clamp(-1.0, 1.0);
    let len = nx.hypot(ny);
    let (cx, cy) = if len > 1.0 {
        (nx / len, ny / len)
    } else {
        (nx, ny)
    };
    Pos2::new(
        f32::mul_add(cx, disc_r, center.x),
        f32::mul_add(cy, disc_r, center.y),
    )
}

pub fn handle_disc_input(
    ui: &Ui,
    resp: &Response,
    disc_rect: Rect,
    colors: PickerColors,
) -> Option<UiInteractionEvent> {
    if (resp.clicked() || resp.dragged())
        && let Some(pos) = resp.interact_pointer_pos()
    {
        let half = disc_rect.width() * 0.5;
        let px = (pos.x - disc_rect.center().x) / half;
        let py = (pos.y - disc_rect.center().y) / half;
        if let Some(next_lab) = map_disc_pointer_to_lab(px, py, colors.staged) {
            return Some(UiInteractionEvent::ColorPicked(colors.id, next_lab));
        }
    }
    let scroll_y = ui.input(|i| i.smooth_scroll_delta.y);
    if resp.hovered()
        && scroll_y.abs() > 0.1
        && let Ok(next_lab) = LabColor::new(
            scroll_y.mul_add(0.15, colors.staged.l()).clamp(0.0, 100.0),
            colors.staged.a(),
            colors.staged.b(),
        )
    {
        return Some(UiInteractionEvent::ColorPicked(colors.id, next_lab));
    }
    None
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::LabColor;

    use super::map_disc_pointer_to_lab;

    #[test]
    fn maps_ring_and_disc_pointers_to_valid_lab_colors() -> Result<(), vstrem_tokens::TokenError> {
        let base = LabColor::new(50.0, 10.0, -20.0)?;
        let top_ring = map_disc_pointer_to_lab(0.0, -0.84, base);
        assert!(
            top_ring.is_some_and(|c| (c.l() - 50.0).abs() < 1.0 && (c.a() - 10.0).abs() < 1e-4)
        );
        let center_disc = map_disc_pointer_to_lab(0.0, 0.0, base);
        assert!(center_disc.is_some_and(|c| (c.l() - 50.0).abs() < 1e-4
            && c.a().abs() < 1e-4
            && c.b().abs() < 1e-4));
        assert!(map_disc_pointer_to_lab(1.2, 1.2, base).is_none());
        Ok(())
    }
}
