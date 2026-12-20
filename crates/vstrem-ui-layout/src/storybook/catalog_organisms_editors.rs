//! Storybook layout builder for `03 — Organisms` spatial, color & spring curve editors (`Full` + `80x80` twin `Compact/Mini`).

use vstrem_domain::SphericalDirection;
use vstrem_i18n::I18nKey;

use super::fixtures::StoryFixtureState;
use crate::layout_box::{BoxLayout, EdgeInsets};
use crate::organisms::{
    CielabPickerVariant, CielabRadialColorPicker, OrbitalDirectionSphere, OrbitalSphereVariant,
    SpringSpeedCurveEditor,
};
use crate::roles::{IconGlyph, InteractionState, SurfaceRole, WidgetId};
use crate::tree::{LayoutNode, StackDirection, TonalInspectorCard};

fn build_full_editors_card(fixture: &StoryFixtureState, st: InteractionState) -> LayoutNode {
    LayoutNode::TonalInspectorCard(TonalInspectorCard {
        id: WidgetId(3100),
        title: I18nKey::InspectorCardRole,
        compact: false,
        children: vec![
            LayoutNode::OrbitalDirectionSphere(OrbitalDirectionSphere {
                id: WidgetId(3101),
                label: I18nKey::OrbitalSphereRole,
                direction: fixture.orbital_direction,
                variant: OrbitalSphereVariant::Full,
                icon: None,
                rotary_value: None,
                state: st,
            }),
            LayoutNode::CielabRadialColorPicker(CielabRadialColorPicker {
                id: WidgetId(3102),
                live_color: fixture.live_color,
                staged_color: fixture.staged_color,
                variant: CielabPickerVariant::Full,
                state: st,
            }),
            LayoutNode::SpringSpeedCurveEditor(SpringSpeedCurveEditor {
                id: WidgetId(3103),
                label: I18nKey::SpringCurveGraphRole,
                spring: fixture.spring,
                state: st,
            }),
        ],
    })
}

fn build_mini_editors_col(fixture: &StoryFixtureState, st: InteractionState) -> LayoutNode {
    let mini_pod = LayoutNode::Box {
        id: WidgetId(3111),
        direction: StackDirection::Row,
        surface: SurfaceRole::FloatingToolbar,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::symmetric(16.0, 12.0))
            .with_gap(12.0)
            .with_responsive(false),
        children: vec![
            LayoutNode::OrbitalDirectionSphere(OrbitalDirectionSphere {
                id: WidgetId(3112),
                label: I18nKey::OrbitalSphereRole,
                direction: fixture.orbital_direction,
                variant: OrbitalSphereVariant::Mini,
                icon: Some(IconGlyph::Wind),
                rotary_value: Some(fixture.slider_value),
                state: st,
            }),
            LayoutNode::OrbitalDirectionSphere(OrbitalDirectionSphere {
                id: WidgetId(3113),
                label: I18nKey::OrbitalElevationLabel,
                direction: SphericalDirection::new(-0.65, 0.55),
                variant: OrbitalSphereVariant::Mini,
                icon: Some(IconGlyph::Light),
                rotary_value: Some(fixture.live_wave_value),
                state: st,
            }),
            LayoutNode::CielabRadialColorPicker(CielabRadialColorPicker {
                id: WidgetId(3114),
                live_color: fixture.live_color,
                staged_color: fixture.staged_color,
                variant: CielabPickerVariant::Compact,
                state: st,
            }),
        ],
    };
    LayoutNode::Box {
        id: WidgetId(3115),
        direction: StackDirection::Column,
        surface: SurfaceRole::Canvas,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::ZERO)
            .with_gap(16.0)
            .with_responsive(false),
        children: vec![mini_pod],
    }
}

/// Builds the side-by-side `Full` and twin `80x80` (`Compact` / `Mini`) spatial & color editors showcase.
pub fn build_organisms_editors(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let st = forced.unwrap_or(InteractionState::Resting);
    LayoutNode::Container {
        id: WidgetId(3110),
        direction: StackDirection::Row,
        surface: SurfaceRole::Canvas,
        children: vec![
            build_full_editors_card(fixture, st),
            build_mini_editors_col(fixture, st),
        ],
    }
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::build_organisms_editors;
    use crate::storybook::fixtures::{StoryFixtureState, StoryPreset};
    use crate::taffy_solve::solve_layout;
    use crate::tree::LayoutNode;

    #[test]
    fn editors_story_shows_full_and_80x80_twin_variants_side_by_side()
    -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let fix = StoryFixtureState::from_preset(StoryPreset::LiveWithStagedDrafts, &p, &d);
        let root = build_organisms_editors(&fix, None);
        assert!(matches!(&root, LayoutNode::Container { children, .. } if children.len() == 2));
        let solved = solve_layout(&root, &d, 1600, 1000)?;
        for id in [3112_u64, 3113, 3114] {
            let ctrl = solved
                .controls
                .iter()
                .find(|c| c.id.0 == id)
                .ok_or("missing mini twin")?;
            assert!((ctrl.width - 80.0).abs() < 1e-3 && (ctrl.height - 80.0).abs() < 1e-3);
        }
        Ok(())
    }
}
