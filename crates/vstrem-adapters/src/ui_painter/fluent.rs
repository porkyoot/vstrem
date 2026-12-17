//! Project Fluent localizer for `ui_painter` (`Plane 1: Fond`).

use std::collections::BTreeMap;

use fluent_bundle::{FluentBundle, FluentResource};
use unic_langid::LanguageIdentifier;
use vstrem_domain::I18nKey;

const FR_FTL: &str = include_str!("../../../../locales/fr-FR.ftl");
const EN_FTL: &str = include_str!("../../../../locales/en-US.ftl");

/// Supported UI locales backed by `locales/*.ftl`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum UiLocale {
    /// French (`fr-FR`).
    FrFr,
    /// English (`en-US`).
    #[default]
    EnUs,
}

/// Pure Fluent message resolver mapping [`I18nKey`] to localized strings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FluentLocalizer {
    locale: UiLocale,
    messages: BTreeMap<I18nKey, String>,
}

fn populate_messages(bundle: &FluentBundle<FluentResource>, out: &mut BTreeMap<I18nKey, String>) {
    for (key, id) in I18nKey::all_entries() {
        let Some(msg) = bundle.get_message(id) else {
            continue;
        };
        let Some(pattern) = msg.value() else {
            continue;
        };
        let mut errors = Vec::new();
        let value = bundle.format_pattern(pattern, None, &mut errors);
        out.insert(key, value.into_owned());
    }
}

impl FluentLocalizer {
    /// Loads and caches all [`I18nKey`] messages for `locale` from `locales/*.ftl`.
    #[must_use]
    pub fn load(locale: UiLocale) -> Self {
        let (lang_str, src) = match locale {
            UiLocale::FrFr => ("fr-FR", FR_FTL),
            UiLocale::EnUs => ("en-US", EN_FTL),
        };
        let mut messages = BTreeMap::new();
        if let (Ok(langid), Ok(resource)) = (
            lang_str.parse::<LanguageIdentifier>(),
            FluentResource::try_new(src.to_owned()),
        ) {
            let mut bundle = FluentBundle::new(vec![langid]);
            if bundle.add_resource(resource).is_ok() {
                populate_messages(&bundle, &mut messages);
            }
        }
        Self { locale, messages }
    }

    /// Returns the active [`UiLocale`].
    #[must_use]
    pub const fn locale(&self) -> UiLocale {
        self.locale
    }

    /// Resolves `key` to its localized string, falling back to its Fluent ID.
    #[must_use]
    pub fn get(&self, key: I18nKey) -> &str {
        self.messages
            .get(&key)
            .map_or_else(|| key.ftl_id(), String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::I18nKey;

    use super::{FluentLocalizer, UiLocale};

    #[test]
    fn resolves_all_keys_in_french_and_english() {
        let fr = FluentLocalizer::load(UiLocale::FrFr);
        let en = FluentLocalizer::load(UiLocale::EnUs);
        assert_eq!(fr.locale(), UiLocale::FrFr);
        assert_eq!(en.locale(), UiLocale::EnUs);
        for (key, id) in I18nKey::all_entries() {
            assert_ne!(fr.get(key), id);
            assert_ne!(en.get(key), id);
        }
    }
}
