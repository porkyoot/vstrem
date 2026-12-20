//! Integration tests verifying `hug-content` sizing thresholds across `vstrem-ui-layout`.

use vstrem_i18n::I18nKey;
use vstrem_tokens::M3eDimensions;
use vstrem_ui_layout::{LayoutNode, WidgetId, solve_layout};

struct HugExp {
    id: u64,
    w: f32,
    h: f32,
}

fn hug_children() -> Vec<LayoutNode> {
    vec![
        LayoutNode::UnambiguousSwitch(vstrem_ui_layout::UnambiguousSwitch {
            id: WidgetId(301),
            label: I18nKey::ShellVirtualCamera,
            checked: true,
            state: vstrem_ui_layout::InteractionState::Resting,
        }),
        LayoutNode::MaterialChip(vstrem_ui_layout::MaterialChip {
            id: WidgetId(302),
            kind: vstrem_ui_layout::M3ChipKind::Assist,
            label: I18nKey::NavLive,
            icon: None,
            selected: false,
            state: vstrem_ui_layout::InteractionState::Resting,
        }),
        LayoutNode::RoundedMediaThumbnail(vstrem_ui_layout::RoundedMediaThumbnail {
            id: WidgetId(303),
            label: I18nKey::StagingCommitToLive,
            aspect: vstrem_ui_layout::MediaAspect::Square1x1,
            badge: None,
            state: vstrem_ui_layout::InteractionState::Resting,
        }),
        LayoutNode::TelemetryBadge(vstrem_ui_layout::TelemetryBadge {
            id: WidgetId(304),
            label: I18nKey::NavLive,
            value_text: "1%".to_owned(),
            value_template: None,
            active: true,
        }),
    ]
}

#[test]
fn solves_hug_content_thresholds() -> Result<(), Box<dyn std::error::Error>> {
    let dims = M3eDimensions::embedded()?;
    let h = dims.split_stage.vr_min_hit_target;
    let hug_tree = LayoutNode::Container {
        id: WidgetId(300),
        direction: vstrem_ui_layout::StackDirection::Row,
        surface: vstrem_ui_layout::SurfaceRole::Canvas,
        children: hug_children(),
    };
    let hug_s = solve_layout(&hug_tree, &dims, 8000, 4000)?;
    for exp in [
        HugExp {
            id: 301,
            w: 227.0,
            h,
        },
        HugExp {
            id: 302,
            w: (h * 1.8).round(),
            h,
        },
        HugExp {
            id: 303,
            w: 186.0,
            h: 186.0,
        },
        HugExp {
            id: 304,
            w: (h * 3.2).round(),
            h,
        },
    ] {
        let c = hug_s
            .controls
            .iter()
            .find(|c| c.id == WidgetId(exp.id))
            .ok_or("missing ctrl")?;
        assert!((c.width - exp.w).abs() < 0.01 && (c.height - exp.h).abs() < 0.01);
    }
    Ok(())
}
