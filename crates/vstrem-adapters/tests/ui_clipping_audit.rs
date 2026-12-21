//! Automated clipping audit verifying painted primitives stay within solved `taffy` `LayoutRect`s.
#![cfg(feature = "egui-painter")]

use egui::{Context, Pos2, Rect, Shape, Vec2};
use vstrem_adapters::ui_painter::{PaintFrame, ViewportTextures, paint_styled_region};
use vstrem_domain::{PipAnchorCorner, SphericalDirection, ThemeMode};
use vstrem_i18n::{FluentLocalizer, I18nKey, UiLocale};
use vstrem_tokens::{M3eDimensions, PaletteTokens};
use vstrem_ui_layout::{
    CielabPickerVariant, CielabRadialColorPicker, IconGlyph, InteractionState, LayoutNode,
    LivePiPMonitorFrame, MediaAspect, OrbitalDirectionSphere, OrbitalSphereVariant,
    RoundedMediaThumbnail, SegmentedGroupKind, SegmentedGroupMolecule, SegmentedItem,
    SegmentedSeparator, SliderKind, SliderMolecule, WidgetId, solve_layout,
};
use vstrem_ui_theme::{ResolvedTheme, StyledTree};

/// Documented external expansion allowance for the `VR Focus Halo` (`3px` offset + `2px` stroke).
const FOCUS_HALO_MARGIN_PX: f32 = 5.0;

fn shape_bounds(shape: &Shape) -> Option<Rect> {
    match shape {
        Shape::Rect(r) => Some(r.rect),
        Shape::Circle(c) => Some(Rect::from_center_size(
            c.center,
            Vec2::splat(c.radius * 2.0),
        )),
        Shape::LineSegment { points, .. } => Some(Rect::from_two_pos(points[0], points[1])),
        Shape::Mesh(m) => {
            let mut min = Pos2::new(f32::INFINITY, f32::INFINITY);
            let mut max = Pos2::new(f32::NEG_INFINITY, f32::NEG_INFINITY);
            for v in &m.vertices {
                min = min.min(v.pos);
                max = max.max(v.pos);
            }
            min.x.is_finite().then(|| Rect::from_min_max(min, max))
        }
        Shape::Path(p) => {
            let mut min = Pos2::new(f32::INFINITY, f32::INFINITY);
            let mut max = Pos2::new(f32::NEG_INFINITY, f32::NEG_INFINITY);
            for pt in &p.points {
                min = min.min(*pt);
                max = max.max(*pt);
            }
            min.x.is_finite().then(|| Rect::from_min_max(min, max))
        }
        Shape::Vec(list) => list.iter().filter_map(shape_bounds).reduce(Rect::union),
        _ => None,
    }
}

fn assert_no_painted_primitive_escapes_layout_rect(
    node: &LayoutNode,
    allow_halo: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let p = PaletteTokens::embedded()?;
    let d = M3eDimensions::embedded()?;
    let solved = solve_layout(node, &d, 1024, 600)?;
    let theme = ResolvedTheme::resolve(ThemeMode::SolarizedDark, &p, &d);
    let styled = StyledTree::from_layout(node, theme, &d);
    let localizer = FluentLocalizer::load(UiLocale::FrFr);
    let ctx = Context::default();
    let ctrl = solved.controls.first().ok_or("missing control")?;
    let allowed = Rect::from_min_size(
        Pos2::new(ctrl.x, ctrl.y),
        Vec2::new(ctrl.width, ctrl.height),
    )
    .expand(if allow_halo {
        FOCUS_HALO_MARGIN_PX
    } else {
        1.5
    });

    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        let frame = PaintFrame {
            root: node,
            solved: &solved,
            styled: &styled,
            localizer: &localizer,
            viewport_textures: ViewportTextures::default(),
            switch_progress: None,
            camd_debug: None,
        };
        let events = paint_styled_region(ui, Pos2::ZERO, &frame);
        assert_eq!(events.len(), 0);
    });
    for clipped in &out.shapes {
        if let Some(b) = shape_bounds(&clipped.shape) {
            assert!(
                b.min.x >= allowed.min.x
                    && b.min.y >= allowed.min.y
                    && b.max.x <= allowed.max.x
                    && b.max.y <= allowed.max.y,
                "primitive escaped LayoutRect: shape={b:?} allowed={allowed:?}"
            );
        }
    }
    out.textures_delta.clear();
    Ok(())
}

