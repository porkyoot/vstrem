//! Declarative composition for Destination 4 — `Ambiance` (`screen-11-ambiance-mtoon-shader`).

use vstrem_domain::{
    AmbianceSubView, MToonShaderParams, ShaderPipelineMode, SignedUnitFloat, StudioRoute, UnitFloat,
};
use vstrem_i18n::{AmbianceI18nKey, I18nKey};

use super::fixtures::StoryFixtureState;
use super::pages_ambiance_env::ambiance_subnav;
use super::pages_batch_b_helpers::chip_row_4;
use super::pages_shell::{ShellPageSpec, build_shell_layout};
use super::pages_widgets::{seg_group, slider_h};
use crate::molecules::SegmentedItem;
use crate::organisms::StageOverlayMode;
use crate::roles::{IconGlyph, InteractionState, SegmentedGroupKind, SegmentedSeparator, WidgetId};
use crate::tree::{LayoutNode, TonalInspectorCard};

const fn akey(k: AmbianceI18nKey) -> I18nKey {
    I18nKey::Ambiance(k)
}

const fn pipeline_index(mode: ShaderPipelineMode) -> usize {
    match mode {
        ShaderPipelineMode::MToon1 => 0,
        ShaderPipelineMode::LilToonStyle => 1,
        ShaderPipelineMode::Unlit => 2,
    }
}

const fn signed_to_unit(v: SignedUnitFloat) -> UnitFloat {
    UnitFloat::clamped(f32::midpoint(v.get(), 1.0))
}

const fn emissive_to_unit(mult: f32) -> UnitFloat {
    UnitFloat::clamped(mult / 3.0)
}

fn shader_pipeline_chip(mode: ShaderPipelineMode) -> LayoutNode {
    seg_group(
        6101,
        SegmentedGroupKind::CustomChip(SegmentedSeparator::SplitCut),
        vec![
            SegmentedItem {
                id: WidgetId(6102),
                label: akey(AmbianceI18nKey::ShaderPipelineMToon1),
                icon: IconGlyph::Ambiance,
            },
            SegmentedItem {
                id: WidgetId(6103),
                label: akey(AmbianceI18nKey::ShaderPipelineLilToon),
                icon: IconGlyph::Light,
            },
            SegmentedItem {
                id: WidgetId(6104),
                label: akey(AmbianceI18nKey::ShaderPipelineUnlit),
                icon: IconGlyph::ThemeMode,
            },
        ],
        pipeline_index(mode),
    )
}

fn shader_preset_chips() -> LayoutNode {
    chip_row_4(
        6105,
        IconGlyph::Ambiance,
        [
            (6106, akey(AmbianceI18nKey::ShaderPresetAnimeCel)),
            (6107, akey(AmbianceI18nKey::ShaderPresetSoftPastel)),
            (6108, akey(AmbianceI18nKey::ShaderPresetBackRim)),
            (6109, akey(AmbianceI18nKey::ShaderPresetNightGlow)),
        ],
    )
}

fn toon_shadows_card(mtoon: MToonShaderParams, state: InteractionState) -> LayoutNode {
    LayoutNode::TonalInspectorCard(TonalInspectorCard {
        id: WidgetId(6110),
        title: akey(AmbianceI18nKey::ShaderCardToonShadows),
        compact: true,
        children: vec![
            slider_h(
                6111,
                akey(AmbianceI18nKey::ShaderShadeToony),
                mtoon.shade_toony,
                state,
            ),
            slider_h(
                6112,
                akey(AmbianceI18nKey::ShaderShadeShift),
                signed_to_unit(mtoon.shade_shift),
                state,
            ),
        ],
    })
}

fn rim_tip_card(mtoon: MToonShaderParams, state: InteractionState) -> LayoutNode {
    LayoutNode::TonalInspectorCard(TonalInspectorCard {
        id: WidgetId(6113),
        title: akey(AmbianceI18nKey::ShaderCardRimTip),
        compact: true,
        children: vec![
            slider_h(
                6114,
                akey(AmbianceI18nKey::ShaderRimIntensity),
                mtoon.rim_intensity,
                state,
            ),
            slider_h(
                6115,
                akey(AmbianceI18nKey::ShaderRimFresnel),
                mtoon.rim_fresnel_power,
                state,
            ),
            slider_h(
                6116,
                akey(AmbianceI18nKey::ShaderRimLift),
                mtoon.rim_lift,
                state,
            ),
            slider_h(
                6117,
                akey(AmbianceI18nKey::ShaderOutlineWidth),
                mtoon.outline_width,
                state,
            ),
        ],
    })
}

