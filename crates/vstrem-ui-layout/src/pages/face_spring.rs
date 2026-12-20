//! Declarative composition for Destination 3 — `Face` (`screen-08-face-transitions-spring`).

use vstrem_domain::{EmotionPreset, FaceSubView, StudioRoute, UnitFloat};
use vstrem_i18n::{FaceI18nKey, I18nKey};

use super::face_tracking::face_subnav;
use crate::templates::StudioViewProps;
use crate::templates::{BtnSpec, filter_chip, inspector_row, slider_h};
use crate::templates::{StagedRouteMeta, StagedScreenParts, build_staged_screen};
use crate::templates::{exclusive_group, seg_item};
use crate::{
    molecules::SegmentedItem,
    organisms::{SpringSpeedCurveEditor, StageOverlayMode},
    roles::{DecoratorButtonVariant, IconGlyph, InteractionState},
    tree::LayoutNode,
};

const fn fkey(k: FaceI18nKey) -> I18nKey {
    I18nKey::Face(k)
}

const BLEND_MODES: &[SegmentedItem] = &[
    seg_item(5807, fkey(FaceI18nKey::BlendAdditive), IconGlyph::Plus),
    seg_item(
        5808,
        fkey(FaceI18nKey::BlendMultiplicative),
        IconGlyph::Particles,
    ),
    seg_item(5809, fkey(FaceI18nKey::BlendExclusive), IconGlyph::Check),
];

struct EmotionChipSpec {
    id: u64,
    label: I18nKey,
    preset: EmotionPreset,
}

const EMOTION_CHIPS: [EmotionChipSpec; 4] = [
    EmotionChipSpec {
        id: 5802,
        label: fkey(FaceI18nKey::ExprJoy),
        preset: EmotionPreset::Happy,
    },
    EmotionChipSpec {
        id: 5803,
        label: fkey(FaceI18nKey::ExprSurprised),
        preset: EmotionPreset::Surprised,
    },
    EmotionChipSpec {
        id: 5804,
        label: fkey(FaceI18nKey::ExprAngry),
        preset: EmotionPreset::Angry,
    },
    EmotionChipSpec {
        id: 5805,
        label: fkey(FaceI18nKey::ExprSmirk),
        preset: EmotionPreset::Relaxed,
    },
];

fn screen_08_inspector(props: &StudioViewProps, state: InteractionState) -> Vec<LayoutNode> {
    let sel_em = props.tracking.selected_emotion;
    let target_chips = inspector_row(
        5801,
        8.0,
        EMOTION_CHIPS
            .iter()
            .map(|spec| {
                let active = sel_em == spec.preset;
                filter_chip(
                    spec.id,
                    spec.label,
                    active.then_some(IconGlyph::Face),
                    active,
                )
            })
            .collect(),
    );
    vec![
        target_chips,
        exclusive_group(5806, BLEND_MODES, props.tracking.blend_mode.index()),
        slider_h(
            5810,
            fkey(FaceI18nKey::MixerSensitivity),
            props.tracking.mixer_sensitivity,
            state,
        ),
        LayoutNode::SpringSpeedCurveEditor(SpringSpeedCurveEditor {
            id: crate::roles::WidgetId(5811),
            label: I18nKey::SpringCurveGraphRole,
            spring: props.spring,
            state,
        }),
        slider_h(
            5812,
            fkey(FaceI18nKey::AttackStiffness),
            UnitFloat::clamped((props.spring.stiffness - 60.0) / 740.0),
            state,
        ),
        slider_h(
            5813,
            fkey(FaceI18nKey::ReleaseDamping),
            UnitFloat::clamped((props.spring.damping_ratio - 0.2) / 1.6),
            state,
        ),
    ]
}

const SCREEN_08_META: StagedRouteMeta = StagedRouteMeta {
    route: StudioRoute::Face(FaceSubView::TransitionsSpring),
    inspector_title: fkey(FaceI18nKey::TabTransitionsSpring),
    stage_overlay: StageOverlayMode::FaceTransitionPreview,
    bottom_action: Some(BtnSpec {
        id: 5814,
        label: fkey(FaceI18nKey::TestTransitionLoop),
        icon: IconGlyph::Play,
        variant: DecoratorButtonVariant::TertiaryExpressive,
    }),
};

/// Declaratively composes `screen-08-face-transitions-spring` inside `ShellLayout`.
#[must_use]
pub fn build_screen_08_face_transitions_spring(
    props: &StudioViewProps,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let parts = StagedScreenParts {
        subnav: face_subnav(FaceSubView::TransitionsSpring, state),
        inspector: screen_08_inspector(props, state),
    };
    build_staged_screen(props, forced, SCREEN_08_META, parts)
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::build_screen_08_face_transitions_spring;
    use crate::roles::InteractionState;
    use crate::taffy_solve::solve_layout;
    use crate::templates::StudioViewProps;

    #[test]
    fn screen_08_spring_curve_editor_and_loop_pill_solve() -> Result<(), Box<dyn std::error::Error>>
    {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let fix = StudioViewProps::default_with_tokens(&p, &d);
        let solved = solve_layout(
            &build_screen_08_face_transitions_spring(&fix, Some(InteractionState::VrFocused)),
            &d,
            1440,
            900,
        )?;
        let ids: Vec<u64> = solved.controls.iter().map(|c| c.id.0).collect();
        assert!(ids.contains(&5806) && ids.contains(&5811) && ids.contains(&5814));
        Ok(())
    }
}
