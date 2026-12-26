use std::path::{Path, PathBuf};

use crate::gui::i18n::Lang;
use crate::gui::theme::ThemeKind;

/// Минимальная сторона окна при восстановлении сохранённой геометрии:
/// меньше — считаем значение мусором и открываем окно по центру.
pub const MIN_WINDOW_SIDE: f32 = 400.0;

/// Геометрия окна в глобальных координатах: x, y, ширина, высота.
pub type WindowRect = [f32; 4];

/// Пути целей, заданные пользователем через «Указать путь».
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedPaths {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub main_js: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manager: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agy: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vscode: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vscode_agy: Option<PathBuf>,
}

/// Настройки, загруженные при старте приложения.
/// Поля `lang`/`theme`/`window` читает только GUI; в CLI-сборке они
/// загружаются, но не используются (кроме тестов).
#[cfg_attr(not(feature = "gui"), allow(dead_code))]
pub struct Settings {
    pub lang: Lang,
    pub theme: ThemeKind,
    /// Сохранённая геометрия окна, если она прошла проверку разумности.
    pub window: Option<WindowRect>,
    pub paths: SavedPaths,
}

/// Содержимое `settings.json`. Старые файлы с только `lang`/`theme`
/// остаются совместимыми: отсутствующие поля дают `None`.
#[derive(serde::Serialize, serde::Deserialize, Default)]
struct PersistedSettings {
    lang: Option<String>,
    theme: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    window: Option<WindowRect>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    paths: Option<SavedPaths>,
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

/// Локаль системы по умолчанию: тег вида `ru-RU` (Windows) или
/// `ru_RU.UTF-8` / `en_US` (Unix из `LC_ALL`/`LC_MESSAGES`/`LANG`).
/// Возвращает `None`, если определить не удалось.
fn system_locale() -> Option<String> {
    #[cfg(windows)]
    {
        windows_locale_name()
    }
    #[cfg(not(windows))]
    {
        ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .filter_map(|key| std::env::var(key).ok())
            .find(|value| !value.is_empty() && !matches!(value.as_str(), "C" | "POSIX"))
    }
}

/// Текущий язык интерфейса Windows (`GetUserDefaultLocaleName`).
#[cfg(windows)]
fn windows_locale_name() -> Option<String> {
    use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;
    let mut buf = [0u16; 128];
    let len = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
    if len <= 0 || len as usize >= buf.len() {
        return None;
    }
    Some(String::from_utf16_lossy(&buf[..len as usize]))
}

/// Сопоставляет тег локали (`ru-RU`, `pt_BR.UTF-8`, `en_US`) с поддерживаемым
/// языком интерфейса: берётся только основной подтег, регион и кодировка
/// отбрасываются. неподдерживаемые языки → английский.
fn lang_from_locale(locale: &str) -> Lang {
    let primary = locale
        .trim()
        .split(['-', '_', '.', '@'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    // Приводим варианты кодов к тем, что поддерживает приложение.
    let code = match primary.as_str() {
        "nb" | "nn" => "no",
        other => other,
    };
    Lang::from_code(Some(code))
}

fn load_persisted(path: Option<&Path>) -> PersistedSettings {
    let Some(path) = path else {
        return PersistedSettings::default();
    };
    std::fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str::<PersistedSettings>(&raw).ok())
        .unwrap_or_default()
}

fn load_settings_at(path: Option<&Path>) -> Settings {
    let saved = load_persisted(path);
    // По умолчанию — язык системы; сохранённый выбор пользователя приоритетнее.
    let lang = match saved.lang.as_deref() {
        Some(code) => Lang::from_code(Some(code)),
        None => system_locale().map_or(Lang::En, |locale| lang_from_locale(&locale)),
    };
    let theme = if matches!(saved.theme.as_deref(), Some("light")) {
        ThemeKind::Light
    } else {
        ThemeKind::Dark
    };
    let window = saved.window.filter(|[_, _, w, h]| *w >= MIN_WINDOW_SIDE && *h >= MIN_WINDOW_SIDE);
    Settings {
        lang,
        theme,
        window,
        paths: saved.paths.unwrap_or_default(),
    }
}

pub fn load_settings() -> Settings {
    load_settings_at(settings_path().as_deref())
}

/// Читает `settings.json`, применяет изменение и записывает файл обратно:
/// каждый сеттер обновляет только свою часть, остальное сохраняется.
fn update_settings_at(path: Option<PathBuf>, f: impl FnOnce(&mut PersistedSettings)) {
    let Some(path) = path else {
        return;
    };
    let mut saved = load_persisted(Some(path.as_path()));
    f(&mut saved);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(&saved) {
        let _ = std::fs::write(path, json);
    }
}

#[cfg(feature = "gui")]
pub fn save_settings(lang: Lang, theme: ThemeKind) {
    update_settings_at(settings_path(), |saved| {
        saved.lang = Some(lang.code().into());
        saved.theme = Some(
            match theme {
                ThemeKind::Dark => "dark",
                ThemeKind::Light => "light",
            }
            .into(),
        );
    });
}

pub fn save_paths(paths: &SavedPaths) {
    update_settings_at(settings_path(), |saved| saved.paths = Some(paths.clone()));
}

#[cfg(feature = "gui")]
pub fn save_window(rect: WindowRect) {
    update_settings_at(settings_path(), |saved| saved.window = Some(rect));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lang_from_locale_parses_tags() {
        assert_eq!(lang_from_locale("ru-RU"), Lang::Ru);
        assert_eq!(lang_from_locale("ru"), Lang::Ru);
        assert_eq!(lang_from_locale("pt_BR.UTF-8"), Lang::Pt);
        assert_eq!(lang_from_locale("en_US"), Lang::En);
        assert_eq!(lang_from_locale("de-DE@currency"), Lang::De);
        assert_eq!(lang_from_locale("  uk-UA  "), Lang::Uk);
    }

    #[test]
    fn lang_from_locale_normalizes_unsupported() {
        assert_eq!(lang_from_locale("nb-NO"), Lang::No);
        assert_eq!(lang_from_locale("nn_NO"), Lang::No);
        // Неподдерживаемые и пустые локали → английский.
        assert_eq!(lang_from_locale("zh-CN"), Lang::En);
        assert_eq!(lang_from_locale("C"), Lang::En);
        assert_eq!(lang_from_locale("POSIX"), Lang::En);
        assert_eq!(lang_from_locale(""), Lang::En);
    }

    fn temp_file(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("oap-settings-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn settings_roundtrip_preserves_all_fields() {
        let dir = temp_file("roundtrip");
        let path = dir.join("settings.json");
        let paths = SavedPaths {
            main_js: Some(PathBuf::from(r"C:\ide\main.js")),
            manager: Some(PathBuf::from(r"C:\mgr\manager.exe")),
            ..Default::default()
        };
        update_settings_at(Some(path.clone()), |saved| {
            saved.lang = Some("uk".into());
            saved.theme = Some("light".into());
            saved.window = Some([10.5, 20.25, 1240.0, 820.0]);
            saved.paths = Some(paths.clone());
        });
        // Повторный вызов не затирает ранее сохранённые поля.
        save_window_at_test(&path, [10.5, 20.25, 1240.0, 900.0]);

        let loaded = load_settings_at(Some(path.as_path()));
        assert_eq!(loaded.lang, Lang::Uk);
        assert_eq!(loaded.theme, ThemeKind::Light);
        assert_eq!(loaded.window, Some([10.5, 20.25, 1240.0, 900.0]));
        assert_eq!(loaded.paths, paths);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn legacy_settings_file_still_loads() {
        let dir = temp_file("legacy");
        let path = dir.join("settings.json");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, r#"{"lang": "ru", "theme": "dark"}"#).unwrap();

        let loaded = load_settings_at(Some(path.as_path()));
        assert_eq!(loaded.lang, Lang::Ru);
        assert_eq!(loaded.theme, ThemeKind::Dark);
        assert_eq!(loaded.window, None);
        assert_eq!(loaded.paths, SavedPaths::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn absurd_window_rect_is_rejected() {
        let dir = temp_file("window");
        let path = dir.join("settings.json");
        std::fs::create_dir_all(&dir).unwrap();
        // Окно меньше минимума (например, мусорный тег) — игнорируем.
        std::fs::write(&path, r#"{"window": [0.0, 0.0, 10.0, 10.0]}"#).unwrap();

        let loaded = load_settings_at(Some(path.as_path()));
        assert_eq!(loaded.window, None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Обёртка над `save_window` для тестов с произвольным путём.
    fn save_window_at_test(path: &Path, rect: WindowRect) {
        update_settings_at(Some(path.to_path_buf()), |saved| saved.window = Some(rect));
    }
}