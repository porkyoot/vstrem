//! Plane 1 (`Fond`) Fluent i18n keys for Destination 4 — `Ambiance` (`screen-09`..`11`).

define_i18n_enum! {
    /// Strongly typed Fluent keys for Destination 4 (`Ambiance`, screens `09`..`11`).
    pub enum AmbianceI18nKey {
        /// Stage 3D overlay badge: Wind Airflow Streamlines.
        StageOverlayWindStream => "stage-overlay-wind-stream",
        /// Stage 3D overlay badge: Incoming CIELAB Light Ray Gizmo.
        StageOverlayLightRay => "stage-overlay-light-ray",
        /// Stage 3D overlay badge: `MToon` Rim & Shadow Preview.
        StageOverlayMToonRim => "stage-overlay-mtoon-rim",
        /// Ambiance sub-tab: Wind (`screen-09`).
        TabWind => "ambiance-tab-wind",
        /// Ambiance sub-tab: CIELAB Lighting (`screen-10`).
        TabCielabLighting => "ambiance-tab-cielab-lighting",
        /// Ambiance sub-tab: `MToon` Shader (`screen-11`).
        TabMToonShader => "ambiance-tab-mtoon-shader",
        /// Screen 09: Sandbox notice banner.
        WindSandboxBanner => "wind-sandbox-banner",
        /// Screen 09: Enable Studio Wind switch.
        WindEnableStudio => "wind-enable-studio",
        /// Screen 09: Base Wind Strength slider.
        WindBaseStrength => "wind-base-strength",
        /// Screen 09: Wind Turbulence slider.
        WindTurbulence => "wind-turbulence",
        /// Screen 09: Periodic Wind Gusts switch.
        WindPeriodicGusts => "wind-periodic-gusts",
        /// Screen 09: Gust Peak Intensity slider.
        WindGustPeak => "wind-gust-peak",
        /// Screen 09: Gust Interval slider.
        WindGustInterval => "wind-gust-interval",
        /// Screen 09: Fire Manual Gust Impulse pill.
        WindFireManualGust => "wind-fire-manual-gust",
        /// Screen 10: Fixed CIELAB Color source mode.
        LightSourceFixedCielab => "light-source-fixed-cielab",
        /// Screen 10: Auto Screen Dominant source mode.
        LightSourceAutoScreen => "light-source-auto-screen",
        /// Screen 10: Main Key Light Strength slider.
        LightMainKeyStrength => "light-main-key-strength",
        /// Screen 10: Ambient Fill Power slider.
        LightAmbientFillPower => "light-ambient-fill-power",
        /// Screen 11: Pipeline `MToon 1.0`.
        ShaderPipelineMToon1 => "shader-pipeline-mtoon1",
        /// Screen 11: Pipeline `LilToon` Style.
        ShaderPipelineLilToon => "shader-pipeline-liltoon",
        /// Screen 11: Pipeline Unlit.
        ShaderPipelineUnlit => "shader-pipeline-unlit",
        /// Screen 11: Preset Anime Cel.
        ShaderPresetAnimeCel => "shader-preset-anime-cel",
        /// Screen 11: Preset Soft Pastel.
        ShaderPresetSoftPastel => "shader-preset-soft-pastel",
        /// Screen 11: Preset Back Rim.
        ShaderPresetBackRim => "shader-preset-back-rim",
        /// Screen 11: Preset Night Glow.
        ShaderPresetNightGlow => "shader-preset-night-glow",
        /// Screen 11: Toon Shadows card title.
        ShaderCardToonShadows => "shader-card-toon-shadows",
        /// Screen 11: Shade Toony sharpness slider.
        ShaderShadeToony => "shader-shade-toony",
        /// Screen 11: Shade Shift slider.
        ShaderShadeShift => "shader-shade-shift",
        /// Screen 11: Rim Contour & Fine Tip card title.
        ShaderCardRimTip => "shader-card-rim-tip",
        /// Screen 11: Rim Intensity slider.
        ShaderRimIntensity => "shader-rim-intensity",
        /// Screen 11: Fine Tip Fresnel Power slider.
        ShaderRimFresnel => "shader-rim-fresnel",
        /// Screen 11: Rim Lift slider.
        ShaderRimLift => "shader-rim-lift",
        /// Screen 11: Outline Width slider.
        ShaderOutlineWidth => "shader-outline-width",
        /// Screen 11: HDR Emissive Glow Multiplier slider.
        ShaderEmissiveGlow => "shader-emissive-glow",
        /// Screen 11: Viewport chip Full Render.
        ShaderViewFullRender => "shader-view-full-render",
        /// Screen 11: Viewport chip Isolate Rim.
        ShaderViewIsolateRim => "shader-view-isolate-rim",
        /// Screen 11: Viewport chip Isolate Shadow.
        ShaderViewIsolateShadow => "shader-view-isolate-shadow",
    }
}

#[cfg(test)]
mod tests {
    use super::AmbianceI18nKey;

    #[test]
    fn ambiance_keys_map_to_non_empty_kebab_ids() {
        assert_ne!(AmbianceI18nKey::ALL, []);
        for &key in AmbianceI18nKey::ALL {
            assert_ne!(key.ftl_id(), "");
        }
    }
}
