//! Pure intrinsic `hug-content` text width estimation across `fr-FR` and `en-US` locales.

use std::cell::RefCell;

use vstrem_i18n::{FluentLocalizer, I18nKey, UiLocale};

const CHAR_WIDTH_RATIO: f32 = 0.58;

thread_local! {
    static LOCALES: RefCell<(FluentLocalizer, FluentLocalizer)> = RefCell::new((
        FluentLocalizer::load(UiLocale::FrFr),
        FluentLocalizer::load(UiLocale::EnUs),
    ));
}

pub fn count_to_f32(n: usize) -> f32 {
    f32::from(u16::try_from(n).unwrap_or(u16::MAX))
}

/// Estimates text width in logical pixels for raw text at `font_size`.
#[must_use]
pub fn estimate_raw_text_px(text: &str, font_size: f32) -> f32 {
    count_to_f32(text.chars().count()) * font_size * CHAR_WIDTH_RATIO
}

/// Returns the worst-case (max across `fr-FR` and `en-US`) text width for `key` at `font_size`.
#[must_use]
pub fn hug_key_text_px(key: I18nKey, font_size: f32) -> f32 {
    LOCALES.with(|cell| {
        let (fr, en) = &*cell.borrow();
        let w_fr = estimate_raw_text_px(fr.get(key), font_size);
        let w_en = estimate_raw_text_px(en.get(key), font_size);
        w_fr.max(w_en)
    })
}

#[cfg(test)]
mod tests {
    use vstrem_i18n::I18nKey;

    use super::{estimate_raw_text_px, hug_key_text_px};

    #[test]
    fn hug_text_width_is_positive_and_monotonic() {
        let short = estimate_raw_text_px("OK", 15.0);
        let long = estimate_raw_text_px("Apply to Live Stream", 15.0);
        assert!(short > 0.0);
        assert!(long > short);
        assert!(hug_key_text_px(I18nKey::StagingCommitToLive, 15.0) > 40.0);
    }
}
