//! The plugin's texts in the user's language. The host sends the language right after start and
//! on every change; until then, and for any missing key, English is used.

use std::cell::RefCell;

use mumcord_plugin_sdk::i18n::Strings;

/// The texts in all 37 Mumcord languages. Listed here because `i18n_all!` of SDK 0.13.0 covers only
/// the first 24.
pub(crate) const TRANSLATIONS: &[(&str, &str)] = mumcord_plugin_sdk::i18n_embed![
    "bg", "bs", "cs", "da", "de", "el", "en", "es", "et", "fi", "fr", "ga", "hi", "hr", "hu", "is",
    "it", "ja", "ko", "lt", "lv", "mt", "nb", "nl", "pl", "pt", "ro", "sk", "sl", "sr", "sv",
    "tlh", "tr", "uk", "zh", "zh-HK", "zh-TW"
];

thread_local! {
    // A plugin instance is single-threaded; the host calls it one event at a time.
    static STRINGS: RefCell<Strings> = RefCell::new(Strings::new(TRANSLATIONS));
}

pub fn t(key: &str) -> String {
    STRINGS.with_borrow(|s| s.t(key))
}

pub fn t_with(key: &str, args: &[(&str, &str)]) -> String {
    STRINGS.with_borrow(|s| s.t_with(key, args))
}

pub fn set_language(tag: &str) {
    STRINGS.with_borrow_mut(|s| s.set_language(tag));
}
