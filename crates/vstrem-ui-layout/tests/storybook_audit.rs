//! Property-based and headless X-Ray audit tests for `vstrem_ui_layout::storybook`.

use proptest::prelude::*;
use vstrem_tokens::{M3eDimensions, PaletteTokens};
use vstrem_ui_layout::storybook::{
    StoryFixtureState, StoryPreset, StoryRegistry, VerifyConfig, verify_story,
};
use vstrem_ui_layout::{InteractionState, solve_layout};

proptest! {
    #[test]
    fn every_story_passes_56px_xray_audit_for_any_preset_and_wave_phase(
        preset_idx in 0_usize..4,
        phase_rad in -20.0_f32..20.0_f32,
        state_idx in 0_usize..6,
    ) {
        let Ok(palettes) = PaletteTokens::embedded() else {
            prop_assert!(false);
            return Ok(());
        };
        let Ok(dims) = M3eDimensions::embedded() else {
            prop_assert!(false);
            return Ok(());
        };
        let preset = StoryPreset::ALL[preset_idx];
        let forced = match state_idx {
            0 => None,
            1 => Some(InteractionState::Resting),
            2 => Some(InteractionState::Hovered),
            3 => Some(InteractionState::VrFocused),
            4 => Some(InteractionState::Pressed),
            _ => Some(InteractionState::Disabled),
        };
        let fixture = StoryFixtureState::from_preset(preset, &palettes, &dims)
            .with_wave_phase(phase_rad);
        let cfg = VerifyConfig {
            viewport_w: 1440,
            viewport_h: 900,
            forced_state: forced,
        };
        for story in StoryRegistry::all() {
            let Ok(res) = verify_story(story, &fixture, &dims, cfg) else {
                prop_assert!(false);
                return Ok(());
            };
            prop_assert!(res.report.is_clean(), "story {} failed X-Ray: {:?}", story.id, res.report);
            prop_assert!(res.a11y_node_count >= res.report.control_count);
        }
    }
}

#[test]
fn all_stories_solve_deterministically_with_unique_widget_ids()
-> Result<(), Box<dyn std::error::Error>> {
    let palettes = PaletteTokens::embedded()?;
    let dims = M3eDimensions::embedded()?;
    let fixture = StoryFixtureState::from_preset(StoryPreset::CleanIdle, &palettes, &dims);
    for story in StoryRegistry::all() {
        let a = solve_layout(&story.build(&fixture, None), &dims, 1440, 900)?;
        let b = solve_layout(&story.build(&fixture, None), &dims, 1440, 900)?;
        assert_eq!(a, b);
    }
    Ok(())
}
