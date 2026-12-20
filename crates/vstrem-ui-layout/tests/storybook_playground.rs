//! Integration tests for Storybook playground click dispatch and layout projection.

use vstrem_domain::{NavDestination, SphericalDirection, ThresholdComparator};
use vstrem_i18n::I18nKey;
use vstrem_tokens::{LabColor, M3eDimensions, PaletteTokens};
use vstrem_ui_layout::storybook::{
    InteractionMode, PlaygroundEvent, StoryPreset, StoryRegistry, StorybookPlaygroundState,
    project_playground_layout, reduce_storybook,
};
use vstrem_ui_layout::{InteractionState, LayoutNode, M3BadgeKind, WidgetId};

fn find_by_id(node: &LayoutNode, target: u64) -> Option<&LayoutNode> {
    match node {
        LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
            children.iter().find_map(|c| find_by_id(c, target))
        }
        LayoutNode::TonalInspectorCard(c) => {
            c.children.iter().find_map(|ch| find_by_id(ch, target))
        }
        LayoutNode::IconButton(b) if b.id.0 == target => Some(node),
        LayoutNode::AnchoredBadge(b) if b.id.0 == target => Some(node),
        LayoutNode::ExpressionDetectEditTile(t) if t.id.0 == target => Some(node),
        LayoutNode::OrbitalDirectionSphere(o) if o.id.0 == target => Some(node),
        _ => None,
    }
}

struct CmpCase {
    id: u64,
    key: I18nKey,
    expected: ThresholdComparator,
}

#[test]
fn clicks_toggle_switches_comparators_badges_and_segments() -> Result<(), vstrem_tokens::TokenError>
{
    let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
    let mut s = StorybookPlaygroundState::from_preset(StoryPreset::CleanIdle, &p, &d);

    let initial_checked = s.fixture.switch_checked;
    s = reduce_storybook(
        &s,
        PlaygroundEvent::Clicked(WidgetId(1221), I18nKey::AtomSwitchRole),
        0.0,
    );
    assert_eq!(s.switch_states.get(&WidgetId(1221)), Some(&false));
    assert_eq!(s.fixture.switch_checked, initial_checked);

    for case in [
        CmpCase {
            id: 1203,
            key: I18nKey::AtomButtonRole,
            expected: ThresholdComparator::LessOrEqual,
        },
        CmpCase {
            id: 2004,
            key: I18nKey::ComparatorGreaterEqual,
            expected: ThresholdComparator::GreaterOrEqual,
        },
        CmpCase {
            id: 2004,
            key: I18nKey::ComparatorLessEqual,
            expected: ThresholdComparator::LessOrEqual,
        },
    ] {
        s = reduce_storybook(
            &s,
            PlaygroundEvent::Clicked(WidgetId(case.id), case.key),
            0.0,
        );
        assert_eq!(s.fixture.threshold_rule.comparator, case.expected);
    }

    s = reduce_storybook(
        &s,
        PlaygroundEvent::Clicked(WidgetId(1311), I18nKey::NavLive),
        0.0,
    );
    assert_eq!(s.chip_selected.get(&WidgetId(1311)), Some(&false));
    s = reduce_storybook(
        &s,
        PlaygroundEvent::Clicked(WidgetId(2112), I18nKey::NavAvatar),
        0.0,
    );
    assert_eq!(s.fixture.selected_segment, 1);
    Ok(())
}

#[test]
fn clicks_handle_staging_bar_and_all_six_shell_routes() -> Result<(), vstrem_tokens::TokenError> {
    let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
    let mut s = StorybookPlaygroundState::from_preset(StoryPreset::CleanIdle, &p, &d);

    s.fixture.staged_color = LabColor::new(70.0, 20.0, -10.0)?;
    s = reduce_storybook(
        &s,
        PlaygroundEvent::Clicked(WidgetId(2205), I18nKey::StagingDiscardDraft),
        0.0,
    );
    assert_ne!(s.fixture.live_color, s.fixture.staged_color);
    s = reduce_storybook(
        &s,
        PlaygroundEvent::Clicked(WidgetId(2205), I18nKey::StagingCommitToLive),
        0.0,
    );
    assert_eq!(s.fixture.live_color, s.fixture.staged_color);

    for (key, dest) in [
        (I18nKey::NavAvatar, NavDestination::Avatar),
        (I18nKey::NavFace, NavDestination::Face),
        (I18nKey::NavAmbiance, NavDestination::Ambiance),
        (I18nKey::NavPropsFx, NavDestination::PropsFx),
        (I18nKey::NavSystem, NavDestination::System),
        (I18nKey::NavLive, NavDestination::Live),
    ] {
        s = reduce_storybook(&s, PlaygroundEvent::Clicked(WidgetId(3001), key), 0.0);
        assert_eq!(s.fixture.shell.route.destination(), dest);
    }
    let cam = s.fixture.shell.virtual_camera_enabled;
    s = reduce_storybook(
        &s,
        PlaygroundEvent::Clicked(WidgetId(3001), I18nKey::ShellVirtualCamera),
        0.0,
    );
    assert_ne!(s.fixture.shell.virtual_camera_enabled, cam);
    Ok(())
}

