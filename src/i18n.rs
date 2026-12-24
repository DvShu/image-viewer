use std::sync::{
    OnceLock,
    atomic::{AtomicU8, Ordering},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub(crate) enum LanguagePreference {
    #[default]
    System,
    Simplified,
    Traditional,
    English,
}

static PREFERENCE: AtomicU8 = AtomicU8::new(LanguagePreference::System as u8);

impl LanguagePreference {
    pub(crate) fn current() -> Self {
        match PREFERENCE.load(Ordering::Relaxed) {
            1 => Self::Simplified,
            2 => Self::Traditional,
            3 => Self::English,
            _ => Self::System,
        }
    }

    pub(crate) fn apply(self) {
        PREFERENCE.store(self as u8, Ordering::Relaxed);
    }

    pub(crate) fn options() -> [(Self, &'static str, &'static str); 4] {
        [
            (
                Self::System,
                "language-system",
                tr("跟随系统", "跟隨系統", "System"),
            ),
            (Self::Simplified, "language-hans", "简体中文"),
            (Self::Traditional, "language-hant", "繁體中文"),
            (Self::English, "language-en", "English"),
        ]
    }

    pub(crate) fn parse(text: &str) -> Self {
        match text.trim() {
            "zh-Hans" => Self::Simplified,
            "zh-Hant" => Self::Traditional,
            "en" => Self::English,
            _ => Self::System,
        }
    }

    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Simplified => "zh-Hans",
            Self::Traditional => "zh-Hant",
            Self::English => "en",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Language {
    English,
    Simplified,
    Traditional,
}

pub(crate) fn tr(
    simplified: &'static str,
    traditional: &'static str,
    english: &'static str,
) -> &'static str {
    static SYSTEM_LANGUAGE: OnceLock<Language> = OnceLock::new();
    match LanguagePreference::current().resolve(|| *SYSTEM_LANGUAGE.get_or_init(detect)) {
        Language::Simplified => simplified,
        Language::Traditional => traditional,
        Language::English => english,
    }
}

impl LanguagePreference {
    fn resolve(self, system: impl FnOnce() -> Language) -> Language {
        match self {
            Self::System => system(),
            Self::Simplified => Language::Simplified,
            Self::Traditional => Language::Traditional,
            Self::English => Language::English,
        }
    }
}

pub(crate) fn app_name() -> &'static str {
    tr("图片查看器", "圖片檢視器", "Image Viewer")
}

#[cfg(windows)]
fn detect() -> Language {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    // This Win32 function takes no pointers and returns the current user's display language.
    from_windows_id(unsafe { GetUserDefaultUILanguage() })
}

#[cfg(any(windows, test))]
fn from_windows_id(id: u16) -> Language {
    match id {
        0x0404 | 0x0c04 | 0x1404 | 0x7c04 => Language::Traditional,
        id if id & 0x03ff == 0x04 => Language::Simplified,
        _ => Language::English,
    }
}

#[cfg(not(windows))]
fn detect() -> Language {
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(|key| std::env::var(key).ok())
        .find(|value| !value.is_empty())
        .unwrap_or_default()
        .to_ascii_lowercase()
        .replace('_', "-");
    let parts: Vec<_> = locale.split(['-', '.', '@']).collect();
    if parts.first() != Some(&"zh") {
        Language::English
    } else if parts.contains(&"hant")
        || (!parts.contains(&"hans")
            && parts.iter().any(|part| matches!(*part, "tw" | "hk" | "mo")))
    {
        Language::Traditional
    } else {
        Language::Simplified
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferences_round_trip_and_override_system_only_when_requested() {
        use LanguagePreference as P;
        for mode in [P::System, P::Simplified, P::Traditional, P::English] {
            assert_eq!(P::parse(mode.key()), mode);
        }
        assert_eq!(P::parse("invalid"), P::System);
        assert_eq!(
            P::System.resolve(|| Language::Traditional),
            Language::Traditional
        );
        assert_eq!(
            P::English.resolve(|| Language::Simplified),
            Language::English
        );
    }

    #[test]
    fn maps_chinese_display_languages_and_falls_back_to_english() {
        for id in [0x0804, 0x1004] {
            assert_eq!(from_windows_id(id), Language::Simplified);
        }
        for id in [0x0404, 0x0c04, 0x1404, 0x7c04] {
            assert_eq!(from_windows_id(id), Language::Traditional);
        }
        for id in [0x0409, 0x0411, 0x040c] {
            assert_eq!(from_windows_id(id), Language::English);
        }
    }
}
