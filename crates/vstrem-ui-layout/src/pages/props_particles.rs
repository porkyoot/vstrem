//! Declarative composition for Destination 5 — `Props & FX` (`screen-13-particle-fx-creator`).

use vstrem_domain::{
    ParticleColorMode, ParticleEmitMode, ParticleEmitterShape, PropsFxSubView, StudioRoute,
};
use vstrem_i18n::{I18nKey, PropsFxI18nKey};

use super::props_anchors::props_fx_subnav;
use crate::templates::{
    self as w, BtnSpec, ShellPageSpec, StageOverlaySlots, StudioViewProps, build_shell_layout,
    exclusive_group, seg_item, tonal_module_card,
};
use crate::{
    organisms::{
        OrbitalDirectionSphere, OrbitalSphereVariant, SpringSpeedCurveEditor, StageOverlayMode,
    },
    roles::{DecoratorButtonVariant, IconGlyph, InteractionState, WidgetId},
    tree::LayoutNode,
};

const fn pkey(k: PropsFxI18nKey) -> I18nKey {
    I18nKey::PropsFx(k)
}

fn fx_card(id: u64, children: Vec<LayoutNode>) -> LayoutNode {
    tonal_module_card(id, children)
}

fn emission_card(props: &StudioViewProps, state: InteractionState) -> LayoutNode {
    let em = &props.particles.emission;
    let mode_idx = usize::from(em.mode == ParticleEmitMode::OneShotBurst);
    let shape_idx = match em.shape {
        ParticleEmitterShape::Cone => 0,
        ParticleEmitterShape::Sphere => 1,
        ParticleEmitterShape::Box => 2,
    };
    let rate_norm = vstrem_domain::UnitFloat::clamped(em.rate_per_sec / 60.0);
    fx_card(
        6310,
        vec![
            exclusive_group(
                6311,
                &[
                    seg_item(
                        6312,
                        pkey(PropsFxI18nKey::FxModeContinuous),
                        IconGlyph::Play,
                    ),
                    seg_item(
                        6313,
                        pkey(PropsFxI18nKey::FxModeOneShot),
                        IconGlyph::Particles,
                    ),
                ],
                mode_idx,
            ),
            exclusive_group(
                6314,
                &[
                    seg_item(6315, pkey(PropsFxI18nKey::FxShapeCone), IconGlyph::Wind),
                    seg_item(6316, pkey(PropsFxI18nKey::FxShapeSphere), IconGlyph::Light),
                    seg_item(6317, pkey(PropsFxI18nKey::FxShapeBox), IconGlyph::PropsFx),
                ],
                shape_idx,
            ),
            w::slider_h(6318, pkey(PropsFxI18nKey::FxEmissionRate), rate_norm, state),
            w::slider_h(
                6319,
                pkey(PropsFxI18nKey::FxLifetimeJitter),
                em.lifetime_jitter,
                state,
            ),
        ],
    )
}

fn motion_card(props: &StudioViewProps, state: InteractionState) -> LayoutNode {
    let mo = &props.particles.motion;
    let grav_norm = vstrem_domain::UnitFloat::clamped(0.5_f32.mul_add(mo.gravity_scale.get(), 0.5));
    fx_card(
        6320,
        vec![
            w::slider_h(
                6321,
                pkey(PropsFxI18nKey::FxStartSpeed),
                vstrem_domain::UnitFloat::clamped(mo.start_speed / 5.0),
                state,
            ),
            w::slider_h(
                6322,
                pkey(PropsFxI18nKey::FxGravityBuoyancy),
                grav_norm,
                state,
            ),
        ],
    )
}

fn color_chips_row(props: &StudioViewProps) -> LayoutNode {
    let color_idx = match props.particles.appearance.color_mode {
        ParticleColorMode::Fixed(_) => 0,
        ParticleColorMode::OverTime { .. } => 1,
        ParticleColorMode::Random { .. } => 2,
    };
    w::inspector_row(
        6331,
        4.0,
        vec![
            w::filter_chip(
                6332,
                pkey(PropsFxI18nKey::FxColorFixed),
                Some(IconGlyph::Ambiance),
                color_idx == 0,
            ),
            w::filter_chip(
                6333,
                pkey(PropsFxI18nKey::FxColorOverTime),
                Some(IconGlyph::Particles),
                color_idx == 1,
            ),
        ],
    )
}