fn viewport_isolate_chip(selected_segment: usize) -> LayoutNode {
    seg_group(
        6119,
        SegmentedGroupKind::CustomChip(SegmentedSeparator::Hairline),
        vec![
            SegmentedItem {
                id: WidgetId(6120),
                label: akey(AmbianceI18nKey::ShaderViewFullRender),
                icon: IconGlyph::Ambiance,
            },
            SegmentedItem {
                id: WidgetId(6121),
                label: akey(AmbianceI18nKey::ShaderViewIsolateRim),
                icon: IconGlyph::Light,
            },
            SegmentedItem {
                id: WidgetId(6122),
                label: akey(AmbianceI18nKey::ShaderViewIsolateShadow),
                icon: IconGlyph::ThemeMode,
            },
        ],
        selected_segment % 3,
    )
}

/// Declaratively composes `screen-11-ambiance-mtoon-shader` bound to `vstrem_domain::shader`.
#[must_use]
pub fn build_screen_11_ambiance_mtoon_shader(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let mtoon = fixture.mtoon;
    let inspector_children = vec![
        shader_pipeline_chip(mtoon.pipeline),
        shader_preset_chips(),
        toon_shadows_card(mtoon, state),
        rim_tip_card(mtoon, state),
        slider_h(
            6118,
            akey(AmbianceI18nKey::ShaderEmissiveGlow),
            emissive_to_unit(mtoon.emissive_multiplier),
            state,
        ),
    ];
    build_shell_layout(
        fixture,
        state,
        ShellPageSpec {
            route: StudioRoute::Ambiance(AmbianceSubView::MToonShader),
            inspector_title: akey(AmbianceI18nKey::TabMToonShader),
            inspector_children,
            top_tabs: Some(ambiance_subnav(AmbianceSubView::MToonShader, state)),
            stage_overlay: StageOverlayMode::MToonRimPreview,
            stage_pods: vec![viewport_isolate_chip(fixture.selected_segment)],
            stage_bottom: None,
        },
    )
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{ShaderPipelineMode, SignedUnitFloat};
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{
        build_screen_11_ambiance_mtoon_shader, emissive_to_unit, pipeline_index, signed_to_unit,
        viewport_isolate_chip,
    };
    use crate::{
        storybook::fixtures::{StoryFixtureState, StoryPreset},
        taffy_solve::solve_layout,
        tree::LayoutNode,
    };

    #[test]
    fn screen_11_binds_mtoon_shader_domain_params_and_solves_cleanly()
    -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(pipeline_index(ShaderPipelineMode::MToon1), 0);
        assert_eq!(pipeline_index(ShaderPipelineMode::LilToonStyle), 1);
        assert_eq!(pipeline_index(ShaderPipelineMode::Unlit), 2);
        assert!((signed_to_unit(SignedUnitFloat::clamped(-1.0)).get() - 0.0).abs() < 1e-5);
        assert!((signed_to_unit(SignedUnitFloat::clamped(0.0)).get() - 0.5).abs() < 1e-5);
        assert!((signed_to_unit(SignedUnitFloat::clamped(1.0)).get() - 1.0).abs() < 1e-5);
        assert!((emissive_to_unit(1.5).get() - 0.5).abs() < 1e-5);

        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let fix = StoryFixtureState::from_preset(StoryPreset::LiveWithStagedDrafts, &p, &d);
        let solved = solve_layout(
            &build_screen_11_ambiance_mtoon_shader(&fix, None),
            &d,
            1440,
            900,
        )?;
        assert!(solved.controls.len() >= 15);
        assert!(solved.controls.iter().any(|c| c.id.0 == 6118));
        assert!(solved.controls.iter().any(|c| c.id.0 == 6119));
        assert!(matches!(
            viewport_isolate_chip(5),
            LayoutNode::SegmentedGroup(g) if g.selected_index == 2
        ));
        Ok(())
    }
}
