//! Zero-dependency static bilingual localization (`en` and `zh-CN`).
//!
//! All user-facing strings live inline in Rust via [`tr`] / [`Locale::pick`]
//! with no runtime translation files or external i18n crates.

use serde::{Deserialize, Serialize};

/// User-selected UI language preference persisted in `settings.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum LanguagePreference {
    #[default]
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "en")]
    En,
    #[serde(rename = "zh-CN")]
    ZhCn,
}

impl LanguagePreference {
    pub const ALL: [LanguagePreference; 3] = [
        LanguagePreference::Auto,
        LanguagePreference::En,
        LanguagePreference::ZhCn,
    ];

    /// Resolve this preference against the detected macOS system locale.
    pub const fn resolve(self, system_locale: Locale) -> Locale {
        match self {
            LanguagePreference::Auto => system_locale,
            LanguagePreference::En => Locale::En,
            LanguagePreference::ZhCn => Locale::ZhCn,
        }
    }

    /// Display label for pickers in the island and Settings window.
    pub const fn label(self, locale: Locale) -> &'static str {
        match self {
            LanguagePreference::Auto => tr(locale, "Auto", "自动"),
            LanguagePreference::En => "English",
            LanguagePreference::ZhCn => "简体中文",
        }
    }
}

/// Active display locale used to render native UI text and date formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Locale {
    #[default]
    En,
    ZhCn,
}

impl Locale {
    /// Pick the string for this locale at zero runtime cost.
    pub const fn pick<'a>(self, en: &'a str, zh: &'a str) -> &'a str {
        match self {
            Locale::En => en,
            Locale::ZhCn => zh,
        }
    }
}

/// Top-level helper for selecting English or Simplified Chinese copy.
pub const fn tr<'a>(locale: Locale, en: &'a str, zh: &'a str) -> &'a str {
    locale.pick(en, zh)
}

/// Resolve an ordered list of BCP-47 / macOS `preferredLanguages` tags into a
/// [`Locale`]. Inspects the first non-empty tag: any `zh` language tag
/// (case-insensitive `zh`, `zh-*`, or `zh_*`) maps to [`Locale::ZhCn`];
/// everything else (including an empty list) falls back to [`Locale::En`].
pub fn resolve_system_locale<S: AsRef<str>>(preferred_languages: &[S]) -> Locale {
    let Some(first) = preferred_languages.iter().map(|s| s.as_ref().trim()).find(|s| !s.is_empty()) else {
        return Locale::En;
    };
    let lower = first.to_ascii_lowercase();
    if lower == "zh" || lower.starts_with("zh-") || lower.starts_with("zh_") {
        Locale::ZhCn
    } else {
        Locale::En
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_system_locale_maps_zh_prefixes_and_falls_back_to_en() {
        assert_eq!(resolve_system_locale(&["zh-Hans-CN", "en-US"]), Locale::ZhCn);
        assert_eq!(resolve_system_locale(&["zh-CN"]), Locale::ZhCn);
        assert_eq!(resolve_system_locale(&["ZH-Hant"]), Locale::ZhCn);
        assert_eq!(resolve_system_locale(&["zh_CN"]), Locale::ZhCn);
        assert_eq!(resolve_system_locale(&["zh"]), Locale::ZhCn);
        assert_eq!(resolve_system_locale(&["", "  ", "zh-Hans"]), Locale::ZhCn);
        assert_eq!(resolve_system_locale(&["en-US", "zh-Hans-CN"]), Locale::En);
        assert_eq!(resolve_system_locale(&["ja-JP"]), Locale::En);
        assert_eq!(resolve_system_locale(&["fr-FR", "zh-CN"]), Locale::En);
        let empty: [&str; 0] = [];
        assert_eq!(resolve_system_locale(&empty), Locale::En);
    }

    #[test]
    fn language_preference_resolves_against_system_locale() {
        assert_eq!(LanguagePreference::Auto.resolve(Locale::En), Locale::En);
        assert_eq!(LanguagePreference::Auto.resolve(Locale::ZhCn), Locale::ZhCn);
        assert_eq!(LanguagePreference::En.resolve(Locale::ZhCn), Locale::En);
        assert_eq!(LanguagePreference::En.resolve(Locale::En), Locale::En);
        assert_eq!(LanguagePreference::ZhCn.resolve(Locale::En), Locale::ZhCn);
        assert_eq!(LanguagePreference::ZhCn.resolve(Locale::ZhCn), Locale::ZhCn);
    }

    #[test]
    fn tr_and_pick_return_matching_locale_copy() {
        assert_eq!(Locale::En.pick("Island", "灵动岛"), "Island");
        assert_eq!(Locale::ZhCn.pick("Island", "灵动岛"), "灵动岛");
        assert_eq!(tr(Locale::En, "Settings", "设置"), "Settings");
        assert_eq!(tr(Locale::ZhCn, "Settings", "设置"), "设置");
    }
}
