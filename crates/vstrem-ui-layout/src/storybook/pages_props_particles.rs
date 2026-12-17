//! Declarative composition for Destination 5 — `Props & FX` (`screen-13-particle-fx-creator`).

use vstrem_domain::{
    ParticleColorMode, ParticleEmitMode, ParticleEmitterShape, PropsFxSubView, StudioRoute,
};
use vstrem_i18n::{I18nKey, PropsFxI18nKey};

use super::fixtures::StoryFixtureState;
use super::pages_batch_b_helpers::{exclusive_group, seg_item};
use super::pages_props_anchors::props_fx_subnav;
use super::pages_shell::{ShellPageSpec, build_shell_layout};
use super::pages_widgets::{self as w, BtnSpec};
use crate::{
    organisms::{OrbitalDirectionSphere, SpringSpeedCurveEditor, StageOverlayMode},
    roles::{DecoratorButtonVariant, IconGlyph, InteractionState, WidgetId},
    tree::LayoutNode,
};

const fn pkey(k: PropsFxI18nKey) -> I18nKey {
    I18nKey::PropsFx(k)
}

fn presets_and_anchor_row(_state: InteractionState) -> LayoutNode {
    w::inspector_row(
        6301,
        8.0,
        vec![
            w::filter_chip(
                6302,
                pkey(PropsFxI18nKey::FxPresetSoapBubbles),
                Some(IconGlyph::Particles),
                true,
            ),
            w::filter_chip(6303, pkey(PropsFxI18nKey::FxPresetConfetti), None, false),
            w::filter_chip(6304, pkey(PropsFxI18nKey::FxPresetStarAura), None, false),
            w::filter_chip(
                6305,
                pkey(PropsFxI18nKey::PropsAnchorRightHand),
                Some(IconGlyph::PropsFx),
                false,
            ),
        ],
    )
}

fn emission_card(fixture: &StoryFixtureState, state: InteractionState) -> LayoutNode {
    let em = &fixture.particles.emission;
    let mode_idx = usize::from(em.mode == ParticleEmitMode::OneShotBurst);
    let shape_idx = match em.shape {
        ParticleEmitterShape::Cone => 0,
        ParticleEmitterShape::Sphere => 1,
        ParticleEmitterShape::Box => 2,
    };
    let rate_norm = vstrem_domain::UnitFloat::clamped(em.rate_per_sec / 60.0);
    LayoutNode::TonalInspectorCard(crate::tree::TonalInspectorCard {
        id: WidgetId(6310),
        title: pkey(PropsFxI18nKey::FxCardEmission),
        compact: true,
        children: vec![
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
    })
}

fn motion_card(fixture: &StoryFixtureState, state: InteractionState) -> LayoutNode {
    let mo = &fixture.particles.motion;
    let grav_norm = vstrem_domain::UnitFloat::clamped(0.5_f32.mul_add(mo.gravity_scale.get(), 0.5));
    LayoutNode::TonalInspectorCard(crate::tree::TonalInspectorCard {
        id: WidgetId(6320),
        title: pkey(PropsFxI18nKey::FxCardMotion),
        compact: true,
        children: vec![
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
            LayoutNode::OrbitalDirectionSphere(OrbitalDirectionSphere {
                id: WidgetId(6323),
                label: pkey(PropsFxI18nKey::FxOrbitalForce),
                direction: mo.force_direction,
                state,
            }),
            w::slider_h(6324, pkey(PropsFxI18nKey::FxAirDrag), mo.air_drag, state),
        ],
    })
}

fn appearance_card(fixture: &StoryFixtureState, state: InteractionState) -> LayoutNode {
    let app = &fixture.particles.appearance;
    let color_idx = match app.color_mode {
        ParticleColorMode::Fixed(_) => 0,
        ParticleColorMode::OverTime { .. } => 1,
        ParticleColorMode::Random { .. } => 2,
    };
    LayoutNode::TonalInspectorCard(crate::tree::TonalInspectorCard {
        id: WidgetId(6330),
        title: pkey(PropsFxI18nKey::FxCardAppearance),
        compact: true,
        children: vec![
            exclusive_group(
                6331,
                &[
                    seg_item(
                        6332,
                        pkey(PropsFxI18nKey::FxColorFixed),
                        IconGlyph::Ambiance,
                    ),
                    seg_item(
                        6333,
                        pkey(PropsFxI18nKey::FxColorOverTime),
                        IconGlyph::Particles,
                    ),
                    seg_item(6334, pkey(PropsFxI18nKey::FxColorRandom), IconGlyph::Wind),
                ],
                color_idx,
            ),
            LayoutNode::SpringSpeedCurveEditor(SpringSpeedCurveEditor {
                id: WidgetId(6335),
                label: pkey(PropsFxI18nKey::FxSizeOverTime),
                spring: fixture.spring,
                state,
            }),
        ],
    })
}

/// Builds `screen-13-particle-fx-creator` (`Props & FX` Sub-View 2).
#[must_use]
pub fn build_screen_13_particle_fx_creator(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let pods = vec![
        w::dec_btn(
            BtnSpec {
                id: 6340,
                label: pkey(PropsFxI18nKey::FxTestBurstReplay),
                icon: IconGlyph::Play,
                variant: DecoratorButtonVariant::TertiaryExpressive,
            },
            state,
        ),
        w::badge(
            6341,
            pkey(PropsFxI18nKey::FxActiveCount),
            "48 / 64".to_owned(),
            true,
        ),
    ];
    build_shell_layout(
        fixture,
        state,
        ShellPageSpec {
            route: StudioRoute::PropsFx(PropsFxSubView::ParticleFxCreator),
            inspector_title: pkey(PropsFxI18nKey::TabParticleFx),
            inspector_children: vec![
                presets_and_anchor_row(state),
                emission_card(fixture, state),
                motion_card(fixture, state),
                appearance_card(fixture, state),
            ],
            top_tabs: Some(props_fx_subnav(PropsFxSubView::ParticleFxCreator, state)),
            stage_overlay: StageOverlayMode::ParticleEmitterVolume,
            stage_pods: pods,
            stage_bottom: None,
        },
    )
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{
        InteractionState, ParticleEmitMode, build_screen_13_particle_fx_creator, emission_card,
    };
    use crate::storybook::fixtures::{StoryFixtureState, StoryPreset};
    use crate::storybook::xray::audit_layout;
    use crate::taffy_solve::solve_layout;
    use crate::tree::LayoutNode;

    #[test]
    fn screen_13_particle_fx_solves_without_xray_violations()
    -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let mut fix = StoryFixtureState::from_preset(StoryPreset::OscCalibrationWave, &p, &d);
        let root = build_screen_13_particle_fx_creator(&fix, None);
        let solved = solve_layout(&root, &d, 1440, 900)?;
        assert!(audit_layout(&solved, &d).is_clean());

        let base_card = emission_card(&fix, InteractionState::Resting);
        fix.particles.emission.mode = ParticleEmitMode::OneShotBurst;
        let burst_card = emission_card(&fix, InteractionState::Resting);
        assert_ne!(base_card, burst_card);
        fix.particles.emission.rate_per_sec = 30.0;
        let half_rate_card = emission_card(&fix, InteractionState::Resting);
        assert_ne!(burst_card, half_rate_card);
        if let LayoutNode::TonalInspectorCard(c) = half_rate_card {
            assert!(
                matches!(&c.children[0], LayoutNode::SegmentedGroup(g) if g.selected_index == 1)
            );
        }
        Ok(())
    }
}
