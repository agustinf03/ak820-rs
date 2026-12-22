//! English/Italian/Spanish strings for the GUI.

use std::sync::atomic::{AtomicU8, Ordering};

use serde::{Deserialize, Serialize};

use crate::es;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    En,
    It,
    Es,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Lang::En, Lang::It, Lang::Es];

    pub fn name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::It => "Italiano",
            Lang::Es => "Español",
        }
    }

    fn parse(s: &str) -> Option<Lang> {
        let s = s.trim().to_ascii_lowercase();
        if s.starts_with("it") {
            Some(Lang::It)
        } else if s.starts_with("en") {
            Some(Lang::En)
        } else if s.starts_with("es") {
            Some(Lang::Es)
        } else {
            None
        }
    }
}

/// The current language, as its `Lang` discriminant.
static CURRENT: AtomicU8 = AtomicU8::new(Lang::En as u8);

pub fn set(lang: Lang) {
    CURRENT.store(lang as u8, Ordering::Relaxed);
}

pub fn current() -> Lang {
    Lang::ALL.into_iter().find(|l| *l as u8 == CURRENT.load(Ordering::Relaxed)).unwrap_or(Lang::En)
}

/// Pick the string for the current language; Spanish is looked up by the English text.
pub fn t<'a>(en: &'a str, it: &'a str) -> &'a str {
    match current() {
        Lang::En => en,
        Lang::It => it,
        Lang::Es => es::lookup(en).unwrap_or(en),
    }
}

/// Choose the startup language: `AK820_GUI_LANG`, then the saved choice, then the system locale.
pub fn init(saved: Option<Lang>) -> Lang {
    let forced = std::env::var("AK820_GUI_LANG").ok().and_then(|v| Lang::parse(&v));
    let lang = forced.or(saved).unwrap_or_else(system_lang);
    set(lang);
    lang
}

fn system_lang() -> Lang {
    // POSIX precedence: the first non-empty variable wins.
    let env = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|v| std::env::var(v).ok()).find(|v| !v.is_empty());
    #[cfg(windows)]
    let env = env.or_else(windows_locale);
    from_locale(env.as_deref())
}

/// The language of a locale name such as `es-AR` or `it_IT.UTF-8`; English for the others.
fn from_locale(locale: Option<&str>) -> Lang {
    locale.and_then(Lang::parse).unwrap_or(Lang::En)
}

/// The user's locale name, e.g. `it-IT`.
#[cfg(windows)]
fn windows_locale() -> Option<String> {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultLocaleName(name: *mut u16, len: i32) -> i32;
    }
    let mut buf = [0u16; 85];
    // SAFETY: the buffer is valid for `len` UTF-16 units; the call writes at most that many.
    let n = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
    (n > 1).then(|| String::from_utf16_lossy(&buf[..n as usize - 1]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_locale_names() {
        assert_eq!(Lang::parse("it_IT.UTF-8"), Some(Lang::It));
        assert_eq!(Lang::parse("EN"), Some(Lang::En));
        assert_eq!(Lang::parse("de_DE"), None);
        assert_eq!(Lang::parse("es"), Some(Lang::Es));
    }

    #[test]
    fn detects_the_system_language() {
        for locale in ["es-AR", "es-ES", "es-419", "es_UY.UTF-8"] {
            assert_eq!(from_locale(Some(locale)), Lang::Es, "{locale}");
        }
        assert_eq!(from_locale(Some("it-IT")), Lang::It);
        assert_eq!(from_locale(Some("et-EE")), Lang::En);
        assert_eq!(from_locale(None), Lang::En);
    }
}
