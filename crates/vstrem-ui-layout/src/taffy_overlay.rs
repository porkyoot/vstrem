//! Pure `taffy::Style` positioning rules for `Z0` full-bleed and `Z1` floating HUD overlays.

use taffy::prelude::*;
use vstrem_tokens::M3eDimensions;

use super::layout_box::EdgeInsets;
use super::z_layer::OverlayAnchor;

/// Converts [`EdgeInsets`] to `taffy` padding `Rect<LengthPercentage>`.
pub fn insets_to_pad(i: EdgeInsets) -> Rect<LengthPercentage> {
    Rect {
        left: length(i.left),
        right: length(i.right),
        top: length(i.top),
        bottom: length(i.bottom),
    }
}

/// Converts [`EdgeInsets`] to `taffy` margin `Rect<LengthPercentageAuto>`.
pub fn insets_to_margin(i: EdgeInsets) -> Rect<LengthPercentageAuto> {
    Rect {
        left: length(i.left),
        right: length(i.right),
        top: length(i.top),
        bottom: length(i.bottom),
    }
}

fn apply_centered_overlay(style: &mut Style, anchor: OverlayAnchor, m: f32, pip_reserve: f32) {
    match anchor {
        OverlayAnchor::RightCenter => {
            style.inset = Rect {
                right: length(m),
                top: length(m),
                bottom: length(m),
                left: auto(),
            };
            style.justify_content = JustifyContent::CENTER;
            style.align_items = AlignItems::FLEX_END;
        }
        OverlayAnchor::BottomCenter | OverlayAnchor::BottomCenterWithPip => {
            let right = if anchor == OverlayAnchor::BottomCenterWithPip {
                pip_reserve
            } else {
                m
            };
            style.inset = Rect {
                left: length(m),
                right: length(right),
                bottom: length(m),
                top: auto(),
            };
            style.justify_content = JustifyContent::FLEX_END;
            style.align_items = AlignItems::CENTER;
        }
        _ => {}
    }
}

/// Applies absolute `Position::Absolute` insets and alignment for an [`OverlayAnchor`].
pub fn apply_overlay_style(style: &mut Style, anchor: OverlayAnchor, dims: &M3eDimensions) {
    let m = dims.spacing.section_gap;
    let pip_reserve = dims.split_stage.vr_min_hit_target.mul_add(3.5, m * 2.0);
    style.position = Position::Absolute;
    style.flex_grow = 0.0;
    style.flex_shrink = 0.0;
    style.min_size = Size::auto();
    match anchor {
        OverlayAnchor::FullBleedZ0 => {
            style.inset = Rect {
                left: length(0.0),
                right: length(0.0),
                top: length(0.0),
                bottom: length(0.0),
            };
            style.size = Size::auto();
        }
        OverlayAnchor::TopLeft => {
            style.inset = Rect {
                left: length(m),
                top: length(m),
                right: auto(),
                bottom: auto(),
            };
        }
        OverlayAnchor::TopRight => {
            style.inset = Rect {
                right: length(m),
                top: length(m),
                left: auto(),
                bottom: auto(),
            };
        }
        OverlayAnchor::BottomRight => {
            style.inset = Rect {
                right: length(m),
                bottom: length(m),
                left: auto(),
                top: auto(),
            };
        }
        OverlayAnchor::RightCenter
        | OverlayAnchor::BottomCenter
        | OverlayAnchor::BottomCenterWithPip => {
            apply_centered_overlay(style, anchor, m, pip_reserve);
        }
    }
}

#[cfg(test)]
mod tests {
    use taffy::prelude::*;
    use vstrem_tokens::M3eDimensions;

    use super::apply_overlay_style;
    use crate::z_layer::OverlayAnchor;

    #[test]
    fn configures_absolute_insets_for_all_overlay_anchors() -> Result<(), vstrem_tokens::TokenError>
    {
        let dims = M3eDimensions::embedded()?;
        let m = dims.spacing.section_gap;
        let mut z0 = Style::default();
        apply_overlay_style(&mut z0, OverlayAnchor::FullBleedZ0, &dims);
        assert_eq!(z0.position, Position::Absolute);
        assert_eq!(z0.inset.left, length(0.0));
        assert_eq!(z0.inset.right, length(0.0));
        assert_eq!(z0.size, Size::auto());

        let mut tl = Style::default();
        apply_overlay_style(&mut tl, OverlayAnchor::TopLeft, &dims);
        assert_eq!(tl.inset.left, length(m));
        assert_eq!(tl.inset.top, length(m));

        let mut tr = Style::default();
        apply_overlay_style(&mut tr, OverlayAnchor::TopRight, &dims);
        assert_eq!(tr.inset.right, length(m));
        assert_eq!(tr.inset.top, length(m));

        let mut rc = Style::default();
        apply_overlay_style(&mut rc, OverlayAnchor::RightCenter, &dims);
        assert_eq!(rc.inset.right, length(m));
        assert_eq!(rc.justify_content, JustifyContent::CENTER);

        let mut bc = Style::default();
        apply_overlay_style(&mut bc, OverlayAnchor::BottomCenter, &dims);
        assert_eq!(bc.justify_content, JustifyContent::FLEX_END);
        assert_eq!(bc.align_items, AlignItems::CENTER);

        let mut bcp = Style::default();
        apply_overlay_style(&mut bcp, OverlayAnchor::BottomCenterWithPip, &dims);
        let expected_pip_reserve = dims.split_stage.vr_min_hit_target.mul_add(3.5, m * 2.0);
        assert_eq!(bcp.inset.right, length(expected_pip_reserve));

        let mut br = Style::default();
        apply_overlay_style(&mut br, OverlayAnchor::BottomRight, &dims);
        assert_eq!(br.inset.right, length(m));
        assert_eq!(br.inset.bottom, length(m));
        Ok(())
    }
}
