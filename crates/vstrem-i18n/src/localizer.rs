//! Project Fluent localizer (`Plane 1: Fond`) with static cache and typed argument formatting.

use std::collections::BTreeMap;
use std::rc::Rc;

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource, FluentValue};
use unic_langid::LanguageIdentifier;

use crate::keys::I18nKey;

const FR_FTL: &str = include_str!("../../../locales/fr-FR.ftl");
const EN_FTL: &str = include_str!("../../../locales/en-US.ftl");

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
#[derive(Clone)]
pub struct FluentLocalizer {
    locale: UiLocale,
    bundle: Option<Rc<FluentBundle<FluentResource>>>,
    messages: BTreeMap<I18nKey, String>,
}

impl std::fmt::Debug for FluentLocalizer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FluentLocalizer")
            .field("locale", &self.locale)
            .field("messages_count", &self.messages.len())
            .finish_non_exhaustive()
    }
}

impl PartialEq for FluentLocalizer {
    fn eq(&self, other: &Self) -> bool {
        self.locale == other.locale && self.messages == other.messages
    }
}

impl Eq for FluentLocalizer {}

fn build_bundle(locale: UiLocale) -> Option<FluentBundle<FluentResource>> {
    let (lang_str, src) = match locale {
        UiLocale::FrFr => ("fr-FR", FR_FTL),
        UiLocale::EnUs => ("en-US", EN_FTL),
    };
    let langid = lang_str.parse::<LanguageIdentifier>().ok()?;
    let resource = FluentResource::try_new(src.to_owned()).ok()?;
    let mut bundle = FluentBundle::new(vec![langid]);
    bundle.set_use_isolating(false);
    bundle.add_resource(resource).ok()?;
    Some(bundle)
}

fn populate_messages(bundle: &FluentBundle<FluentResource>, out: &mut BTreeMap<I18nKey, String>) {
    for &key in I18nKey::ALL {
        let Some(msg) = bundle.get_message(key.ftl_id()) else {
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
        let bundle = build_bundle(locale).map(Rc::new);
        let mut messages = BTreeMap::new();
        if let Some(ref loaded) = bundle {
            populate_messages(loaded, &mut messages);
        }
        Self {
            locale,
            bundle,
            messages,
        }
    }

    /// Returns the active [`UiLocale`].
    #[must_use]
    pub const fn locale(&self) -> UiLocale {
        self.locale
    }

    /// Resolves a static `key` to its cached localized string, falling back to its Fluent ID.
    #[must_use]
    pub fn get(&self, key: I18nKey) -> &str {
        self.messages
            .get(&key)
            .map_or_else(|| key.ftl_id(), String::as_str)
    }

    /// Formats `key` dynamically with typed [`FluentValue`] arguments.
    #[must_use]
    pub fn format_with_args(&self, key: I18nKey, args: &[(&str, FluentValue<'_>)]) -> String {
        let id = key.ftl_id();
        let Some(bundle) = &self.bundle else {
            return id.to_owned();
        };
        let Some(msg) = bundle.get_message(id) else {
            return id.to_owned();
        };
        let Some(pattern) = msg.value() else {
            return id.to_owned();
        };
        let mut fluent_args = FluentArgs::with_capacity(args.len());
        for (name, val) in args {
            fluent_args.set(*name, val.clone());
        }
        let mut errors = Vec::new();
        bundle
            .format_pattern(pattern, Some(&fluent_args), &mut errors)
            .into_owned()
    }
}

#[cfg(test)]
mod tests {
    use fluent_bundle::FluentValue;

    use super::{FluentLocalizer, UiLocale};
    use crate::keys::{I18nKey, PageI18nKey};

    #[test]
    fn resolves_all_keys_in_french_and_english() {
        let fr = FluentLocalizer::load(UiLocale::FrFr);
        let en = FluentLocalizer::load(UiLocale::EnUs);
        assert_eq!(fr.locale(), UiLocale::FrFr);
        assert_eq!(en.locale(), UiLocale::EnUs);
        assert_eq!(en.get(I18nKey::NavLive), "Live");
        assert_eq!(fr.get(I18nKey::NavLive), "Direct");
        for &key in I18nKey::ALL {
            let id = key.ftl_id();
            assert_ne!(fr.get(key), "");
            assert_ne!(en.get(key), "");
            assert_ne!(fr.get(key), id);
            assert_ne!(en.get(key), id);
        }
    }

    #[test]
    fn implements_debug_clone_and_partial_eq() {
        let fr = FluentLocalizer::load(UiLocale::FrFr);
        let en = FluentLocalizer::load(UiLocale::EnUs);
        let mut altered = fr.clone();
        assert_eq!(fr, altered);
        assert_ne!(fr, en);
        altered.messages.clear();
        assert_ne!(fr, altered);
        let dbg = format!("{fr:?}");
        assert!(dbg.contains("FluentLocalizer"));
        assert!(dbg.contains("FrFr"));
    }

    #[test]
    fn formats_dynamic_fluent_args_without_unicode_isolates() {
        let en = FluentLocalizer::load(UiLocale::EnUs);
        let fr = FluentLocalizer::load(UiLocale::FrFr);
        assert_eq!(
            en.format_with_args(I18nKey::PipLiveFpsBadge, &[("fps", FluentValue::from(60))]),
            "LIVE · 60 FPS"
        );
        assert_eq!(
            fr.format_with_args(I18nKey::PipLiveFpsBadge, &[("fps", FluentValue::from(60))]),
            "DIRECT · 60 IPS"
        );
        assert_eq!(
            en.format_with_args(
                I18nKey::Page(PageI18nKey::BoneOffsetReadout),
                &[
                    ("base", FluentValue::from("Head")),
                    ("delta", FluentValue::from("+0°,-5°,+12°")),
                ],
            ),
            "Head (+0°,-5°,+12°)"
        );
    }
}
