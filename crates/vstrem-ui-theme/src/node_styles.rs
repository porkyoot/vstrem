//! Per-node style projection helpers for `StyledTree`.

use vstrem_tokens::{M3eDimensions, ThemePalette};
use vstrem_ui_layout::{
    DecoratorButtonVariant, InteractionState, LayoutNode, SurfaceRole, WidgetId,
};

use super::color::ThemeColor;
use super::state_style::{
    FontRole, ResolvedWidgetStyle, resolve_button_style, resolve_focus_halo, resolve_font_axis,
    resolve_surface_style,
};

pub struct StyleCtx<'a> {
    pub palette: &'a ThemePalette,
    pub dims: &'a M3eDimensions,
}

fn card_style(
    ctx: &StyleCtx<'_>,
    state: InteractionState,
    font_role: FontRole,
    radius: f32,
) -> ResolvedWidgetStyle {
    let bg = match state {
        InteractionState::Hovered | InteractionState::VrFocused => {
            ctx.palette.surface_container_highest
        }
        InteractionState::Selected => ctx.palette.primary_container,
        _ => ctx.palette.surface_container_high,
    };
    let fg = match state {
        InteractionState::Selected => ctx.palette.on_primary_container,
        _ => ctx.palette.on_surface,
    };
    ResolvedWidgetStyle {
        background: ThemeColor::from_lab(bg),
        foreground: ThemeColor::from_lab(fg),
        border: Some(ThemeColor::from_lab(ctx.palette.outline_variant)),
        focus_halo: resolve_focus_halo(ctx.palette, state),
        corner_radius_px: radius,
        font_axis: resolve_font_axis(ctx.dims, font_role),
        opacity: if state.is_disabled() { 0.38 } else { 1.0 },
    }
}

fn badge_style(active: bool, ctx: &StyleCtx<'_>) -> ResolvedWidgetStyle {
    let variant = if active {
        DecoratorButtonVariant::SecondaryTonal
    } else {
        DecoratorButtonVariant::Outlined
    };
    let mut style = resolve_button_style(ctx.palette, ctx.dims, variant, InteractionState::Resting);
    style.font_axis = resolve_font_axis(ctx.dims, FontRole::TelemetryMono);
    style
}

const fn switch_variant(checked: bool) -> DecoratorButtonVariant {
    if checked {
        DecoratorButtonVariant::SecondaryTonal
    } else {
        DecoratorButtonVariant::Outlined
    }
}

fn btn_atom(
    id: WidgetId,
    variant: DecoratorButtonVariant,
    state: InteractionState,
    ctx: &StyleCtx<'_>,
) -> (WidgetId, ResolvedWidgetStyle) {
    (
        id,
        resolve_button_style(ctx.palette, ctx.dims, variant, state),
    )
}

fn card_atom(
    id: WidgetId,
    state: InteractionState,
    font: FontRole,
    ctx: &StyleCtx<'_>,
) -> (WidgetId, ResolvedWidgetStyle) {
    let radius = match font {
        FontRole::TelemetryMono => ctx.dims.radii.corner_pressed_morph,
        FontRole::UiCasual => ctx.dims.radii.corner_thumbnail,
    };
    (id, card_style(ctx, state, font, radius))
}

fn style_atom_controls(
    node: &LayoutNode,
    ctx: &StyleCtx<'_>,
) -> Option<(WidgetId, ResolvedWidgetStyle)> {
    match node {
        LayoutNode::DecoratorButton(b) => Some(btn_atom(b.id, b.variant, b.state, ctx)),
        LayoutNode::IconButton(b) => Some(btn_atom(
            b.id,
            DecoratorButtonVariant::Outlined,
            b.state,
            ctx,
        )),
        LayoutNode::UnambiguousSwitch(s) => {
            Some(btn_atom(s.id, switch_variant(s.checked), s.state, ctx))
        }
        LayoutNode::ComparatorButton(c) => {
            Some(card_atom(c.id, c.state, FontRole::TelemetryMono, ctx))
        }
        LayoutNode::MaterialChip(c) => {
            let st = if c.selected {
                InteractionState::Selected
            } else {
                c.state
            };
            Some(card_atom(c.id, st, FontRole::UiCasual, ctx))
        }
        _ => None,
    }
}