#[test]
fn projection_updates_hover_press_and_badges() -> Result<(), Box<dyn std::error::Error>> {
    let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
    let mut s = StorybookPlaygroundState::from_preset(StoryPreset::CleanIdle, &p, &d);
    s = reduce_storybook(&s, PlaygroundEvent::HoverChanged(Some(WidgetId(1201))), 0.0);
    s = reduce_storybook(&s, PlaygroundEvent::PointerDown(WidgetId(1204)), 0.0);

    let controls = StoryRegistry::find("atoms/icon-switch-comparator").ok_or("missing")?;
    let built = controls.build(&s.fixture, None);
    let proj = project_playground_layout(built.clone(), &s);
    assert!(matches!(
        find_by_id(&proj, 1201),
        Some(LayoutNode::IconButton(b)) if b.state == InteractionState::VrFocused
    ));
    assert!(matches!(
        find_by_id(&proj, 1204),
        Some(LayoutNode::IconButton(b)) if b.state == InteractionState::Pressed
    ));

    let media = StoryRegistry::find("atoms/thumbnails-and-badges").ok_or("missing")?;
    let m1 = project_playground_layout(media.build(&s.fixture, None), &s);
    assert!(matches!(
        find_by_id(&m1, 1312),
        Some(LayoutNode::AnchoredBadge(b)) if b.badge == Some(M3BadgeKind::LargeCount("10".to_owned()))
    ));
    s.badge_count = 0;
    let m2 = project_playground_layout(media.build(&s.fixture, None), &s);
    assert!(matches!(
        find_by_id(&m2, 1312),
        Some(LayoutNode::AnchoredBadge(b)) if b.badge.is_none()
    ));
    s.mode = InteractionMode::ForcedState(InteractionState::Disabled);
    assert_eq!(project_playground_layout(built.clone(), &s), built);
    Ok(())
}

#[test]
fn projection_updates_expression_tiles_and_secondary_orbital()
-> Result<(), Box<dyn std::error::Error>> {
    let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
    let mut s = StorybookPlaygroundState::from_preset(StoryPreset::CleanIdle, &p, &d);

    let staging = StoryRegistry::find("molecules/expression-and-staging").ok_or("missing")?;
    s.fixture.live_detected = false;
    let st = project_playground_layout(staging.build(&s.fixture, None), &s);
    assert!(matches!(
        find_by_id(&st, 2203),
        Some(LayoutNode::ExpressionDetectEditTile(t)) if t.is_edit_target && !t.live_detected
    ));
    assert!(matches!(
        find_by_id(&st, 2202),
        Some(LayoutNode::ExpressionDetectEditTile(t)) if !t.live_detected && !t.is_edit_target
    ));
    assert!(matches!(
        find_by_id(&st, 2204),
        Some(LayoutNode::ExpressionDetectEditTile(t)) if !t.live_detected
    ));

    let editors = StoryRegistry::find("organisms/spatial-and-color").ok_or("missing")?;
    s.secondary_orbital = SphericalDirection::new(1.2, -0.4);
    let ed = project_playground_layout(editors.build(&s.fixture, None), &s);
    assert!(matches!(
        find_by_id(&ed, 3113),
        Some(LayoutNode::OrbitalDirectionSphere(o)) if (o.direction.azimuth_rad - 1.2).abs() < 1e-4
    ));
    assert!(matches!(
        find_by_id(&ed, 3101),
        Some(LayoutNode::OrbitalDirectionSphere(o)) if (o.direction.azimuth_rad - s.fixture.orbital_direction.azimuth_rad).abs() < 1e-4
    ));
    Ok(())
}
