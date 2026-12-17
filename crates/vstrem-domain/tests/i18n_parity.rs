//! Strict Plane 1 (`Fond`) parity tests between `I18nKey`, `fr-FR.ftl`, and `en-US.ftl`.

use std::collections::BTreeSet;

use fluent_bundle::{FluentBundle, FluentResource};
use unic_langid::LanguageIdentifier;
use vstrem_domain::I18nKey;

const FR_FTL: &str = include_str!("../../../locales/fr-FR.ftl");
const EN_FTL: &str = include_str!("../../../locales/en-US.ftl");

fn parse_bundle(lang: &str, src: &str) -> Result<FluentBundle<FluentResource>, String> {
    let langid: LanguageIdentifier = lang.parse().map_err(|e| format!("langid {lang}: {e:?}"))?;
    let resource = FluentResource::try_new(src.to_owned())
        .map_err(|(_, errs)| format!("ftl parse {lang}: {errs:?}"))?;
    let mut bundle = FluentBundle::new(vec![langid]);
    bundle
        .add_resource(resource)
        .map_err(|errs| format!("ftl add {lang}: {errs:?}"))?;
    Ok(bundle)
}

fn extract_ftl_entries(src: &str) -> Vec<(&str, &str)> {
    src.lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                return None;
            }
            trimmed.split_once('=').map(|(k, v)| (k.trim(), v.trim()))
        })
        .collect()
}

fn has_multiword_all_caps(value: &str) -> bool {
    let words: Vec<&str> = value.split_whitespace().collect();
    let mut consecutive_caps = 0_usize;
    for word in words {
        let letters: String = word.chars().filter(|c| c.is_alphabetic()).collect();
        if letters.len() >= 2 && letters.chars().all(char::is_uppercase) {
            consecutive_caps += 1;
            if consecutive_caps >= 2 {
                return true;
            }
        } else {
            consecutive_caps = 0;
        }
    }
    false
}

#[test]
fn i18n_keys_are_100_percent_symmetric_and_design_compliant() -> Result<(), String> {
    let fr_bundle = parse_bundle("fr-FR", FR_FTL)?;
    let en_bundle = parse_bundle("en-US", EN_FTL)?;

    let fr_entries = extract_ftl_entries(FR_FTL);
    let en_entries = extract_ftl_entries(EN_FTL);

    let fr_keys: BTreeSet<&str> = fr_entries.iter().map(|(k, _)| *k).collect();
    let en_keys: BTreeSet<&str> = en_entries.iter().map(|(k, _)| *k).collect();
    assert_eq!(
        fr_keys, en_keys,
        "fr-FR.ftl and en-US.ftl keys must match 1:1"
    );

    let all_entries = I18nKey::all_entries();
    let enum_keys: BTreeSet<&str> = all_entries.iter().map(|(_, id)| *id).collect();
    assert_eq!(
        enum_keys.len(),
        all_entries.len(),
        "I18nKey::all_entries() must have unique IDs"
    );
    assert_eq!(
        enum_keys, fr_keys,
        "I18nKey::all_entries() must match locales/*.ftl 1:1"
    );

    for (key, id) in all_entries {
        assert_eq!(key.ftl_id(), id);
        assert!(fr_bundle.has_message(id), "missing in fr-FR: {id}");
        assert!(en_bundle.has_message(id), "missing in en-US: {id}");
    }

    for (k, v) in fr_entries.iter().chain(en_entries.iter()) {
        assert!(!v.is_empty(), "empty translation for {k}");
        assert!(
            !v.contains('<') && !v.contains('>'),
            "HTML forbidden in {k}"
        );
        assert!(
            !has_multiword_all_caps(v),
            "multi-word ALL CAPS forbidden by DESIGN.md in {k}: {v}"
        );
    }

    Ok(())
}
