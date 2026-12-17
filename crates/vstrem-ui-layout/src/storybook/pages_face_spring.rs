//! Declarative composition for Destination 3 — `Face` (`screen-08-face-transitions-spring`).

use vstrem_domain::{FaceSubView, StudioRoute, UnitFloat};
use vstrem_i18n::{FaceI18nKey, I18nKey};

use super::fixtures::StoryFixtureState;
use super::pages_batch_b_helpers::{chip_row_4, exclusive_group, seg_item};
use super::pages_face_tracking::face_subnav;
use super::pages_shell::{ShellPageSpec, build_shell_layout};
use super::pages_widgets::{BtnSpec, dec_btn, slider_h};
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

fn screen_08_inspector(fixture: &StoryFixtureState, state: InteractionState) -> Vec<LayoutNode> {
    let target_chips = chip_row_4(
        5801,
        IconGlyph::Face,
        [
            (5802, fkey(FaceI18nKey::ExprJoy)),
            (5803, fkey(FaceI18nKey::ExprSurprised)),
            (5804, fkey(FaceI18nKey::ExprAngry)),
            (5805, fkey(FaceI18nKey::ExprSmirk)),
        ],
    );
    vec![
        target_chips,
        exclusive_group(5806, BLEND_MODES, fixture.selected_segment),
        slider_h(
            5810,
            fkey(FaceI18nKey::MixerSensitivity),
            fixture.slider_value,
            state,
        ),
        LayoutNode::SpringSpeedCurveEditor(SpringSpeedCurveEditor {
            id: crate::roles::WidgetId(5811),
            label: I18nKey::SpringCurveGraphRole,
            spring: fixture.spring,
            state,
        }),
        slider_h(
            5812,
            fkey(FaceI18nKey::AttackStiffness),
            UnitFloat::clamped(fixture.spring.stiffness / 600.0),
            state,
        ),
        slider_h(
            5813,
            fkey(FaceI18nKey::ReleaseDamping),
            UnitFloat::clamped(fixture.spring.damping_ratio),
            state,
        ),
    ]
}

/// Declaratively composes `screen-08-face-transitions-spring` inside `ShellLayout`.
#[must_use]
pub fn build_screen_08_face_transitions_spring(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let pods = vec![dec_btn(
        BtnSpec {
            id: 5814,
            label: fkey(FaceI18nKey::TestTransitionLoop),
            icon: IconGlyph::Play,
            variant: DecoratorButtonVariant::TertiaryExpressive,
        },
        state,
    )];
    build_shell_layout(
        fixture,
        state,
        ShellPageSpec {
            route: StudioRoute::Face(FaceSubView::TransitionsSpring),
            inspector_title: fkey(FaceI18nKey::TabTransitionsSpring),
            inspector_children: screen_08_inspector(fixture, state),
            top_tabs: Some(face_subnav(FaceSubView::TransitionsSpring, state)),
            stage_overlay: StageOverlayMode::FaceTransitionPreview,
            stage_pods: pods,
            stage_bottom: None,
        },
    )
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::build_screen_08_face_transitions_spring;
    use crate::roles::InteractionState;
    use crate::storybook::fixtures::{StoryFixtureState, StoryPreset};
    use crate::taffy_solve::solve_layout;

    #[test]
    fn screen_08_spring_curve_editor_and_loop_pill_solve() -> Result<(), Box<dyn std::error::Error>>
    {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let fix = StoryFixtureState::from_preset(StoryPreset::WarningOverload, &p, &d);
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