fn sample_hairline_chip() -> LayoutNode {
    LayoutNode::SegmentedGroup(SegmentedGroupMolecule {
        id: WidgetId(3),
        role_label: I18nKey::SegmentedGroupRole,
        kind: SegmentedGroupKind::CustomChip(SegmentedSeparator::Hairline),
        items: vec![
            SegmentedItem {
                id: WidgetId(4),
                label: I18nKey::NavLive,
                icon: vstrem_ui_layout::IconGlyph::Camera,
            },
            SegmentedItem {
                id: WidgetId(5),
                label: I18nKey::NavAvatar,
                icon: vstrem_ui_layout::IconGlyph::Avatar,
            },
            SegmentedItem {
                id: WidgetId(6),
                label: I18nKey::NavFace,
                icon: vstrem_ui_layout::IconGlyph::Face,
            },
        ],
        selected_index: 1,
        state: InteractionState::Resting,
    })
}

#[test]
fn painted_atoms_and_organisms_stay_inside_layout_rect() -> Result<(), Box<dyn std::error::Error>> {
    let thumb = LayoutNode::RoundedMediaThumbnail(RoundedMediaThumbnail {
        id: WidgetId(1),
        label: I18nKey::AtomThumbnailRole,
        aspect: MediaAspect::Ratio16x9,
        badge: None,
        state: InteractionState::VrFocused,
    });
    assert_no_painted_primitive_escapes_layout_rect(&thumb, true)?;

    let pip = LayoutNode::LivePiPMonitorFrame(LivePiPMonitorFrame {
        id: WidgetId(7),
        anchor: PipAnchorCorner::BottomRight,
        fps: 120,
        active: true,
    });
    assert_no_painted_primitive_escapes_layout_rect(&pip, false)?;

    let p = PaletteTokens::embedded()?;
    let mini_sphere = LayoutNode::OrbitalDirectionSphere(OrbitalDirectionSphere {
        id: WidgetId(8),
        label: I18nKey::OrbitalSphereRole,
        direction: SphericalDirection::new(0.6, 0.3),
        variant: OrbitalSphereVariant::Mini,
        icon: Some(IconGlyph::Wind),
        rotary_value: Some(vstrem_domain::UnitFloat::clamped(0.75)),
        state: InteractionState::Resting,
    });
    assert_no_painted_primitive_escapes_layout_rect(&mini_sphere, false)?;

    let compact_picker = LayoutNode::CielabRadialColorPicker(CielabRadialColorPicker {
        id: WidgetId(9),
        live_color: p.solarized_dark.primary,
        staged_color: p.solarized_dark.tertiary,
        variant: CielabPickerVariant::Compact,
        state: InteractionState::Resting,
    });
    assert_no_painted_primitive_escapes_layout_rect(&compact_picker, false)?;
    Ok(())
}

#[test]
fn painted_molecules_stay_inside_layout_rect() -> Result<(), Box<dyn std::error::Error>> {
    let slider = LayoutNode::Slider(SliderMolecule::new(
        WidgetId(2),
        I18nKey::SliderValueRole,
        SliderKind::VrStepperHorizontal {
            value: vstrem_domain::UnitFloat::ONE,
        },
    ));
    assert_no_painted_primitive_escapes_layout_rect(&slider, false)?;
    assert_no_painted_primitive_escapes_layout_rect(&sample_hairline_chip(), false)?;
    Ok(())
}
