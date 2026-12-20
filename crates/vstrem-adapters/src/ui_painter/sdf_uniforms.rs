//! Pure extraction of SDF uniform payloads from declarative `LayoutNode` trees.

use vstrem_domain::SphericalDirection;
use vstrem_tokens::{LabColor, SpringSpec};
use vstrem_ui_layout::LayoutNode;
use vstrem_ui_theme::{ResolvedTheme, ThemeColor};

use super::sdf_shaders::{SdfShaderKind, SdfUniforms};

fn find_picker_lab(node: &LayoutNode) -> Option<LabColor> {
    match node {
        LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
            children.iter().find_map(find_picker_lab)
        }
        LayoutNode::TonalInspectorCard(card) => card.children.iter().find_map(find_picker_lab),
        LayoutNode::CielabRadialColorPicker(p) => Some(p.staged_color),
        _ => None,
    }
}

fn find_orbital_direction(node: &LayoutNode) -> Option<SphericalDirection> {
    match node {
        LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
            children.iter().find_map(find_orbital_direction)
        }
        LayoutNode::TonalInspectorCard(card) => {
            card.children.iter().find_map(find_orbital_direction)
        }
        LayoutNode::OrbitalDirectionSphere(o) => Some(o.direction),
        _ => None,
    }
}

fn find_spring_spec(node: &LayoutNode) -> Option<SpringSpec> {
    match node {
        LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
            children.iter().find_map(find_spring_spec)
        }
        LayoutNode::TonalInspectorCard(card) => card.children.iter().find_map(find_spring_spec),
        LayoutNode::SpringSpeedCurveEditor(s) => Some(s.spring),
        _ => None,
    }
}

struct SdfPayload {
    color_a: ThemeColor,
    color_b: ThemeColor,
    params: [f32; 4],
}

impl SdfPayload {
    const fn new(color_a: ThemeColor, color_b: ThemeColor, params: [f32; 4]) -> Self {
        Self {
            color_a,
            color_b,
            params,
        }
    }
}

fn picker_sdf_uniforms(staged: LabColor, theme: &ResolvedTheme) -> SdfUniforms {
    let p = &theme.palette;
    SdfUniforms {
        color_a: ThemeColor::from_lab(p.outline_variant).to_linear_rgba(1.0),
        color_b: ThemeColor::from_lab(p.surface_container_low).to_linear_rgba(1.0),
        accent: ThemeColor::from_lab(p.primary).to_linear_rgba(1.0),
        params: [staged.l(), staged.a(), staged.b(), 1.0],
    }
}

fn orbital_sdf_uniforms(dir: SphericalDirection, theme: &ResolvedTheme) -> SdfUniforms {
    let p = &theme.palette;
    SdfUniforms {
        color_a: ThemeColor::from_lab(p.surface_container_low).to_linear_rgba(1.0),
        color_b: ThemeColor::from_lab(p.surface_container_high).to_linear_rgba(1.0),
        accent: ThemeColor::from_lab(p.primary).to_linear_rgba(1.0),
        params: [dir.azimuth_rad, dir.elevation_rad, 0.0, 2.0],
    }
}

/// Collects per-widget `(WidgetId, SdfUniforms)` entries for all CIELAB pickers and orbital spheres in `root`.
#[must_use]
pub fn collect_widget_sdf_uniforms(
    root: &LayoutNode,
    theme: &ResolvedTheme,
) -> Vec<(vstrem_ui_layout::WidgetId, SdfUniforms)> {
    let mut out = Vec::new();
    collect_widget_uniforms_rec(root, theme, &mut out);
    out
}

