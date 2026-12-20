//! Declarative composition for Destination 4 — `Ambiance` (`screen-11-ambiance-mtoon-shader`).

use vstrem_domain::{MToonShaderParams, MToonShaderPreset, ShaderPipelineMode};
use vstrem_i18n::{AmbianceI18nKey, I18nKey};

use super::ambiance_env::ambiance_subnav;
use crate::molecules::SegmentedItem;
use crate::organisms::StageOverlayMode;
use crate::roles::{self as r, IconGlyph, InteractionState, WidgetId};
use crate::templates::{self as t, ShellPageSpec, StageOverlaySlots, StudioViewProps};
use crate::tree::LayoutNode;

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

const fn signed_to_unit(v: vstrem_domain::SignedUnitFloat) -> vstrem_domain::UnitFloat {
    vstrem_domain::UnitFloat::clamped(f32::midpoint(v.get(), 1.0))
}

const fn emissive_to_unit(mult: f32) -> vstrem_domain::UnitFloat {
    vstrem_domain::UnitFloat::clamped(mult / 3.0)
}

fn shader_pipeline_chip(mode: ShaderPipelineMode) -> LayoutNode {
    t::seg_group(
        6101,
        r::SegmentedGroupKind::CustomChip(r::SegmentedSeparator::SplitCut),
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

fn shader_preset_chips(mtoon: MToonShaderParams) -> LayoutNode {
    let chip = |id, key, preset: MToonShaderPreset| {
        let sel = preset.matches_params(mtoon);
        t::filter_chip(id, akey(key), sel.then_some(IconGlyph::Ambiance), sel)
    };
    t::grid_2x2(
        6105,
        [6123, 6124],
        r::SurfaceRole::InspectorCard,
        [
            chip(
                6106,
                AmbianceI18nKey::ShaderPresetAnimeCel,
                MToonShaderPreset::AnimeCel,
            ),
            chip(
                6107,
                AmbianceI18nKey::ShaderPresetSoftPastel,
                MToonShaderPreset::SoftPastel,
            ),
            chip(
                6108,
                AmbianceI18nKey::ShaderPresetBackRim,
                MToonShaderPreset::BackRim,
            ),
            chip(
                6109,
                AmbianceI18nKey::ShaderPresetNightGlow,
                MToonShaderPreset::NightGlow,
            ),
        ],
    )
}

fn sub_card(id: u64, children: Vec<LayoutNode>) -> LayoutNode {
    t::tonal_module_card(id, children)
}

fn toon_shadows_card(mtoon: MToonShaderParams, state: InteractionState) -> LayoutNode {
    sub_card(
        6110,
        vec![
            t::slider_h(
                6111,
                akey(AmbianceI18nKey::ShaderShadeToony),
                mtoon.shade_toony,
                state,
            ),
            t::slider_h(
                6112,
                akey(AmbianceI18nKey::ShaderShadeShift),
                signed_to_unit(mtoon.shade_shift),
                state,
            ),
        ],
    )
}

fn rim_tip_card(mtoon: MToonShaderParams, state: InteractionState) -> LayoutNode {
    sub_card(
        6113,
        vec![
            t::slider_h(
                6114,
                akey(AmbianceI18nKey::ShaderRimIntensity),
                mtoon.rim_intensity,
                state,
            ),
            t::slider_h(
                6115,
                akey(AmbianceI18nKey::ShaderRimFresnel),
                mtoon.rim_fresnel_power,
                state,
            ),
            t::slider_h(
                6116,
                akey(AmbianceI18nKey::ShaderRimLift),
                mtoon.rim_lift,
                state,
            ),
            t::slider_h(
                6117,
                akey(AmbianceI18nKey::ShaderOutlineWidth),
                mtoon.outline_width,
                state,
            ),
        ],
    )
}

fn viewport_isolate_chip(selected_segment: usize) -> LayoutNode {
    t::seg_group(
        6119,
        r::SegmentedGroupKind::CustomChip(r::SegmentedSeparator::Hairline),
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
    props: &StudioViewProps,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let mtoon = props.mtoon;
    let inspector_children = vec![
        shader_pipeline_chip(mtoon.pipeline),
        shader_preset_chips(mtoon),
        toon_shadows_card(mtoon, state),
        rim_tip_card(mtoon, state),
        t::slider_h(
            6118,
            akey(AmbianceI18nKey::ShaderEmissiveGlow),
            emissive_to_unit(mtoon.emissive_multiplier),
            state,
        ),
    ];
    t::build_shell_layout(
        props,
        state,
        ShellPageSpec {
            route: vstrem_domain::StudioRoute::Ambiance(
                vstrem_domain::AmbianceSubView::MToonShader,
            ),
            inspector_title: akey(AmbianceI18nKey::TabMToonShader),
            inspector_children,
            stage_overlay: StageOverlayMode::MToonRimPreview,
            overlays: StageOverlaySlots {
                top_left: Some(ambiance_subnav(
                    vstrem_domain::AmbianceSubView::MToonShader,
                    state,
                )),
                top_right: Some(viewport_isolate_chip(props.shell.shader_debug_view.index())),
                right_center: None,
                bottom_center: None,
            },
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::taffy_solve::solve_layout;

    #[test]
    fn screen_11_binds_mtoon_shader_domain_params_and_solves_cleanly()
    -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(pipeline_index(ShaderPipelineMode::MToon1), 0);
        assert_eq!(pipeline_index(ShaderPipelineMode::LilToonStyle), 1);
        assert_eq!(pipeline_index(ShaderPipelineMode::Unlit), 2);
        let s = |v| vstrem_domain::SignedUnitFloat::clamped(v);
        assert!((signed_to_unit(s(-1.0)).get()).abs() < 1e-5);
        assert!((signed_to_unit(s(0.0)).get() - 0.5).abs() < 1e-5);
        assert!((signed_to_unit(s(1.0)).get() - 1.0).abs() < 1e-5);
        assert!((emissive_to_unit(1.5).get() - 0.5).abs() < 1e-5);

        let p = vstrem_tokens::PaletteTokens::embedded()?;
        let d = vstrem_tokens::M3eDimensions::embedded()?;
        let fix = StudioViewProps::default_with_tokens(&p, &d);
        let root = build_screen_11_ambiance_mtoon_shader(&fix, None);
        let solved = solve_layout(&root, &d, 1440, 900)?;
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
