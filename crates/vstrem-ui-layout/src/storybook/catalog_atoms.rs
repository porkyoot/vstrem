//! Storybook layout builders for `atoms/decorator-buttons` and `atoms/icon-switch-comparator`.

use vstrem_domain::{ThresholdComparator, UnitFloat};
use vstrem_i18n::I18nKey;

pub use super::catalog_atoms_media::build_atoms_media_badges;
use super::fixtures::StoryFixtureState;
use crate::atoms::{ComparatorButton, DecoratorButton, IconButton, UnambiguousSwitch};
use crate::layout_box::{BoxLayout, EdgeInsets};
use crate::molecules::{SliderKind, SliderMolecule};
use crate::roles::{DecoratorButtonVariant, IconGlyph, InteractionState, SurfaceRole, WidgetId};
use crate::tree::{LayoutNode, StackDirection};

const ALL_STATES: [InteractionState; 5] = [
    InteractionState::Resting,
    InteractionState::Hovered,
    InteractionState::VrFocused,
    InteractionState::Pressed,
    InteractionState::Disabled,
];

struct ButtonRowSpec {
    variant: DecoratorButtonVariant,
    icon: IconGlyph,
    label: I18nKey,
}

const BUTTON_ROW_SPECS: [ButtonRowSpec; 4] = [
    ButtonRowSpec {
        variant: DecoratorButtonVariant::PrimaryFilled,
        icon: IconGlyph::Play,
        label: I18nKey::NavLive,
    },
    ButtonRowSpec {
        variant: DecoratorButtonVariant::SecondaryTonal,
        icon: IconGlyph::Commit,
        label: I18nKey::NavAvatar,
    },
    ButtonRowSpec {
        variant: DecoratorButtonVariant::TertiaryExpressive,
        icon: IconGlyph::Particles,
        label: I18nKey::NavFace,
    },
    ButtonRowSpec {
        variant: DecoratorButtonVariant::Outlined,
        icon: IconGlyph::Discard,
        label: I18nKey::NavSystem,
    },
];

fn build_button_row(
    row_idx: usize,
    spec: &ButtonRowSpec,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let children = ALL_STATES
        .into_iter()
        .enumerate()
        .map(|(col_idx, st)| {
            let id = 1101 + u64::try_from(row_idx * 10 + col_idx).unwrap_or(0);
            LayoutNode::DecoratorButton(DecoratorButton {
                id: WidgetId(id),
                label: spec.label,
                icon: spec.icon,
                variant: spec.variant,
                state: forced.unwrap_or(st),
            })
        })
        .collect();
    LayoutNode::Box {
        id: WidgetId(1150 + u64::try_from(row_idx).unwrap_or(0)),
        direction: StackDirection::Row,
        surface: SurfaceRole::InspectorCard,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::symmetric(12.0, 10.0))
            .with_gap(12.0),
        children,
    }
}

pub fn build_atoms_buttons(
    _fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let rows = BUTTON_ROW_SPECS
        .iter()
        .enumerate()
        .map(|(r, spec)| build_button_row(r, spec, forced))
        .collect();
    LayoutNode::Container {
        id: WidgetId(1100),
        direction: StackDirection::Column,
        surface: SurfaceRole::Canvas,
        children: rows,
    }
}

fn controls_icon_row(fixture: &StoryFixtureState, forced: Option<InteractionState>) -> LayoutNode {
    LayoutNode::Box {
        id: WidgetId(1210),
        direction: StackDirection::Row,
        surface: SurfaceRole::InspectorCard,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::symmetric(14.0, 12.0))
            .with_gap(14.0),
        children: vec![
            LayoutNode::IconButton(IconButton {
                id: WidgetId(1201),
                label: I18nKey::ShellVirtualCamera,
                icon: IconGlyph::Camera,
                state: forced.unwrap_or(InteractionState::Resting),
            }),
            LayoutNode::IconButton(IconButton {
                id: WidgetId(1204),
                label: I18nKey::NavAmbiance,
                icon: IconGlyph::Wind,
                state: forced.unwrap_or(InteractionState::Hovered),
            }),
            LayoutNode::IconButton(IconButton {
                id: WidgetId(1205),
                label: I18nKey::NavFace,
                icon: IconGlyph::Face,
                state: forced.unwrap_or(InteractionState::VrFocused),
            }),
            LayoutNode::IconButton(IconButton {
                id: WidgetId(1206),
                label: I18nKey::NavPropsFx,
                icon: IconGlyph::Particles,
                state: forced.unwrap_or(InteractionState::Pressed),
            }),
            LayoutNode::ComparatorButton(ComparatorButton {
                id: WidgetId(1203),
                comparator: fixture.threshold_rule.comparator,
                state: forced.unwrap_or(InteractionState::Resting),
            }),
            LayoutNode::ComparatorButton(ComparatorButton {
                id: WidgetId(1207),
                comparator: ThresholdComparator::LessOrEqual,
                state: forced.unwrap_or(InteractionState::VrFocused),
            }),
        ],
    }
}

fn controls_switch_row(forced: Option<InteractionState>) -> LayoutNode {
    LayoutNode::Box {
        id: WidgetId(1220),
        direction: StackDirection::Row,
        surface: SurfaceRole::InspectorCard,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::symmetric(14.0, 12.0))
            .with_gap(14.0),
        children: vec![
            LayoutNode::UnambiguousSwitch(UnambiguousSwitch {
                id: WidgetId(1202),
                label: I18nKey::AtomSwitchRole,
                checked: false,
                state: forced.unwrap_or(InteractionState::Resting),
            }),
            LayoutNode::UnambiguousSwitch(UnambiguousSwitch {
                id: WidgetId(1221),
                label: I18nKey::ShellVirtualCamera,
                checked: true,
                state: forced.unwrap_or(InteractionState::VrFocused),
            }),
            LayoutNode::UnambiguousSwitch(UnambiguousSwitch {
                id: WidgetId(1222),
                label: I18nKey::AtomSwitchRole,
                checked: false,
                state: forced.unwrap_or(InteractionState::Disabled),
            }),
        ],
    }
}

fn controls_slider_row(forced: Option<InteractionState>) -> LayoutNode {
    let mut focused_slider = SliderMolecule::new(
        WidgetId(1232),
        I18nKey::SliderValueRole,
        SliderKind::VrStepperHorizontal {
            value: UnitFloat::new(0.35).unwrap_or(UnitFloat::ZERO),
        },
    );
    focused_slider.state = forced.unwrap_or(InteractionState::VrFocused);
    LayoutNode::Box {
        id: WidgetId(1230),
        direction: StackDirection::Row,
        surface: SurfaceRole::InspectorCard,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::symmetric(14.0, 12.0))
            .with_gap(16.0),
        children: vec![
            LayoutNode::Slider(SliderMolecule::new(
                WidgetId(1231),
                I18nKey::SliderValueRole,
                SliderKind::VrStepperHorizontal {
                    value: UnitFloat::new(0.65).unwrap_or(UnitFloat::ZERO),
                },
            )),
            LayoutNode::Slider(focused_slider),
        ],
    }
}

pub fn build_atoms_controls(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    LayoutNode::Box {
        id: WidgetId(1200),
        direction: StackDirection::Column,
        surface: SurfaceRole::Canvas,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::all(8.0))
            .with_gap(14.0),
        children: vec![
            controls_icon_row(fixture, forced),
            controls_switch_row(forced),
            controls_slider_row(forced),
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
