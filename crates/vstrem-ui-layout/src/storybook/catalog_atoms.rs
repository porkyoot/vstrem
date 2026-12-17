//! Storybook layout builders for Chapters `00 — Foundations`, `01 — Atoms`, and `04 — Pages Sandbox`.

use vstrem_i18n::I18nKey;

use super::fixtures::StoryFixtureState;
use crate::atoms::{
    AnchoredBadge, ComparatorButton, DecoratorButton, IconButton, M3BadgeKind, M3ChipKind,
    MaterialChip, TelemetryBadge, UnambiguousSwitch,
};
use crate::layout_box::{BoxLayout, EdgeInsets};
use crate::roles::{DecoratorButtonVariant, IconGlyph, InteractionState, SurfaceRole, WidgetId};
use crate::tree::{LayoutNode, StackDirection};

struct ButtonSpec {
    id: u64,
    variant: DecoratorButtonVariant,
    icon: IconGlyph,
    default_state: InteractionState,
}

const fn stack(
    id: u64,
    direction: StackDirection,
    surface: SurfaceRole,
    children: Vec<LayoutNode>,
) -> LayoutNode {
    LayoutNode::Container {
        id: WidgetId(id),
        direction,
        surface,
        children,
    }
}

pub fn build_atoms_buttons(
    _fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let specs = [
        ButtonSpec {
            id: 1101,
            variant: DecoratorButtonVariant::PrimaryFilled,
            icon: IconGlyph::Play,
            default_state: InteractionState::Resting,
        },
        ButtonSpec {
            id: 1102,
            variant: DecoratorButtonVariant::SecondaryTonal,
            icon: IconGlyph::Commit,
            default_state: InteractionState::Hovered,
        },
        ButtonSpec {
            id: 1103,
            variant: DecoratorButtonVariant::TertiaryExpressive,
            icon: IconGlyph::Particles,
            default_state: InteractionState::Pressed,
        },
        ButtonSpec {
            id: 1104,
            variant: DecoratorButtonVariant::Outlined,
            icon: IconGlyph::Discard,
            default_state: InteractionState::VrFocused,
        },
    ];
    let children = specs
        .into_iter()
        .map(|s| {
            LayoutNode::DecoratorButton(DecoratorButton {
                id: WidgetId(s.id),
                label: I18nKey::AtomButtonRole,
                icon: s.icon,
                variant: s.variant,
                state: forced.unwrap_or(s.default_state),
            })
        })
        .collect();
    stack(
        1100,
        StackDirection::Row,
        SurfaceRole::InspectorCard,
        children,
    )
}

pub fn build_atoms_controls(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let icon_btn = IconButton {
        id: WidgetId(1201),
        label: I18nKey::ShellVirtualCamera,
        icon: IconGlyph::Camera,
        state,
    };
    let switch = UnambiguousSwitch {
        id: WidgetId(1202),
        label: I18nKey::AtomSwitchRole,
        checked: fixture.switch_checked,
        state,
    };
    let comparator = ComparatorButton {
        id: WidgetId(1203),
        comparator: fixture.threshold_rule.comparator,
        state,
    };
    stack(
        1200,
        StackDirection::Row,
        SurfaceRole::InspectorCard,
        vec![
            LayoutNode::IconButton(icon_btn),
            LayoutNode::UnambiguousSwitch(switch),
            LayoutNode::ComparatorButton(comparator),
        ],
    )
}

fn build_badge_showcase_row(fixture: &StoryFixtureState, state: InteractionState) -> LayoutNode {
    LayoutNode::Box {
        id: WidgetId(1310),
        direction: StackDirection::Row,
        surface: SurfaceRole::InspectorCard,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::symmetric(16.0, 12.0))
            .with_gap(16.0),
        children: vec![
            LayoutNode::AnchoredBadge(AnchoredBadge {
                id: WidgetId(1311),
                icon: IconGlyph::Camera,
                label: I18nKey::NavLive,
                badge: Some(M3BadgeKind::LargeCount("99+".to_owned())),
                selected: true,
                state,
            }),
            LayoutNode::AnchoredBadge(AnchoredBadge {
                id: WidgetId(1312),
                icon: IconGlyph::Face,
                label: I18nKey::NavFace,
                badge: Some(M3BadgeKind::LargeCount("10".to_owned())),
                selected: false,
                state,
            }),
            LayoutNode::AnchoredBadge(AnchoredBadge {
                id: WidgetId(1313),
                icon: IconGlyph::System,
                label: I18nKey::NavSystem,
                badge: Some(M3BadgeKind::SmallDot),
                selected: false,
                state,
            }),
            LayoutNode::TelemetryBadge(TelemetryBadge {
                id: WidgetId(1314),
                label: I18nKey::StatusPipeWireLive,
                value_text: format!("{} FPS", fixture.fps),
                value_template: None,
                active: fixture.shell.virtual_camera_enabled,
            }),
        ],
    }
}

fn build_chip_showcase_row(state: InteractionState) -> LayoutNode {
    LayoutNode::Box {
        id: WidgetId(1320),
        direction: StackDirection::Row,
        surface: SurfaceRole::InspectorCard,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::symmetric(16.0, 12.0))
            .with_gap(12.0),
        children: vec![
            LayoutNode::MaterialChip(MaterialChip {
                id: WidgetId(1321),
                label: I18nKey::NavLive,
                icon: Some(IconGlyph::Camera),
                kind: M3ChipKind::Filter,
                selected: true,
                state,
            }),
            LayoutNode::MaterialChip(MaterialChip {
                id: WidgetId(1322),
                label: I18nKey::NavAmbiance,
                icon: Some(IconGlyph::Ambiance),
                kind: M3ChipKind::Filter,
                selected: false,
                state,
            }),
            LayoutNode::MaterialChip(MaterialChip {
                id: WidgetId(1323),
                label: I18nKey::NavFace,
                icon: Some(IconGlyph::Face),
                kind: M3ChipKind::Input,
                selected: false,
                state,
            }),
            LayoutNode::MaterialChip(MaterialChip {
                id: WidgetId(1324),
                label: I18nKey::NavPropsFx,
                icon: Some(IconGlyph::Particles),
                kind: M3ChipKind::Assist,
                selected: false,
                state,
            }),
        ],
    }
}

pub fn build_atoms_media_badges(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    LayoutNode::Box {
        id: WidgetId(1300),
        direction: StackDirection::Column,
        surface: SurfaceRole::Canvas,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::all(8.0))
            .with_gap(16.0),
        children: vec![
            build_badge_showcase_row(fixture, state),
            build_chip_showcase_row(state),
        ],
    }
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::build_atoms_buttons;
    use crate::roles::InteractionState;
    use crate::storybook::fixtures::{StoryFixtureState, StoryPreset};
    use crate::tree::LayoutNode;

    #[test]
    fn builds_atom_button_variants() -> Result<(), vstrem_tokens::TokenError> {
        let p = PaletteTokens::embedded()?;
        let d = M3eDimensions::embedded()?;
        let fix = StoryFixtureState::from_preset(StoryPreset::CleanIdle, &p, &d);
        let LayoutNode::Container { children, .. } =
            build_atoms_buttons(&fix, Some(InteractionState::Pressed))
        else {
            return Ok(());
        };
        assert_eq!(children.len(), 4);
        Ok(())
    }
}
