//! The plugin's translations. A plugin instance is single-threaded, so one `Strings` per thread
//! (native tests run each test on its own thread and therefore start in English).

use std::cell::RefCell;

use mumcord_plugin_sdk::{events::Event, i18n::Strings};

/// The texts in all 37 Mumcord languages. Listed here because `i18n_all!` of SDK 0.13.0 covers only
/// the first 24.
pub(crate) const TRANSLATIONS: &[(&str, &str)] = mumcord_plugin_sdk::i18n_embed![
    "bg", "bs", "cs", "da", "de", "el", "en", "es", "et", "fi", "fr", "ga", "hi", "hr", "hu", "is",
    "it", "ja", "ko", "lt", "lv", "mt", "nb", "nl", "pl", "pt", "ro", "sk", "sl", "sr", "sv",
    "tlh", "tr", "uk", "zh", "zh-HK", "zh-TW"
];

thread_local! {
    static STRINGS: RefCell<Strings> = RefCell::new(Strings::new(TRANSLATIONS));
}

pub fn t(key: &str) -> String {
    STRINGS.with_borrow(|s| s.t(key))
}

pub fn t_with(key: &str, args: &[(&str, &str)]) -> String {
    STRINGS.with_borrow(|s| s.t_with(key, args))
}

pub fn tn(key: &str, count: u64) -> String {
    STRINGS.with_borrow(|s| s.tn(key, count, &[]))
}

/// True when the event switched the language, so the shown UI must be rendered again.
pub fn on_event(event: &Event) -> bool {
    STRINGS.with_borrow_mut(|s| s.on_event(event))
}

#[cfg(test)]
pub fn set_language(tag: &str) {
    STRINGS.with_borrow_mut(|s| s.set_language(tag));
}
