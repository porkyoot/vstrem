//! Plane 1 (`Fond`) — Strongly typed Project Fluent i18n keys and localizer for `vstrem`.

pub mod keys;
mod localizer;

pub use fluent_bundle::FluentValue;
pub use keys::{AmbianceI18nKey, FaceI18nKey, I18nKey, PageI18nKey, PropsFxI18nKey, SystemI18nKey};
pub use localizer::{FluentLocalizer, UiLocale};
use vstrem_domain::TelemetryEvent;

/// Projects a pure domain [`TelemetryEvent`] onto its Plane 1 [`I18nKey`].
#[must_use]
pub const fn telemetry_key(event: TelemetryEvent) -> I18nKey {
    match event {
        TelemetryEvent::AvatarLoaded => I18nKey::StatusAvatarLoaded,
        TelemetryEvent::AvatarLoadFailed => I18nKey::StatusAvatarLoadFailed,
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::TelemetryEvent;

    use super::{I18nKey, telemetry_key};

    #[test]
    fn projects_all_telemetry_events() {
        assert_eq!(
            telemetry_key(TelemetryEvent::AvatarLoaded),
            I18nKey::StatusAvatarLoaded
        );
        assert_eq!(
            telemetry_key(TelemetryEvent::AvatarLoadFailed),
            I18nKey::StatusAvatarLoadFailed
        );
    }
}