pub fn style_atom(
    node: &LayoutNode,
    ctx: &StyleCtx<'_>,
) -> Option<(WidgetId, ResolvedWidgetStyle)> {
    style_atom_controls(node, ctx).or_else(|| match node {
        LayoutNode::RoundedMediaThumbnail(t) => {
            Some(card_atom(t.id, t.state, FontRole::UiCasual, ctx))
        }
        LayoutNode::TelemetryBadge(b) => Some((b.id, badge_style(b.active, ctx))),
        LayoutNode::AnchoredBadge(b) => Some(card_atom(b.id, b.state, FontRole::UiCasual, ctx)),
        LayoutNode::ShapeCrop(s) => Some(card_atom(s.id, s.state, FontRole::UiCasual, ctx)),
        LayoutNode::MaterialIcon(m) => Some(card_atom(m.id, m.state, FontRole::TelemetryMono, ctx)),
        _ => None,
    })
}

pub fn style_molecule(
    node: &LayoutNode,
    ctx: &StyleCtx<'_>,
) -> Option<(WidgetId, ResolvedWidgetStyle)> {
    match node {
        LayoutNode::Slider(s) => Some((
            s.id,
            card_style(
                ctx,
                s.state,
                FontRole::TelemetryMono,
                ctx.dims.radii.corner_pill,
            ),
        )),
        LayoutNode::SegmentedGroup(g) => Some((
            g.id,
            card_style(ctx, g.state, FontRole::UiCasual, ctx.dims.radii.corner_pill),
        )),
        LayoutNode::ExpressionDetectEditTile(t) => {
            let st = if t.is_edit_target {
                InteractionState::Selected
            } else {
                InteractionState::Resting
            };
            Some((
                t.id,
                card_style(ctx, st, FontRole::UiCasual, ctx.dims.radii.corner_thumbnail),
            ))
        }
        LayoutNode::StagingCommitBar(b) => Some((
            b.id,
            resolve_surface_style(ctx.palette, ctx.dims, SurfaceRole::FloatingToolbar),
        )),
        _ => None,
    }
}

fn card_org(
    id: WidgetId,
    state: InteractionState,
    radius: f32,
    ctx: &StyleCtx<'_>,
) -> (WidgetId, ResolvedWidgetStyle) {
    (id, card_style(ctx, state, FontRole::TelemetryMono, radius))
}

pub fn style_organism(
    node: &LayoutNode,
    ctx: &StyleCtx<'_>,
) -> Option<(WidgetId, ResolvedWidgetStyle)> {
    let card_r = ctx.dims.radii.corner_card;
    let pip_r = ctx.dims.radii.corner_pip;
    match node {
        LayoutNode::StudioNavRail(r) => Some((
            r.id,
            resolve_surface_style(ctx.palette, ctx.dims, SurfaceRole::NavRail),
        )),
        LayoutNode::FloatingToolbar(tb) => Some((
            tb.id,
            resolve_surface_style(ctx.palette, ctx.dims, SurfaceRole::FloatingToolbar),
        )),
        LayoutNode::LivePiPMonitorFrame(p) => Some((
            p.id,
            resolve_surface_style(ctx.palette, ctx.dims, SurfaceRole::LivePip),
        )),
        LayoutNode::OrbitalDirectionSphere(o) => Some(card_org(o.id, o.state, card_r, ctx)),
        LayoutNode::CielabRadialColorPicker(p) => Some(card_org(p.id, p.state, card_r, ctx)),
        LayoutNode::SpringSpeedCurveEditor(c) => Some(card_org(c.id, c.state, card_r, ctx)),
        LayoutNode::StageViewportSlot(s) => {
            Some(card_org(s.id, InteractionState::Resting, pip_r, ctx))
        }
        LayoutNode::KittyCompatibleTuiLogTerminal(t) => {
            let mut st = resolve_surface_style(ctx.palette, ctx.dims, SurfaceRole::Canvas);
            st.corner_radius_px = card_r;
            st.border = Some(ThemeColor::from_lab(ctx.palette.outline_variant));
            Some((t.id, st))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::I18nKey;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};
    use vstrem_ui_layout::{IconButton, IconGlyph, InteractionState, LayoutNode, WidgetId};

    use super::{StyleCtx, style_atom, style_molecule, style_organism};

    #[test]
    fn dispatches_atom_and_organism_styles() -> Result<(), vstrem_tokens::TokenError> {
        let palettes = PaletteTokens::embedded()?;
        let dims = M3eDimensions::embedded()?;
        let ctx = StyleCtx {
            palette: &palettes.solarized_dark,
            dims: &dims,
        };
        let btn = LayoutNode::IconButton(IconButton {
            id: WidgetId(1),
            label: I18nKey::ShellThemeToggle,
            icon: IconGlyph::ThemeMode,
            state: InteractionState::Resting,
        });
        assert!(style_atom(&btn, &ctx).is_some());
        assert!(style_molecule(&btn, &ctx).is_none());
        assert!(style_organism(&btn, &ctx).is_none());
        Ok(())
    }
}
