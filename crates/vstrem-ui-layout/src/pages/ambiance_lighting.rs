//! Declarative composition for Destination 4 — `Ambiance` (`screen-10-ambiance-cielab-lighting`).

use vstrem_domain::{AmbianceSubView, StudioRoute};
use vstrem_i18n::{AmbianceI18nKey, I18nKey};

use super::ambiance_env::ambiance_subnav;
use crate::molecules::SegmentedItem;
use crate::organisms::{
    CielabPickerVariant, CielabRadialColorPicker, OrbitalDirectionSphere, OrbitalSphereVariant,
    StageOverlayMode,
};
use crate::roles::{IconGlyph, InteractionState, WidgetId};
use crate::templates::StudioViewProps;
use crate::templates::slider_h;
use crate::templates::{ShellPageSpec, StageOverlaySlots, build_shell_layout};
use crate::templates::{exclusive_group, seg_item};
use crate::tree::LayoutNode;

const fn akey(k: AmbianceI18nKey) -> I18nKey {
    I18nKey::Ambiance(k)
}

const LIGHT_SOURCES: &[SegmentedItem] = &[
    seg_item(
        6002,
        akey(AmbianceI18nKey::LightSourceFixedCielab),
        IconGlyph::Light,
    ),
    seg_item(
        6003,
        akey(AmbianceI18nKey::LightSourceAutoScreen),
        IconGlyph::AspectRatio,
    ),
];

fn screen_10_inspector(props: &StudioViewProps, state: InteractionState) -> Vec<LayoutNode> {
    vec![
        exclusive_group(6001, LIGHT_SOURCES, props.lighting_source_index),
        LayoutNode::CielabRadialColorPicker(CielabRadialColorPicker {
            id: WidgetId(6004),
            live_color: props.live_color,
            staged_color: props.staged_color,
            variant: CielabPickerVariant::Full,
            state,
        }),
        slider_h(
            6006,
            akey(AmbianceI18nKey::LightMainKeyStrength),
            props.key_light_strength,
            state,
        ),
        slider_h(
            6007,
            akey(AmbianceI18nKey::LightAmbientFillPower),
            props.ambient_fill_power,
            state,
        ),
    ]
}

/// Declaratively composes `screen-10-ambiance-cielab-lighting` inside `ShellLayout`.
#[must_use]
pub fn build_screen_10_ambiance_cielab_lighting(
    props: &StudioViewProps,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let light_dir_sphere = LayoutNode::OrbitalDirectionSphere(OrbitalDirectionSphere {
        id: WidgetId(6005),
        label: I18nKey::OrbitalSphereRole,
        direction: props.key_light_direction,
        variant: OrbitalSphereVariant::Full,
        icon: Some(IconGlyph::Light),
        rotary_value: None,
        state,
    });
    build_shell_layout(
        props,
        state,
        ShellPageSpec {
            route: StudioRoute::Ambiance(AmbianceSubView::CielabLighting),
            inspector_title: akey(AmbianceI18nKey::TabCielabLighting),
            inspector_children: screen_10_inspector(props, state),
            stage_overlay: StageOverlayMode::CielabLightRay,
            overlays: StageOverlaySlots {
                top_left: Some(ambiance_subnav(AmbianceSubView::CielabLighting, state)),
                top_right: None,
                right_center: Some(light_dir_sphere),
                bottom_center: None,
            },
        },
    )
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::build_screen_10_ambiance_cielab_lighting;
    use crate::taffy_solve::solve_layout;
    use crate::templates::StudioViewProps;

    #[test]
    fn screen_10_couples_cielab_picker_and_light_direction_sphere()
    -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let fix = StudioViewProps::default_with_tokens(&p, &d);
        let solved = solve_layout(
            &build_screen_10_ambiance_cielab_lighting(&fix, None),
            &d,
            1440,
            900,
        )?;
        assert_eq!(solved.surfaces.len(), 1);
        let has_picker = solved.controls.iter().any(|c| c.id.0 == 6004);
        let has_sphere = solved.controls.iter().any(|c| c.id.0 == 6005);
        assert!(has_picker && has_sphere);
        Ok(())
    }
}
