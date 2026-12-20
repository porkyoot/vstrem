//! Wayland/Desktop `accesskit_winit` adapter wiring for `vstrem --studio`.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use accesskit::{ActionHandler, ActionRequest, ActivationHandler, DeactivationHandler, TreeUpdate};
use accesskit_winit::Adapter as AccessKitAdapter;
use vstrem_i18n::{FluentLocalizer, I18nKey, UiLocale};

use crate::{
    actor::HeadlessActor, actor_ops::execute_actor_effects,
    studio_a11y_resolve::resolve_a11y_ui_event, studio_events::dispatch_studio_ui_events,
    studio_screen::build_actor_studio_tree,
};

struct StudioA11yActivation {
    actor: Arc<Mutex<HeadlessActor>>,
    messages: BTreeMap<I18nKey, String>,
}

impl ActivationHandler for StudioA11yActivation {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        let guard = self.actor.lock().ok()?;
        let root = build_actor_studio_tree(&guard);
        drop(guard);
        Some(vstrem_ui_layout::build_accesskit_tree(&root, &|k| {
            self.messages
                .get(&k)
                .map_or_else(|| k.ftl_id().to_owned(), Clone::clone)
        }))
    }
}

/// Live `accesskit::ActionHandler` routing AT actions (`Click`, `Increment`, `Decrement`, `SetValue`)
/// directly through [`dispatch_studio_ui_events`] on the shared [`HeadlessActor`].
pub struct StudioA11yAction {
    actor: Arc<Mutex<HeadlessActor>>,
}

impl StudioA11yAction {
    /// Creates an [`ActionHandler`] bound to the shared [`HeadlessActor`].
    #[must_use]
    pub const fn new(actor: Arc<Mutex<HeadlessActor>>) -> Self {
        Self { actor }
    }
}

impl ActionHandler for StudioA11yAction {
    fn do_action(&mut self, request: ActionRequest) {
        if let Ok(mut guard) = self.actor.lock()
            && dispatch_a11y_action(&mut guard, &request)
        {
            tracing::trace!("a11y_action_dispatched");
        }
    }
}

struct StudioA11yDeactivation;

impl DeactivationHandler for StudioA11yDeactivation {
    fn deactivate_accessibility(&mut self) {}
}

fn dispatch_a11y_action(actor: &mut HeadlessActor, request: &ActionRequest) -> bool {
    let root = build_actor_studio_tree(actor);
    let Some(ui_ev) = resolve_a11y_ui_event(&root, request) else {
        return false;
    };
    let batch = [ui_ev];
    let ring = actor.telemetry().0.clone();
    drop(actor.tui.apply_ui_events(&ring, &batch));
    let effects = dispatch_studio_ui_events(&mut actor.store, &batch);
    let mut sync_fx = Vec::new();
    for effect in effects {
        match effect {
            vstrem_domain::AppEffect::LoadVrmFromDisk(path) => actor.async_vrm.spawn_load(path),
            other => sync_fx.push(other),
        }
    }
    if !sync_fx.is_empty()
        && let Err(err) = execute_actor_effects(&mut actor.store, &mut actor.pending_vrm, &sync_fx)
    {
        tracing::warn!(error = %err, "a11y_action_effect_failed");
    }
    true
}

/// Builds a WCAG 2.2 `accesskit::TreeUpdate` for the current Studio route and cached localizer.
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
    event_loop: &winit::event_loop::ActiveEventLoop,
    window: &winit::window::Window,
    actor: Arc<Mutex<HeadlessActor>>,
    locale: UiLocale,
) -> AccessKitAdapter {
    let action_actor = Arc::clone(&actor);
    let loc = FluentLocalizer::load(locale);
    let messages = I18nKey::ALL
        .iter()
        .map(|&k| (k, loc.get(k).to_owned()))
        .collect();
    AccessKitAdapter::with_direct_handlers(
        event_loop,
        window,
        StudioA11yActivation { actor, messages },
        StudioA11yAction::new(action_actor),
        StudioA11yDeactivation,
    )
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use accesskit::ActivationHandler;
    use vstrem_i18n::{FluentLocalizer, UiLocale};

    use super::{HeadlessActor, StudioA11yActivation};

    #[test]
    fn activation_handler_builds_non_empty_wcag_tree() {
        let loc = FluentLocalizer::load(UiLocale::FrFr);
        let messages = super::I18nKey::ALL
            .iter()
            .map(|&k| (k, loc.get(k).to_owned()))
            .collect();
        let mut handler = StudioA11yActivation {
            actor: Arc::new(Mutex::new(HeadlessActor::new(None))),
            messages,
        };
        let tree = handler.request_initial_tree();
        assert!(tree.is_some_and(|t| !t.nodes.is_empty()));
    }
}
