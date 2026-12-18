//! Responsive box-model primitives (`EdgeInsets`, `ResponsiveBreakpoint`, `BoxLayout`, `SurfaceBounds`).

use serde::{Deserialize, Serialize};
use vstrem_tokens::M3eDimensions;

use super::roles::{SurfaceRole, WidgetId};

/// CSS-style padding or margin insets in logical `dp`.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct EdgeInsets {
    /// Top inset (`dp`).
    pub top: f32,
    /// Right inset (`dp`).
    pub right: f32,
    /// Bottom inset (`dp`).
    pub bottom: f32,
    /// Left inset (`dp`).
    pub left: f32,
}

impl EdgeInsets {
    /// Zero insets on all four sides.
    pub const ZERO: Self = Self {
        top: 0.0,
        right: 0.0,
        bottom: 0.0,
        left: 0.0,
    };

    /// Uniform inset on all four sides.
    #[must_use]
    pub const fn all(value: f32) -> Self {
        Self {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }

    /// Symmetric horizontal and vertical insets.
    #[must_use]
    pub const fn symmetric(horizontal: f32, vertical: f32) -> Self {
        Self {
            top: vertical,
            right: horizontal,
            bottom: vertical,
            left: horizontal,
        }
    }

    /// Scales all four insets by `factor` (e.g. responsive breakpoint multiplier).
    #[must_use]
    pub fn scaled(self, factor: f32) -> Self {
        Self {
            top: self.top * factor,
            right: self.right * factor,
            bottom: self.bottom * factor,
            left: self.left * factor,
        }
    }
}

/// Material Design 3 responsive window size class derived from viewport width.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ResponsiveBreakpoint {
    /// Compact viewport (`< 900 dp`).
    Compact,
    /// Medium viewport (`900..1280 dp`).
    Medium,
    /// Expanded desktop / VR studio viewport (`>= 1280 dp`).
    Expanded,
}

impl ResponsiveBreakpoint {
    /// Classifies a logical viewport width into its M3 responsive breakpoint.
    #[must_use]
    pub const fn from_viewport(width: u32) -> Self {
        if width < 900 {
            Self::Compact
        } else if width < 1280 {
            Self::Medium
        } else {
            Self::Expanded
        }
    }

    /// Dynamic spacing scale multiplier applied to responsive padding, margins, and gaps.
    #[must_use]
    pub const fn spacing_scale(self) -> f32 {
        match self {
            Self::Compact => 0.75,
            Self::Medium => 1.0,
            Self::Expanded => 1.15,
        }
    }
}

/// Declarative box-model layout parameters for composited nested containers.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BoxLayout {
    /// Inner container padding (scaled dynamically when `responsive` is enabled).
    pub padding: EdgeInsets,
    /// Outer container margin (scaled dynamically when `responsive` is enabled).
    pub margin: EdgeInsets,
    /// Optional explicit gap between children (`None` = `M3eDimensions::spacing.friend_group`).
    pub gap: Option<f32>,
    /// Enables multi-line `FlexWrap::Wrap` for responsive chip clouds and card grids.
    pub wrap: bool,
    /// Scales padding, margin, and gap dynamically based on [`ResponsiveBreakpoint`].
    pub responsive: bool,
}

impl Default for BoxLayout {
    fn default() -> Self {
        Self {
            padding: EdgeInsets::all(8.0),
            margin: EdgeInsets::ZERO,
            gap: None,
            wrap: false,
            responsive: true,
        }
    }
}

impl BoxLayout {
    /// Sets inner padding insets.
    #[must_use]
    pub const fn with_padding(mut self, padding: EdgeInsets) -> Self {
        self.padding = padding;
        self
    }

    /// Sets outer margin insets.
    #[must_use]
    pub const fn with_margin(mut self, margin: EdgeInsets) -> Self {
        self.margin = margin;
        self
    }

    /// Sets explicit child gap in `dp`.
    #[must_use]
    pub const fn with_gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }

    /// Enables or disables responsive flex wrapping.
    #[must_use]
    pub const fn with_wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Enables or disables responsive breakpoint scaling for padding, margin, and gap.
    #[must_use]
    pub const fn with_responsive(mut self, responsive: bool) -> Self {
        self.responsive = responsive;
        self
    }

    /// Resolves effective `(padding, margin, gap)` against `dims` and `breakpoint`.
    #[must_use]
    pub fn resolve(
        self,
        dims: &M3eDimensions,
        breakpoint: ResponsiveBreakpoint,
    ) -> ResolvedBoxSpacing {
        let scale = if self.responsive {
            breakpoint.spacing_scale()
        } else {
            1.0
        };
        let base_gap = self.gap.unwrap_or(dims.spacing.friend_group);
        ResolvedBoxSpacing {
            padding: self.padding.scaled(scale),
            margin: self.margin.scaled(scale),
            gap: base_gap * scale,
        }
    }
}

/// Concrete responsive spacing resolved for a single `taffy` container.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedBoxSpacing {
    /// Effective inner padding.
    pub padding: EdgeInsets,
    /// Effective outer margin.
    pub margin: EdgeInsets,
    /// Effective inter-child gap.
    pub gap: f32,
}

/// Computed bounding box for a nested tonal container surface (`NavRail`, `InspectorCard`, etc.).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfaceBounds {
    /// Stable container widget identifier.
    pub id: WidgetId,
    /// Tonal surface elevation role.
    pub surface: SurfaceRole,
    /// Left X coordinate in logical `dp`.
    pub x: f32,
    /// Top Y coordinate in logical `dp`.
    pub y: f32,
    /// Solved container width in logical `dp`.
    pub width: f32,
    /// Solved container height in logical `dp`.
    pub height: f32,
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::M3eDimensions;

    use super::{BoxLayout, EdgeInsets, ResponsiveBreakpoint};

    #[test]
    fn resolves_responsive_padding_margin_and_gap_across_breakpoints()
    -> Result<(), vstrem_tokens::TokenError> {
        let dims = M3eDimensions::embedded()?;
        let layout = BoxLayout::default()
            .with_padding(EdgeInsets::symmetric(16.0, 12.0))
            .with_margin(EdgeInsets::all(8.0))
            .with_gap(16.0)
            .with_wrap(true);
        assert!(layout.wrap);
        let compact = layout.resolve(&dims, ResponsiveBreakpoint::from_viewport(720));
        let medium = layout.resolve(&dims, ResponsiveBreakpoint::from_viewport(1024));
        let expanded = layout.resolve(&dims, ResponsiveBreakpoint::from_viewport(1440));
        assert!(compact.padding.left < medium.padding.left);
        assert!(compact.padding.top < medium.padding.top);
        assert!(compact.padding.right < medium.padding.right);
        assert!(compact.padding.bottom < medium.padding.bottom);
        assert!(medium.padding.left < expanded.padding.left);
        assert_eq!(
            ResponsiveBreakpoint::from_viewport(899),
            ResponsiveBreakpoint::Compact
        );
        assert_eq!(
            ResponsiveBreakpoint::from_viewport(900),
            ResponsiveBreakpoint::Medium
        );
        assert_eq!(
            ResponsiveBreakpoint::from_viewport(1279),
            ResponsiveBreakpoint::Medium
        );
        assert_eq!(
            ResponsiveBreakpoint::from_viewport(1280),
            ResponsiveBreakpoint::Expanded
        );
        assert!((medium.margin.top - 8.0).abs() < 1e-4);
        assert!((expanded.gap - 18.4).abs() < 1e-4);
        Ok(())
    }
}
