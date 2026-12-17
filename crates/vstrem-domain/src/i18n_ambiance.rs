//! Plane 1 (`Fond`) Fluent i18n keys for Destination 4 — `Ambiance` (`screen-09`..`11`).

use serde::{Deserialize, Serialize};

/// Strongly typed Fluent keys for Destination 4 (`Ambiance`, screens `09`..`11`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AmbianceI18nKey {
    /// Stage 3D overlay badge: Wind Airflow Streamlines.
    StageOverlayWindStream,
    /// Stage 3D overlay badge: Incoming CIELAB Light Ray Gizmo.
    StageOverlayLightRay,
    /// Stage 3D overlay badge: `MToon` Rim & Shadow Preview.
    StageOverlayMToonRim,
    /// Ambiance sub-tab: Wind (`screen-09`).
    TabWind,
    /// Ambiance sub-tab: CIELAB Lighting (`screen-10`).
    TabCielabLighting,
    /// Ambiance sub-tab: `MToon` Shader (`screen-11`).
    TabMToonShader,
    /// Screen 09: Sandbox notice banner.
    WindSandboxBanner,
    /// Screen 09: Enable Studio Wind switch.
    WindEnableStudio,
    /// Screen 09: Base Wind Strength slider.
    WindBaseStrength,
    /// Screen 09: Wind Turbulence slider.
    WindTurbulence,
    /// Screen 09: Periodic Wind Gusts switch.
    WindPeriodicGusts,
    /// Screen 09: Gust Peak Intensity slider.
    WindGustPeak,
    /// Screen 09: Gust Interval slider.
    WindGustInterval,
    /// Screen 09: Fire Manual Gust Impulse pill.
    WindFireManualGust,
    /// Screen 10: Fixed CIELAB Color source mode.
    LightSourceFixedCielab,
    /// Screen 10: Auto Screen Dominant source mode.
    LightSourceAutoScreen,
    /// Screen 10: Main Key Light Strength slider.
    LightMainKeyStrength,
    /// Screen 10: Ambient Fill Power slider.
    LightAmbientFillPower,
    /// Screen 11: Pipeline `MToon 1.0`.
    ShaderPipelineMToon1,
    /// Screen 11: Pipeline `LilToon` Style.
    ShaderPipelineLilToon,
    /// Screen 11: Pipeline Unlit.
    ShaderPipelineUnlit,
    /// Screen 11: Preset Anime Cel.
    ShaderPresetAnimeCel,
    /// Screen 11: Preset Soft Pastel.
    ShaderPresetSoftPastel,
    /// Screen 11: Preset Back Rim.
    ShaderPresetBackRim,
    /// Screen 11: Preset Night Glow.
    ShaderPresetNightGlow,
    /// Screen 11: Toon Shadows card title.
    ShaderCardToonShadows,
    /// Screen 11: Shade Toony sharpness slider.
    ShaderShadeToony,
    /// Screen 11: Shade Shift slider.
    ShaderShadeShift,
    /// Screen 11: Rim Contour & Fine Tip card title.
    ShaderCardRimTip,
    /// Screen 11: Rim Intensity slider.
    ShaderRimIntensity,
    /// Screen 11: Fine Tip Fresnel Power slider.
    ShaderRimFresnel,
    /// Screen 11: Rim Lift slider.
    ShaderRimLift,
    /// Screen 11: Outline Width slider.
    ShaderOutlineWidth,
    /// Screen 11: HDR Emissive Glow Multiplier slider.
    ShaderEmissiveGlow,
    /// Screen 11: Viewport chip Full Render.
    ShaderViewFullRender,
    /// Screen 11: Viewport chip Isolate Rim.
    ShaderViewIsolateRim,
    /// Screen 11: Viewport chip Isolate Shadow.
    ShaderViewIsolateShadow,
}

impl AmbianceI18nKey {
    /// Complete key-to-Fluent-ID table for Destination 4 (`Ambiance`).
    pub const ENTRIES: &[(Self, &str)] = &[
        (Self::StageOverlayWindStream, "stage-overlay-wind-stream"),
        (Self::StageOverlayLightRay, "stage-overlay-light-ray"),
        (Self::StageOverlayMToonRim, "stage-overlay-mtoon-rim"),
        (Self::TabWind, "ambiance-tab-wind"),
        (Self::TabCielabLighting, "ambiance-tab-cielab-lighting"),
        (Self::TabMToonShader, "ambiance-tab-mtoon-shader"),
        (Self::WindSandboxBanner, "wind-sandbox-banner"),
        (Self::WindEnableStudio, "wind-enable-studio"),
        (Self::WindBaseStrength, "wind-base-strength"),
        (Self::WindTurbulence, "wind-turbulence"),
        (Self::WindPeriodicGusts, "wind-periodic-gusts"),
        (Self::WindGustPeak, "wind-gust-peak"),
        (Self::WindGustInterval, "wind-gust-interval"),
        (Self::WindFireManualGust, "wind-fire-manual-gust"),
        (Self::LightSourceFixedCielab, "light-source-fixed-cielab"),
        (Self::LightSourceAutoScreen, "light-source-auto-screen"),
        (Self::LightMainKeyStrength, "light-main-key-strength"),
        (Self::LightAmbientFillPower, "light-ambient-fill-power"),
        (Self::ShaderPipelineMToon1, "shader-pipeline-mtoon1"),
        (Self::ShaderPipelineLilToon, "shader-pipeline-liltoon"),
        (Self::ShaderPipelineUnlit, "shader-pipeline-unlit"),
        (Self::ShaderPresetAnimeCel, "shader-preset-anime-cel"),
        (Self::ShaderPresetSoftPastel, "shader-preset-soft-pastel"),
        (Self::ShaderPresetBackRim, "shader-preset-back-rim"),
        (Self::ShaderPresetNightGlow, "shader-preset-night-glow"),
        (Self::ShaderCardToonShadows, "shader-card-toon-shadows"),
        (Self::ShaderShadeToony, "shader-shade-toony"),
        (Self::ShaderShadeShift, "shader-shade-shift"),
        (Self::ShaderCardRimTip, "shader-card-rim-tip"),
        (Self::ShaderRimIntensity, "shader-rim-intensity"),
        (Self::ShaderRimFresnel, "shader-rim-fresnel"),
        (Self::ShaderRimLift, "shader-rim-lift"),
        (Self::ShaderOutlineWidth, "shader-outline-width"),
        (Self::ShaderEmissiveGlow, "shader-emissive-glow"),
        (Self::ShaderViewFullRender, "shader-view-full-render"),
        (Self::ShaderViewIsolateRim, "shader-view-isolate-rim"),
        (Self::ShaderViewIsolateShadow, "shader-view-isolate-shadow"),
    ];

    /// Returns the canonical Project Fluent message identifier (`kebab-case`).
    #[must_use]
    pub fn ftl_id(self) -> &'static str {
        Self::ENTRIES
            .iter()
            .find_map(|(key, id)| if *key == self { Some(*id) } else { None })
            .unwrap_or("unknown")
    }
}

#[cfg(test)]
mod tests {
    use super::AmbianceI18nKey;

    #[test]
    fn ambiance_keys_map_to_non_empty_kebab_ids() {
        for (key, expected) in AmbianceI18nKey::ENTRIES {
            assert_eq!(key.ftl_id(), *expected);
            assert_ne!(*expected, "");
        }
    }
}
