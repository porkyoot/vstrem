//! Wayland/Desktop `accesskit_winit` adapter wiring for `vstrem --studio`.

use std::sync::{Arc, Mutex};

use accesskit::{ActionHandler, ActionRequest, ActivationHandler, DeactivationHandler, TreeUpdate};
use accesskit_winit::Adapter as AccessKitAdapter;
use vstrem_i18n::{FluentLocalizer, UiLocale};
use winit::event_loop::ActiveEventLoop;
use winit::window::Window;

use crate::actor::HeadlessActor;
use crate::studio_screen::build_actor_studio_tree;

struct StudioA11yActivation {
    actor: Arc<Mutex<HeadlessActor>>,
    locale: UiLocale,
}

impl ActivationHandler for StudioA11yActivation {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        let guard = self.actor.lock().ok()?;
        let root = build_actor_studio_tree(&guard);
        drop(guard);
        let loc = FluentLocalizer::load(self.locale);
        Some(vstrem_ui_layout::build_accesskit_tree(&root, &|k| {
            loc.get(k).to_owned()
        }))
    }
}

struct StudioA11yAction;

impl ActionHandler for StudioA11yAction {
    fn do_action(&mut self, _request: ActionRequest) {}
}

struct StudioA11yDeactivation;

impl DeactivationHandler for StudioA11yDeactivation {
    fn deactivate_accessibility(&mut self) {}
}

/// Builds a WCAG 2.2 `accesskit::TreeUpdate` for the current Studio route and locale.
#[must_use]
pub fn build_actor_accesskit_update(
    actor: &HeadlessActor,
    localizer: &FluentLocalizer,
) -> TreeUpdate {
    let root = build_actor_studio_tree(actor);
    vstrem_ui_layout::build_accesskit_tree(&root, &|k| localizer.get(k).to_owned())
}

/// Creates a live `accesskit_winit::Adapter` exposing the WCAG 2.2 layout tree for `window`.
#[must_use]
pub fn create_studio_a11y_adapter(
    event_loop: &ActiveEventLoop,
    window: &Window,
    actor: Arc<Mutex<HeadlessActor>>,
    locale: UiLocale,
) -> AccessKitAdapter {
    AccessKitAdapter::with_direct_handlers(
        event_loop,
        window,
        StudioA11yActivation { actor, locale },
        StudioA11yAction,
        StudioA11yDeactivation,
    )
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use accesskit::ActivationHandler;
    use vstrem_i18n::UiLocale;

    use super::StudioA11yActivation;
    use crate::actor::HeadlessActor;

    #[test]
    fn activation_handler_builds_non_empty_wcag_tree() {
        let mut handler = StudioA11yActivation {
            actor: Arc::new(Mutex::new(HeadlessActor::new(None))),
            locale: UiLocale::FrFr,
        };
        let tree = handler.request_initial_tree();
        assert!(tree.is_some_and(|t| !t.nodes.is_empty()));
    }
}