fn appearance_card(props: &StudioViewProps, state: InteractionState) -> LayoutNode {
    let mo = &props.particles.motion;
    let visual_row = w::inspector_row(
        6336,
        8.0,
        vec![
            LayoutNode::OrbitalDirectionSphere(OrbitalDirectionSphere {
                id: WidgetId(6323),
                label: pkey(PropsFxI18nKey::FxOrbitalForce),
                direction: mo.force_direction,
                variant: OrbitalSphereVariant::Full,
                icon: None,
                rotary_value: None,
                state,
            }),
            LayoutNode::SpringSpeedCurveEditor(SpringSpeedCurveEditor {
                id: WidgetId(6335),
                label: pkey(PropsFxI18nKey::FxSizeOverTime),
                spring: props.spring,
                state,
            }),
        ],
    );
    fx_card(6330, vec![color_chips_row(props), visual_row])
}

/// Builds `screen-13-particle-fx-creator` (`Props & FX` Sub-View 2).
#[must_use]
pub fn build_screen_13_particle_fx_creator(
    props: &StudioViewProps,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let burst_btn = w::dec_btn(
        BtnSpec {
            id: 6340,
            label: pkey(PropsFxI18nKey::FxTestBurstReplay),
            icon: IconGlyph::Play,
            variant: DecoratorButtonVariant::TertiaryExpressive,
        },
        state,
    );
    let count_badge = w::badge(
        6341,
        pkey(PropsFxI18nKey::FxActiveCount),
        format!(
            "{} / {}",
            props.props_fx.active_particles, props.props_fx.max_particles
        ),
        props.props_fx.active_particles > 0,
    );
    build_shell_layout(
        props,
        state,
        ShellPageSpec {
            route: StudioRoute::PropsFx(PropsFxSubView::ParticleFxCreator),
            inspector_title: pkey(PropsFxI18nKey::TabParticleFx),
            inspector_children: vec![
                emission_card(props, state),
                motion_card(props, state),
                appearance_card(props, state),
            ],
            stage_overlay: StageOverlayMode::ParticleEmitterVolume,
            overlays: StageOverlaySlots {
                top_left: Some(props_fx_subnav(PropsFxSubView::ParticleFxCreator, state)),
                top_right: Some(count_badge),
                right_center: None,
                bottom_center: Some(burst_btn),
            },
        },
    )
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{
        InteractionState, ParticleEmitMode, build_screen_13_particle_fx_creator, emission_card,
    };
    use crate::taffy_solve::solve_layout;
    use crate::templates::StudioViewProps;
    use crate::tree::LayoutNode;

    #[test]
    fn screen_13_particle_fx_solves_without_xray_violations()
    -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let mut fix = StudioViewProps::default_with_tokens(&p, &d);
        let root = build_screen_13_particle_fx_creator(&fix, None);
        let solved = solve_layout(&root, &d, 1440, 900)?;
        assert!(solved.controls.len() >= 4);

        let base_card = emission_card(&fix, InteractionState::Resting);
        fix.particles.emission.mode = ParticleEmitMode::ContinuousLoop;
        let cont_card = emission_card(&fix, InteractionState::Resting);
        assert_ne!(base_card, cont_card);
        fix.particles.emission.rate_per_sec = 30.0;
        let half_rate_card = emission_card(&fix, InteractionState::Resting);
        assert_ne!(cont_card, half_rate_card);
        let LayoutNode::Box { children, .. } = half_rate_card else {
            return Err("expected Box from emission_card".into());
        };
        assert!(matches!(
            &children[0],
            LayoutNode::SegmentedGroup(g) if g.selected_index == 0
        ));
        Ok(())
    }
}
