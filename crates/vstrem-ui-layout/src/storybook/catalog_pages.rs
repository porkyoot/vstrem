//! Foundations & Tokens showcase card for Storybook chapter `00`.

use vstrem_i18n::I18nKey;

use super::fixtures::StoryFixtureState;
use crate::atoms::{RoundedMediaThumbnail, TelemetryBadge};
use crate::roles::{InteractionState, MediaAspect, WidgetId};
use crate::tree::{LayoutNode, TonalInspectorCard};

/// Builds the Foundations & Tokens showcase card.
pub fn build_foundations(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    LayoutNode::TonalInspectorCard(TonalInspectorCard {
        id: WidgetId(1000),
        title: I18nKey::StorybookChapterFoundations,
        compact: true,
        children: vec![
            LayoutNode::TelemetryBadge(TelemetryBadge {
                id: WidgetId(1001),
                label: I18nKey::ShellThemeToggle,
                value_text: format!("L*={:.1}", fixture.live_color.l()),
                value_template: None,
                active: true,
            }),
            LayoutNode::RoundedMediaThumbnail(RoundedMediaThumbnail {
                id: WidgetId(1003),
                label: I18nKey::AtomThumbnailRole,
                aspect: MediaAspect::Ratio16x9,
                badge: Some(I18nKey::ColorPickerSwatchLive),
                state: forced.unwrap_or(InteractionState::Resting),
            }),
        ],
    })
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::build_foundations;
    use crate::storybook::fixtures::{StoryFixtureState, StoryPreset};
    use crate::taffy_solve::solve_layout;

    #[test]
    fn foundations_card_solves_cleanly() -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let fix = StoryFixtureState::from_preset(StoryPreset::CleanIdle, &p, &d);
        let root = build_foundations(&fix, None);
        let solved = solve_layout(&root, &d, 1440, 900)?;
        assert_eq!(solved.controls.len(), 2);
        assert_eq!(solved.surfaces.len(), 1);
        Ok(())
    }
}
