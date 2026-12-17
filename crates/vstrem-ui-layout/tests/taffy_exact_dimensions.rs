//! Exact `taffy` dimension and spacing assertions killing arithmetic/style mutants.

mod common;

use vstrem_domain::I18nKey;
use vstrem_tokens::M3eDimensions;
use vstrem_ui_layout::{LayoutNode, TonalInspectorCard, WidgetId, solve_layout};

use common::{SampleConfig, sample_tree};

struct ExpSize {
    id: u64,
    w: f32,
    h: f32,
}

impl ExpSize {
    const fn new(id: u64, w: f32, h: f32) -> Self {
        Self { id, w, h }
    }
}

fn expected_sizes(dims: &M3eDimensions) -> Vec<ExpSize> {
    let h = dims.split_stage.vr_min_hit_target;
    let tb_h = dims.split_stage.floating_toolbar_height;
    vec![
        ExpSize::new(2, h * 3.5, h),
        ExpSize::new(3, h * 2.0, h),
        ExpSize::new(4, h, h),
        ExpSize::new(5, h * 3.0, h * 2.0),
        ExpSize::new(6, h * 2.0, h * 2.0),
        ExpSize::new(7, h * 4.5, h),
        ExpSize::new(8, h * 4.0, h),
        ExpSize::new(9, h, h * 3.0),
        ExpSize::new(10, h * 3.0, h),
        ExpSize::new(11, h * 4.0, h),
        ExpSize::new(12, h * 1.75 * 3.0, h),
        ExpSize::new(13, h * 2.5, h),
        ExpSize::new(14, h * 5.25, h),
        ExpSize::new(15, dims.split_stage.nav_rail_width, h * 6.0),
        ExpSize::new(16, tb_h * 2.0, tb_h),
        ExpSize::new(17, tb_h, tb_h * 2.0),
        ExpSize::new(18, h * 4.5, h * 2.5),
        ExpSize::new(19, h * 2.5, h * 2.5),
        ExpSize::new(20, h * 4.5, h * 5.5),
        ExpSize::new(21, h * 4.0, h * 3.0),
    ]
}

#[test]
fn solves_exact_dimensions_for_every_primitive_and_gap() -> Result<(), Box<dyn std::error::Error>> {
    let dims = M3eDimensions::embedded()?;
    let h = dims.split_stage.vr_min_hit_target;
    let root = sample_tree(SampleConfig {
        compact: false,
        horizontal_tb: true,
    });
    let solved = solve_layout(&root, &dims, 2400, 4000)?;
    for exp in expected_sizes(&dims) {
        let c = solved
            .controls
            .iter()
            .find(|c| c.id == WidgetId(exp.id))
            .ok_or("missing ctrl")?;
        assert!((c.width - exp.w).abs() < 0.01 && (c.height - exp.h).abs() < 0.01);
    }
    let (c0, c1) = (&solved.controls[0], &solved.controls[1]);
    assert!((c1.y - (c0.y + c0.height + dims.spacing.friend_group)).abs() < 0.01);

    let insp = LayoutNode::TonalInspectorCard(TonalInspectorCard {
        id: WidgetId(50),
        title: I18nKey::InspectorCardRole,
        compact: true,
        children: vec![],
    });
    let insp_s = solve_layout(&insp, &dims, 200, 600)?;
    assert!((insp_s.root_size.0 - dims.split_stage.inspector_width_compact).abs() < 0.01);
    assert!((insp_s.root_size.1 - h).abs() < 0.01);
    Ok(())
}
