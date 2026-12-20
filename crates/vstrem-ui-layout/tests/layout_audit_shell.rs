//! Strict audit tests for Rule 3 (`ShellOccupationViolation`) and real screen-01 proof.

use std::collections::{BTreeMap, BTreeSet};

use vstrem_domain::RailShellState;
use vstrem_i18n::{FluentLocalizer, I18nKey, UiLocale};
use vstrem_tokens::{M3eDimensions, PaletteTokens};
use vstrem_ui_layout::storybook::{
    ShellOccupationKind, StoryChapter, StoryFixtureState, StoryPreset, StoryRegistry,
    StrictAuditConfig, StrictAuditInput, audit_layout_strict,
};
use vstrem_ui_layout::{
    ControlBounds, InteractionState, KittyCompatibleTuiLogTerminal, LayoutNode, SolvedLayout,
    StackDirection, StageOverlayMode, StageViewportSlot, StudioNavRail, SurfaceRole,
    TuiLogFilterLevel, WidgetId, solve_layout,
};

const fn ctrl(id: u64, r: [f32; 4]) -> ControlBounds {
    ControlBounds {
        id: WidgetId(id),
        x: r[0],
        y: r[1],
        width: r[2],
        height: r[3],
        min_hit_height: 56.0,
        label: I18nKey::AtomButtonRole,
        z_layer: vstrem_ui_layout::ZLayer::Chrome,
    }
}

fn tui_shell_root() -> LayoutNode {
    LayoutNode::Container {
        id: WidgetId(1),
        direction: StackDirection::Row,
        surface: SurfaceRole::Canvas,
        children: vec![
            LayoutNode::StudioNavRail(StudioNavRail {
                id: WidgetId(100),
                shell: RailShellState::default(),
            }),
            LayoutNode::KittyCompatibleTuiLogTerminal(KittyCompatibleTuiLogTerminal {
                id: WidgetId(201),
                label: I18nKey::AtomButtonRole,
                filter_level: TuiLogFilterLevel::All,
                search_query: String::new(),
                header_lines: vec![],
                entries: vec![],
                state: InteractionState::Resting,
            }),
        ],
    }
}

fn stage_shell_root() -> LayoutNode {
    LayoutNode::Container {
        id: WidgetId(1),
        direction: StackDirection::Row,
        surface: SurfaceRole::Canvas,
        children: vec![
            LayoutNode::StudioNavRail(StudioNavRail {
                id: WidgetId(100),
                shell: RailShellState::default(),
            }),
            LayoutNode::StageViewportSlot(StageViewportSlot {
                id: WidgetId(200),
                label: I18nKey::AtomButtonRole,
                aspect_ratio: 16.0 / 9.0,
                overlay_mode: StageOverlayMode::DirectOnAir,
            }),
        ],
    }
}

#[test]
fn detects_stage_shell_occupation_violations() -> Result<(), vstrem_tokens::TokenError> {
    let dims = M3eDimensions::embedded()?;
    let stage_root = stage_shell_root();
    let bad = SolvedLayout {
        root_size: (1600.0, 1000.0),
        controls: vec![
            ctrl(100, [0.0, 0.0, 88.0, 940.0]),
            ctrl(200, [100.0, 0.0, 950.0, 890.0]),
        ],
        surfaces: vec![],
        anatomy: BTreeMap::new(),
    };
    let bad_rep = audit_layout_strict(
        &StrictAuditInput {
            root: &stage_root,
            solved: &bad,
            dims: &dims,
            config: StrictAuditConfig::STANDARD_1600X1000,
        },
        &|_| "OK".to_owned(),
    );
    let kinds: BTreeSet<ShellOccupationKind> = bad_rep
        .shell_occupation_violations
        .iter()
        .map(|v| v.kind)
        .collect();
    assert_eq!(
        kinds,
        BTreeSet::from([
            ShellOccupationKind::NavRailHeight,
            ShellOccupationKind::StageWidth,
            ShellOccupationKind::StageHeight,
        ])
    );
    Ok(())
}

