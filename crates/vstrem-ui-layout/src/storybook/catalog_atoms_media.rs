//! Storybook layout builder for `atoms/thumbnails-and-badges` (badges, chips, thumbnails).

use vstrem_i18n::I18nKey;

use super::fixtures::StoryFixtureState;
use crate::atoms::{
    AnchoredBadge, M3BadgeKind, M3ChipKind, MaterialChip, RoundedMediaThumbnail, TelemetryBadge,
};
use crate::layout_box::{BoxLayout, EdgeInsets};
use crate::roles::{IconGlyph, InteractionState, MediaAspect, SurfaceRole, WidgetId};
use crate::tree::{LayoutNode, StackDirection};

fn media_row(id: u64, gap: f32, pad_v: f32, children: Vec<LayoutNode>) -> LayoutNode {
    LayoutNode::Box {
        id: WidgetId(id),
        direction: StackDirection::Row,
        surface: SurfaceRole::InspectorCard,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::symmetric(16.0, pad_v))
            .with_gap(gap),
        children,
    }
}

fn build_badge_showcase_row(fixture: &StoryFixtureState, state: InteractionState) -> LayoutNode {
    media_row(
        1310,
        16.0,
        12.0,
        vec![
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
    )
}

fn build_chip_showcase_row(state: InteractionState) -> LayoutNode {
    media_row(
        1320,
        12.0,
        12.0,
        vec![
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
    )
}

fn build_thumbnail_showcase_row(forced: Option<InteractionState>) -> LayoutNode {
    media_row(
        1330,
        16.0,
        14.0,
        vec![
            LayoutNode::RoundedMediaThumbnail(RoundedMediaThumbnail {
                id: WidgetId(1331),
                label: I18nKey::AtomThumbnailRole,
                badge: None,
                aspect: MediaAspect::Square1x1,
                state: forced.unwrap_or(InteractionState::Resting),
            }),
            LayoutNode::RoundedMediaThumbnail(RoundedMediaThumbnail {
                id: WidgetId(1332),
                label: I18nKey::AtomThumbnailRole,
                badge: None,
                aspect: MediaAspect::Square1x1,
                state: forced.unwrap_or(InteractionState::VrFocused),
            }),
            LayoutNode::RoundedMediaThumbnail(RoundedMediaThumbnail {
                id: WidgetId(1333),
                label: I18nKey::AtomThumbnailRole,
                badge: None,
                aspect: MediaAspect::Ratio16x9,
                state: forced.unwrap_or(InteractionState::Resting),
            }),
            LayoutNode::RoundedMediaThumbnail(RoundedMediaThumbnail {
                id: WidgetId(1334),
                label: I18nKey::AtomThumbnailRole,
                badge: None,
                aspect: MediaAspect::Ratio16x9,
                state: forced.unwrap_or(InteractionState::VrFocused),
            }),
        ],
    )
}

pub(super) fn controls_slider_row(forced: Option<InteractionState>) -> LayoutNode {
    let mut focused_slider = crate::molecules::SliderMolecule::new(
        WidgetId(1232),
        I18nKey::SliderValueRole,
        crate::molecules::SliderKind::VrStepperHorizontal {
            value: vstrem_domain::UnitFloat::new(0.35).unwrap_or(vstrem_domain::UnitFloat::ZERO),
        },
    );
    focused_slider.state = forced.unwrap_or(InteractionState::VrFocused);
    LayoutNode::Box {
        id: WidgetId(1230),
        direction: StackDirection::Column,
        surface: SurfaceRole::InspectorCard,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::symmetric(14.0, 12.0))
            .with_gap(16.0),
        children: vec![
            LayoutNode::Slider(crate::molecules::SliderMolecule::new(
                WidgetId(1231),
                I18nKey::SliderValueRole,
                crate::molecules::SliderKind::VrStepperHorizontal {
                    value: vstrem_domain::UnitFloat::new(0.65)
                        .unwrap_or(vstrem_domain::UnitFloat::ZERO),
                },
            )),
            LayoutNode::Slider(focused_slider),
        ],
    }
}

pub fn build_atoms_media_badges(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let badge_row = build_badge_showcase_row(fixture, state);
    let chip_row = build_chip_showcase_row(state);
    let thumb_row = build_thumbnail_showcase_row(forced);
    LayoutNode::Box {
        id: WidgetId(1300),
        direction: StackDirection::Column,
        surface: SurfaceRole::Canvas,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::all(8.0))
            .with_gap(16.0),
        children: vec![badge_row, chip_row, thumb_row],
    }
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::build_atoms_media_badges;
    use crate::storybook::fixtures::{StoryFixtureState, StoryPreset};
    use crate::tree::LayoutNode;

    #[test]
    fn builds_three_media_badge_chip_and_thumbnail_rows() -> Result<(), vstrem_tokens::TokenError> {
        let p = PaletteTokens::embedded()?;
        let d = M3eDimensions::embedded()?;
        let fix = StoryFixtureState::from_preset(StoryPreset::CleanIdle, &p, &d);
        if let LayoutNode::Box { children, .. } = build_atoms_media_badges(&fix, None) {
            assert_eq!(children.len(), 3);
        }
        Ok(())
    }
}
