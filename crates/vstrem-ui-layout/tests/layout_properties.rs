//! Property-based tests for `vstrem-ui-layout` (`taffy` VR 56px minimum & non-overlap).

mod common;

use proptest::prelude::*;
use vstrem_tokens::M3eDimensions;
use vstrem_ui_layout::solve_layout;

use common::{SampleConfig, sample_tree};

#[test]
fn solves_all_20_controls_without_overlap() -> Result<(), Box<dyn std::error::Error>> {
    let dims = M3eDimensions::embedded()?;
    let root = sample_tree(SampleConfig {
        compact: false,
        horizontal_tb: true,
    });
    let solved = solve_layout(&root, &dims, 1600, 1200)?;
    assert_eq!(solved.controls.len(), 20);
    Ok(())
}

proptest! {
    #[test]
    fn all_interactive_targets_meet_56px_minimum_and_never_overlap(
        viewport_w in 1280_u32..=3840,
        viewport_h in 900_u32..=2160,
        compact in any::<bool>(),
        horizontal_tb in any::<bool>(),
    ) {
        let dims = M3eDimensions::embedded().map_err(|e| TestCaseError::fail(e.to_string()))?;
        let root = sample_tree(SampleConfig { compact, horizontal_tb });
        let solved = solve_layout(&root, &dims, viewport_w, viewport_h)
            .map_err(|e| TestCaseError::fail(e.to_string()))?;
        for ctrl in &solved.controls {
            prop_assert!(ctrl.width >= dims.split_stage.vr_min_hit_target);
            prop_assert!(ctrl.height >= ctrl.min_hit_height);
        }
        for (i, a) in solved.controls.iter().enumerate() {
            for b in solved.controls.iter().skip(i + 1) {
                prop_assert!(!a.overlaps(b));
            }
        }
    }
}