#[test]
fn accepts_exact_tui_shell_occupation_boundaries() -> Result<(), vstrem_tokens::TokenError> {
    let dims = M3eDimensions::embedded()?;
    let tui_root = tui_shell_root();
    let good = SolvedLayout {
        root_size: (1600.0, 1000.0),
        controls: vec![
            ctrl(100, [0.0, 0.0, 88.0, 1000.0_f32.mul_add(0.95, -0.01)]),
            ctrl(
                201,
                [
                    420.0,
                    20.0,
                    1600.0_f32.mul_add(0.60, -0.01),
                    1000.0_f32.mul_add(0.90, -0.01),
                ],
            ),
        ],
        surfaces: vec![],
        anatomy: BTreeMap::new(),
    };
    let good_rep = audit_layout_strict(
        &StrictAuditInput {
            root: &tui_root,
            solved: &good,
            dims: &dims,
            config: StrictAuditConfig::STANDARD_1600X1000,
        },
        &|_| "OK".to_owned(),
    );
    assert_eq!(good_rep.shell_occupation_violations.len(), 0);
    assert!(good_rep.is_strict_clean());
    Ok(())
}

#[test]
fn rejects_undersized_tui_terminal() -> Result<(), vstrem_tokens::TokenError> {
    let dims = M3eDimensions::embedded()?;
    let tui_root = tui_shell_root();
    let bad_tui = SolvedLayout {
        root_size: (1600.0, 1000.0),
        controls: vec![
            ctrl(100, [0.0, 0.0, 88.0, 960.0]),
            ctrl(201, [420.0, 20.0, 500.0, 400.0]),
        ],
        surfaces: vec![],
        anatomy: BTreeMap::new(),
    };
    let bad_tui_rep = audit_layout_strict(
        &StrictAuditInput {
            root: &tui_root,
            solved: &bad_tui,
            dims: &dims,
            config: StrictAuditConfig::STANDARD_1600X1000,
        },
        &|_| "OK".to_owned(),
    );
    assert_eq!(bad_tui_rep.shell_occupation_violations.len(), 2);
    Ok(())
}

struct AuditSize {
    w: u32,
    h: u32,
    cfg: StrictAuditConfig,
}

fn check_page_for_locale(
    story_id: &'static str,
    input: &StrictAuditInput<'_>,
    size: &AuditSize,
    loc: &FluentLocalizer,
) {
    let rep = audit_layout_strict(input, &|k| loc.get(k).to_owned());
    assert!(
        rep.is_strict_clean(),
        "story {story_id} ({}x{}, {:?}) failed strict audit: {rep:#?}",
        size.w,
        size.h,
        loc.locale(),
    );
}

#[test]
fn all_14_pages_pass_strict_audit_fr_and_en() -> Result<(), Box<dyn std::error::Error>> {
    let palettes = PaletteTokens::embedded()?;
    let dims = M3eDimensions::embedded()?;
    let fixture =
        StoryFixtureState::from_preset(StoryPreset::LiveWithStagedDrafts, &palettes, &dims);
    let fr = FluentLocalizer::load(UiLocale::FrFr);
    let en = FluentLocalizer::load(UiLocale::EnUs);
    let sizes = [
        AuditSize {
            w: 1600,
            h: 1000,
            cfg: StrictAuditConfig::STANDARD_1600X1000,
        },
        AuditSize {
            w: 1440,
            h: 900,
            cfg: StrictAuditConfig {
                window_width: 1440.0,
                window_height: 900.0,
            },
        },
    ];
    let pages: Vec<_> = StoryRegistry::all()
        .iter()
        .filter(|s| s.chapter == StoryChapter::PagesSandbox)
        .collect();
    assert_eq!(pages.len(), 14);
    for story in pages {
        let root = story.build(&fixture, None);
        for size in &sizes {
            let solved = solve_layout(&root, &dims, size.w, size.h)?;
            let input = StrictAuditInput {
                root: &root,
                solved: &solved,
                dims: &dims,
                config: size.cfg,
            };
            check_page_for_locale(story.id, &input, size, &fr);
            check_page_for_locale(story.id, &input, size, &en);
        }
    }
    Ok(())
}
