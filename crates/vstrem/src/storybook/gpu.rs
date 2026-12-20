//! `wgpu` surface & `egui-wgpu` rendering helpers for the interactive Storybook window.

use std::sync::Arc;

use vstrem_ui_theme::ResolvedTheme;
use winit::window::Window;

use super::session::StorybookSession;
use super::ui::draw_storybook_ui;
use crate::egui_wgpu_init::{EguiWgpuBundle, init_egui_wgpu_bundle};
use crate::egui_wgpu_present::{PresentFrame, present_egui_frame};

/// Owned `winit` window and `egui-wgpu` bundle for the interactive Storybook viewer.
pub struct StorybookGpu {
    /// Target OS window.
    pub window: Arc<Window>,
    /// Initialized `egui-wgpu` rendering bundle.
    pub bundle: EguiWgpuBundle,
}

/// Initializes the `egui-wgpu` surface and font definitions for `window`.
///
/// # Errors
///
/// Returns an error message if `wgpu` surface/device initialization fails.
pub fn init_storybook_gpu(
    window: Arc<Window>,
    session: &StorybookSession,
) -> Result<StorybookGpu, String> {
    let bundle = init_egui_wgpu_bundle(&window, &session.dims.typography)?;
    Ok(StorybookGpu { window, bundle })
}

/// Renders one interactive Storybook frame onto `gpu`.
pub fn render_storybook_frame(gpu: &mut StorybookGpu, session: &mut StorybookSession) {
    let raw_input = gpu.bundle.egui_winit.take_egui_input(&gpu.window);
    let output = gpu
        .bundle
        .egui_ctx
        .run_ui(raw_input, |ui| draw_storybook_ui(ui, session));
    let theme = ResolvedTheme::resolve(session.theme_mode, &session.palettes, &session.dims);
    let root = session
        .current_story()
        .build(&session.fixture, session.forced_state);
    present_egui_frame(
        &mut gpu.bundle,
        PresentFrame {
            window: &gpu.window,
            root: &root,
            theme: &theme,
            output,
        },
    );
}

#[cfg(test)]
mod tests {
    use vstrem_domain::ThemeMode;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};
    use vstrem_ui_theme::ResolvedTheme;

    use crate::egui_wgpu_present::theme_clear_color;

    #[test]
    fn resolves_storybook_clear_color() -> Result<(), vstrem_tokens::TokenError> {
        let p = PaletteTokens::embedded()?;
        let d = M3eDimensions::embedded()?;
        let dark = theme_clear_color(&ResolvedTheme::resolve(ThemeMode::SolarizedDark, &p, &d));
        assert!(dark.a > 0.9);
        Ok(())
    }
}
