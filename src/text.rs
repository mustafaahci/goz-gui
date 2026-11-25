//! The interface's language: the text goz-gui shows, in the user's own.
//!
//! Every string the window, its dialogs, menus and status bar show is
//! written in English in the code and passes through [`tr`] as it is put
//! where the user reads it (`crate::menu`, `crate::dialog`,
//! `crate::status`, ...). A string the dictionary does not have stays
//! English, so a translation can be added one at a time, and a language
//! that is only half done still works.
//!
//! What a file keeps is never translated: settings values, `Filters.csv`,
//! `Bookmarks.csv`, `Session.json` and an EFU's column titles go through
//! the functions that name things (`Filter::title`, `columns::title`,
//! `sort_name`) and not through this module. The display functions
//! (`columns::display_title`, `Filter::display_title`, ...) translate what
//! those name for the screen.

use std::collections::HashMap;
use std::fmt::Display;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicU8, Ordering};

mod zh_cn;

/// The language of the interface, as Options > General offers it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    /// The system's UI language (`GetUserDefaultUILanguage`).
    #[default]
    System,
    /// English.
    En,
    /// Chinese, Simplified (`zh-CN`).
    ZhCn,
}

impl Lang {
    /// The languages Options > General lists.
    pub const ALL: [Lang; 3] = [Lang::System, Lang::En, Lang::ZhCn];

    /// The language the settings' `language` number names: `0` the system's,
    /// else the language's LCID.
    pub fn from_number(n: i64) -> Lang {
        match n {
            1033 => Lang::En,
            2052 => Lang::ZhCn,
            _ => Lang::System,
        }
    }

    /// The number the settings keep: the LCID, or `0` for the system's.
    pub fn number(self) -> u16 {
        match self {
            Lang::System => 0,
            Lang::En => 1033,
            Lang::ZhCn => 2052,
        }
    }

    /// The language's name in itself, as its list shows it.
    pub fn label(self) -> &'static str {
        match self {
            Lang::System => "System default",
            Lang::En => "English",
            Lang::ZhCn => "简体中文",
        }
    }

    /// `self` as the interface is, with the system's language (`system`,
    /// English or Chinese) resolved.
    pub fn resolved(self, system: Lang) -> Lang {
        match self {
            Lang::System => system,
            Lang::En | Lang::ZhCn => self,
        }
    }
}

/// The interface's language now: English (0) or Chinese (1). Tests start
/// in English, as the strings they read were written.
static CURRENT: AtomicU8 = AtomicU8::new(0);

/// The language the interface is in now (English before [`init`], and in
/// tests, which read the English strings).
pub fn lang() -> Lang {
    if CURRENT.load(Ordering::Relaxed) == 1 {
        Lang::ZhCn
    } else {
        Lang::En
    }
}

/// Whether the interface is in Chinese.
pub fn is_zh() -> bool {
    lang() == Lang::ZhCn
}

/// The face the window's own fonts use, when the interface's language
/// wants one other than Windows' message font: Chinese text in Microsoft
/// YaHei UI, the face Chinese Windows uses for its interface.
pub fn message_face() -> Option<&'static str> {
    is_zh().then_some("Microsoft YaHei UI")
}

/// Sets the interface's language from the settings' `language` value: the
/// system's own when it says `System` (`GOZ_GUI_LANG`, the test hook,
/// names one instead). Called as goz-gui starts, before any window.
pub fn init(setting: Lang) {
    set(hook().unwrap_or(setting));
}

/// Sets the interface's language now (Options > General).
pub fn set(setting: Lang) {
    let system = if system_is_chinese() {
        Lang::ZhCn
    } else {
        Lang::En
    };
    let lang = setting.resolved(system);
    CURRENT.store(u8::from(lang == Lang::ZhCn), Ordering::Relaxed);
}

/// `GOZ_GUI_LANG` (tests and screenshots): `en`, `zh-CN` or `system`.
fn hook() -> Option<Lang> {
    let v = std::env::var("GOZ_GUI_LANG").ok()?;
    match v.trim().to_ascii_lowercase().as_str() {
        "en" | "en-us" => Some(Lang::En),
        "zh" | "zh-cn" | "zh-hans" => Some(Lang::ZhCn),
        "system" => Some(Lang::System),
        _ => None,
    }
}

