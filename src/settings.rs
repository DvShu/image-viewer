use std::{fs, io, path::PathBuf};

use crate::i18n::{LanguagePreference, tr};
use gpui_kit::{
    App, Global, Window,
    component::{Theme, ThemeMode},
};

pub(crate) fn load_language() -> LanguagePreference {
    preference_path("language.txt")
        .and_then(|path| fs::read_to_string(path).ok())
        .map(|text| LanguagePreference::parse(&text))
        .unwrap_or_default()
}

pub(crate) fn save_language(preference: LanguagePreference) -> io::Result<()> {
    save_preference("language.txt", preference.key())
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

impl Global for Appearance {}

impl Appearance {
    pub(crate) fn options() -> [(Self, &'static str, &'static str); 3] {
        [
            (
                Self::System,
                "appearance-system",
                tr("跟随系统", "跟隨系統", "System"),
            ),
            (Self::Light, "appearance-light", tr("明亮", "淺色", "Light")),
            (Self::Dark, "appearance-dark", tr("暗黑", "深色", "Dark")),
        ]
    }

    pub(crate) fn load() -> Self {
        preference_path("appearance.txt")
            .and_then(|path| fs::read_to_string(path).ok())
            .map(|text| Self::parse(&text))
            .unwrap_or_default()
    }

    fn parse(text: &str) -> Self {
        match text.trim() {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => Self::System,
        }
    }

    pub(crate) fn save(self) -> io::Result<()> {
        save_preference(
            "appearance.txt",
            match self {
                Self::System => "system\n",
                Self::Light => "light\n",
                Self::Dark => "dark\n",
            },
        )
    }

    pub(crate) fn apply(self, window: &mut Window, cx: &mut App) {
        match self {
            Self::System => Theme::sync_system_appearance(Some(window), cx),
            Self::Light => Theme::change(ThemeMode::Light, Some(window), cx),
            Self::Dark => Theme::change(ThemeMode::Dark, Some(window), cx),
        }
    }
}

fn save_preference(file: &str, value: &str) -> io::Result<()> {
    let path = preference_path(file).ok_or_else(|| {
        io::Error::other(tr(
            "找不到用户配置目录",
            "找不到使用者設定目錄",
            "User configuration directory not found",
        ))
    })?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, value)
}

fn preference_path(file: &str) -> Option<PathBuf> {
    let env_path = |name| {
        std::env::var_os(name)
            .filter(|path| !path.is_empty())
            .map(PathBuf::from)
    };
    let dir = if cfg!(windows) {
        env_path("APPDATA")?
    } else if cfg!(target_os = "macos") {
        env_path("HOME")?.join("Library/Application Support")
    } else {
        env_path("XDG_CONFIG_HOME").or_else(|| env_path("HOME").map(|home| home.join(".config")))?
    };
    Some(dir.join("image-viewer").join(file))
}

#[cfg(test)]
mod tests {
    use super::Appearance;

    #[test]
    fn reads_all_modes_and_defaults_to_system() {
        assert_eq!(Appearance::parse("light\n"), Appearance::Light);
        assert_eq!(Appearance::parse(" dark\r\n"), Appearance::Dark);
        for text in ["system", "", "unknown"] {
            assert_eq!(Appearance::parse(text), Appearance::System);
        }
    }
}
