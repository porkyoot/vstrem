//! Mutation-killing coverage for M3 expressive atom and stage viewport node styles.

use vstrem_domain::ThemeMode;
use vstrem_i18n::I18nKey;
use vstrem_tokens::{M3eDimensions, PaletteTokens};
use vstrem_ui_layout::{
    AnchoredBadge, IconGlyph, InteractionState, LayoutNode, M3BadgeKind, M3ChipKind, MaterialChip,
    MaterialIconNode, MaterialShape, MaterialSymbolSpec, ShapeCropDecorator, StackDirection,
    StageOverlayMode, StageViewportSlot, SurfaceRole, WidgetId,
};
use vstrem_ui_theme::{ResolvedTheme, StyledTree, ThemeColor};

fn build_chip_nodes() -> Vec<LayoutNode> {
    vec![
        LayoutNode::MaterialChip(MaterialChip {
            id: WidgetId(101),
            label: I18nKey::NavFace,
            icon: Some(IconGlyph::Face),
            kind: M3ChipKind::Filter,
            selected: true,
            state: InteractionState::Resting,
        }),
        LayoutNode::MaterialChip(MaterialChip {
            id: WidgetId(102),
            label: I18nKey::NavAmbiance,
            icon: None,
            kind: M3ChipKind::Assist,
            selected: false,
            state: InteractionState::Hovered,
        }),
    ]
}

fn build_m3_nodes() -> LayoutNode {
    let mut children = build_chip_nodes();
    children.extend([
        LayoutNode::AnchoredBadge(AnchoredBadge {
            id: WidgetId(103),
            label: I18nKey::AtomBadgeRole,
            icon: IconGlyph::Ambiance,
            badge: Some(M3BadgeKind::LargeCount("3".to_owned())),
            selected: false,
            state: InteractionState::Resting,
        }),
        LayoutNode::ShapeCrop(ShapeCropDecorator {
            id: WidgetId(104),
            label: I18nKey::AtomThumbnailRole,
            shape: MaterialShape::Sunny,
            state: InteractionState::Resting,
        }),
        LayoutNode::MaterialIcon(MaterialIconNode {
            id: WidgetId(105),
            label: I18nKey::AtomButtonRole,
            spec: MaterialSymbolSpec::from_glyph(IconGlyph::Light, false),
            state: InteractionState::Resting,
        }),
        LayoutNode::StageViewportSlot(StageViewportSlot {
            id: WidgetId(106),
            label: I18nKey::NavLive,
            aspect_ratio: 16.0 / 9.0,
            overlay_mode: StageOverlayMode::MToonRimPreview,
        }),
    ]);
    LayoutNode::Container {
        id: WidgetId(100),
        direction: StackDirection::Column,
        surface: SurfaceRole::Canvas,
        children,
    }
}

#[test]
fn styled_tree_resolves_chips_badges_shapes_icons_and_stage_viewport()
-> Result<(), Box<dyn std::error::Error>> {
    let palettes = PaletteTokens::embedded()?;
    let dims = M3eDimensions::embedded()?;
    let theme = ResolvedTheme::resolve(ThemeMode::SolarizedDark, &palettes, &dims);
    let root = build_m3_nodes();
    let styled = StyledTree::from_layout(&root, theme, &dims);
    let p = &palettes.solarized_dark;
    for id in 100_u64..=106 {
        assert!(styled.styles.contains_key(&WidgetId(id)));
    }
    assert_eq!(
        styled.styles[&WidgetId(101)].background,
        ThemeColor::from_lab(p.primary_container)
    );
    assert_eq!(
        styled.styles[&WidgetId(102)].background,
        ThemeColor::from_lab(p.surface_container_highest)
    );
    assert!(
        (styled.styles[&WidgetId(106)].corner_radius_px - dims.radii.corner_pip).abs()
            < f32::EPSILON
    );
    Ok(())
}