/// Whether the user's UI language is Chinese (any script; the interface
/// has Simplified Chinese only).
fn system_is_chinese() -> bool {
    // LANG_CHINESE, the primary language's 10 bits of a LANGID.
    crate::win::locale::user_ui_language() & 0x3ff == 0x04
}

/// The dictionary: each English string the interface shows and what it
/// says in Chinese, in no particular order.
static DICTIONARY: LazyLock<HashMap<&'static str, &'static str>> =
    LazyLock::new(|| zh_cn::ENTRIES.iter().copied().collect());

/// `text` in the interface's language; the text itself when the dictionary
/// has no translation for it (or the language is English).
pub fn tr(text: &str) -> &str {
    tr_in(lang(), text)
}

/// [`tr`] for `lang` given, without the global: what the tests use.
pub fn tr_in(lang: Lang, text: &str) -> &str {
    if lang != Lang::ZhCn {
        return text;
    }
    DICTIONARY.get(text).copied().unwrap_or(text)
}

/// A menu item's label in the interface's language: the text before its
/// tab (the shortcut after it, `Ctrl+X`, stays as it is).
pub fn menu_label(text: &str) -> String {
    if lang() != Lang::ZhCn {
        return text.to_owned();
    }
    match text.split_once('\t') {
        Some((label, shortcut)) => match DICTIONARY.get(label) {
            Some(zh) => format!("{zh}\t{shortcut}"),
            None => text.to_owned(),
        },
        None => tr(text).to_owned(),
    }
}

/// `template` in the interface's language with its `{}`s filled by `args`,
/// in order: a message whose words come from the language and whose values
/// (`3`, a path, a file name) are goz-gui's. A template with fewer `{}`s
/// than `args` has the rest left out; one with more has them empty.
pub fn fmt(template: &str, args: &[&dyn Display]) -> String {
    let template = tr(template);
    let mut out = String::with_capacity(template.len() + 16);
    let mut rest = template;
    let mut i = 0;
    while let Some(at) = rest.find("{}") {
        out.push_str(&rest[..at]);
        if let Some(arg) = args.get(i) {
            out.push_str(&arg.to_string());
        }
        rest = &rest[at + 2..];
        i += 1;
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_translation_is_the_english_text() {
        assert_eq!(tr_in(Lang::En, "&File"), "&File");
        assert_eq!(
            tr_in(Lang::ZhCn, "a string no language has"),
            "a string no language has"
        );
    }

    #[test]
    fn the_system_language_is_english_or_chinese() {
        assert_eq!(Lang::System.resolved(Lang::En), Lang::En);
        assert_eq!(Lang::System.resolved(Lang::ZhCn), Lang::ZhCn);
        assert_eq!(Lang::En.resolved(Lang::ZhCn), Lang::En);
        assert_eq!(Lang::ZhCn.resolved(Lang::En), Lang::ZhCn);
    }

    #[test]
    fn languages_read_and_write_the_settings_number() {
        for lang in Lang::ALL {
            assert_eq!(Lang::from_number(i64::from(lang.number())), lang);
        }
        // A number that is not one of the three is the system's.
        assert_eq!(Lang::from_number(7), Lang::System);
        assert_eq!(Lang::from_number(-1), Lang::System);
    }

    #[test]
    fn a_template_is_filled_in_order() {
        assert_eq!(fmt("{} item", &[&3]), "3 item");
        assert_eq!(fmt("{} of {}", &[&3, &"9"]), "3 of 9");
        assert_eq!(fmt("plain", &[]), "plain");
        assert_eq!(fmt("{} extra", &[]), " extra");
        assert_eq!(fmt("none {}", &[&1, &2]), "none 1");
    }

    #[test]
    fn a_menu_label_keeps_its_shortcut() {
        // The language is English in tests: the label comes back as it is.
        assert_eq!(menu_label("&Open\tCtrl+O"), "&Open\tCtrl+O");
    }

    #[test]
    fn every_translation_is_whole_and_fills_the_same_placeholders() {
        let mut seen = std::collections::HashSet::new();
        for &(en, zh) in zh_cn::ENTRIES {
            assert!(seen.insert(en), "{en} is in the dictionary twice");
            assert!(!zh.is_empty(), "{en} has an empty translation");
            assert_eq!(
                en.matches("{}").count(),
                zh.matches("{}").count(),
                "{en} and {zh} fill a different number of places"
            );
            assert_eq!(
                en.matches('&').count(),
                zh.matches('&').count(),
                "{en} and {zh} have a different number of access keys"
            );
        }
    }
}
