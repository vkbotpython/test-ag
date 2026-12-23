use std::path::PathBuf;

use crate::gui::i18n::Lang;
use crate::gui::theme::ThemeKind;

#[derive(serde::Serialize, serde::Deserialize, Default)]
struct PersistedSettings {
    lang: Option<String>,
    theme: Option<String>,
}

fn settings_path() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .map(|p| p.join("open-ag-patcher").join("settings.json"))
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .map(|p| p.join("open-ag-patcher").join("settings.json"))
    }
}

pub fn load_settings() -> (Lang, ThemeKind) {
    let mut lang = Lang::En;
    let mut theme = ThemeKind::Dark;
    if let Some(path) = settings_path() {
        if let Ok(raw) = std::fs::read_to_string(path) {
            if let Ok(saved) = serde_json::from_str::<PersistedSettings>(&raw) {
                lang = Lang::from_code(saved.lang.as_deref());
                if matches!(saved.theme.as_deref(), Some("light")) {
                    theme = ThemeKind::Light;
                }
            }
        }
    }
    (lang, theme)
}

pub fn save_settings(lang: Lang, theme: ThemeKind) {
    let Some(path) = settings_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let saved = PersistedSettings {
        lang: Some(lang.code().into()),
        theme: Some(
            match theme {
                ThemeKind::Dark => "dark",
                ThemeKind::Light => "light",
            }
            .into(),
        ),
    };
    if let Ok(json) = serde_json::to_string_pretty(&saved) {
        let _ = std::fs::write(path, json);
    }
}