fn collect_widget_uniforms_rec(
    node: &LayoutNode,
    theme: &ResolvedTheme,
    out: &mut Vec<(vstrem_ui_layout::WidgetId, SdfUniforms)>,
) {
    match node {
        LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
            for c in children {
                collect_widget_uniforms_rec(c, theme, out);
            }
        }
        LayoutNode::TonalInspectorCard(card) => {
            for c in &card.children {
                collect_widget_uniforms_rec(c, theme, out);
            }
        }
        LayoutNode::CielabRadialColorPicker(p) => {
            out.push((p.id, picker_sdf_uniforms(p.staged_color, theme)));
        }
        LayoutNode::OrbitalDirectionSphere(o) => {
            out.push((o.id, orbital_sdf_uniforms(o.direction, theme)));
        }
        _ => {}
    }
}

/// Builds the [`SdfUniforms`] payload for `kind` from the active layout tree and theme.
#[must_use]
pub fn build_sdf_uniforms(
    kind: SdfShaderKind,
    root: &LayoutNode,
    theme: &ResolvedTheme,
    kind_f32: f32,
) -> SdfUniforms {
    let p = &theme.palette;
    let primary = ThemeColor::from_lab(p.primary);
    let picker_lab = find_picker_lab(root).unwrap_or(p.primary);
    let orbital = find_orbital_direction(root).unwrap_or_default();
    let (stiffness, damping) =
        find_spring_spec(root).map_or((320.0, 0.76), |s| (s.stiffness, s.damping_ratio));

    let payload = match kind {
        SdfShaderKind::CielabRadialPicker => SdfPayload::new(
            ThemeColor::from_lab(p.outline_variant),
            ThemeColor::from_lab(p.surface_container_low),
            [picker_lab.l(), picker_lab.a(), picker_lab.b(), kind_f32],
        ),
        SdfShaderKind::OrbitalDirectionSphere => SdfPayload::new(
            ThemeColor::from_lab(p.surface_container_low),
            ThemeColor::from_lab(p.surface_container_high),
            [orbital.azimuth_rad, orbital.elevation_rad, 0.0, kind_f32],
        ),
        SdfShaderKind::SpringSpeedCurve => SdfPayload::new(
            ThemeColor::from_lab(p.surface),
            ThemeColor::from_lab(p.surface_container_high),
            [stiffness, damping, 0.0, kind_f32],
        ),
        SdfShaderKind::AlphaCheckerboard => SdfPayload::new(
            theme.surfaces.checker_a,
            theme.surfaces.checker_b,
            [16.0, 0.0, 0.0, kind_f32],
        ),
    };
    SdfUniforms {
        color_a: payload.color_a.to_linear_rgba(1.0),
        color_b: payload.color_b.to_linear_rgba(1.0),
        accent: primary.to_linear_rgba(1.0),
        params: payload.params,
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{SphericalDirection, ThemeMode};
    use vstrem_i18n::I18nKey;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};
    use vstrem_ui_layout::{InteractionState, LayoutNode, OrbitalDirectionSphere, WidgetId};
    use vstrem_ui_theme::ResolvedTheme;

    use super::build_sdf_uniforms;
    use crate::ui_painter::sdf_shaders::SdfShaderKind;

    #[test]
    fn extracts_orbital_direction_into_sdf_uniforms() -> Result<(), vstrem_tokens::TokenError> {
        let p = PaletteTokens::embedded()?;
        let d = M3eDimensions::embedded()?;
        let theme = ResolvedTheme::resolve(ThemeMode::SolarizedDark, &p, &d);
        let node = LayoutNode::OrbitalDirectionSphere(OrbitalDirectionSphere {
            id: WidgetId(1),
            label: I18nKey::OrbitalSphereRole,
            direction: SphericalDirection {
                azimuth_rad: 1.25,
                elevation_rad: -0.4,
            },
            variant: vstrem_ui_layout::OrbitalSphereVariant::Full,
            icon: None,
            rotary_value: None,
            state: InteractionState::Resting,
        });
        let u = build_sdf_uniforms(SdfShaderKind::OrbitalDirectionSphere, &node, &theme, 2.0);
        assert!((u.params[0] - 1.25).abs() < 1e-5);
        assert!((u.params[1] - (-0.4)).abs() < 1e-5);
        Ok(())
    }
}
