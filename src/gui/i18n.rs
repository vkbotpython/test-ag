use std::borrow::Cow;
use std::fmt::Display;

use open_ag_patcher::interaction::LogLevel;
use open_ag_patcher::log_text::{LogKey, decorate_line, format_template};

// Флаги стран рисуются только GUI-меню выбора языка (GPUI).
#[cfg(feature = "gui")]
pub mod flags;
mod locales;
mod logs;
mod report;

/// Регион, к которому относится язык в выпадающем списке выбора языка.
/// Используется только GUI-меню языков, поэтому доступен под фичей `gui`.
#[cfg(feature = "gui")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    Cis,
    Europe,
    Africa,
}

/// Все поддерживаемые интерфейсные языки: СНГ, Европа и Африка.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    // СНГ
    Ru,
    Uk,
    Be,
    Kk,
    Ky,
    Tg,
    Tk,
    Uz,
    Az,
    Hy,
    Ka,
    // Европа
    En,
    De,
    Fr,
    Es,
    Pt,
    It,
    Nl,
    Pl,
    Cs,
    Sk,
    Hu,
    Ro,
    Bg,
    El,
    Sv,
    No,
    Da,
    Fi,
    Et,
    Lv,
    Lt,
    Hr,
    Sr,
    Sl,
    Sq,
    Tr,
    // Африка
    Ar,
    Sw,
    Am,
    Ha,
    Yo,
    Ig,
    Zu,
    Af,
    So,
    Mg,
    Om,
    Sn,
}

impl Lang {
    /// Языки в порядке отображения в выпадающем списке: сначала СНГ,
    /// затем Европа, затем Африка.
    pub fn all() -> &'static [Lang] {
        &[
            // СНГ
            Lang::Ru,
            Lang::Uk,
            Lang::Be,
            Lang::Kk,
            Lang::Ky,
            Lang::Tg,
            Lang::Tk,
            Lang::Uz,
            Lang::Az,
            Lang::Hy,
            Lang::Ka,
            // Европа
            Lang::En,
            Lang::De,
            Lang::Fr,
            Lang::Es,
            Lang::Pt,
            Lang::It,
            Lang::Nl,
            Lang::Pl,
            Lang::Cs,
            Lang::Sk,
            Lang::Hu,
            Lang::Ro,
            Lang::Bg,
            Lang::El,
            Lang::Sv,
            Lang::No,
            Lang::Da,
            Lang::Fi,
            Lang::Et,
            Lang::Lv,
            Lang::Lt,
            Lang::Hr,
            Lang::Sr,
            Lang::Sl,
            Lang::Sq,
            Lang::Tr,
            // Африка
            Lang::Ar,
            Lang::Sw,
            Lang::Am,
            Lang::Ha,
            Lang::Yo,
            Lang::Ig,
            Lang::Zu,
            Lang::Af,
            Lang::So,
            Lang::Mg,
            Lang::Om,
            Lang::Sn,
        ]
    }

    /// Возвращает перевод для ключа `text` на текущем языке.
    pub fn t(self, text: Text) -> &'static str {
        text.tr(self)
    }

    /// Форматирует перевод-шаблон с одним плейсхолдером `{}`
    /// (например, `"Opening: {}"` -> `"Opening: https://…"`).
    pub fn fmt(self, text: Text, value: impl Display) -> String {
        let template = text.tr(self);
        match template.split_once("{}") {
            Some((before, after)) => format!("{before}{value}{after}"),
            None => template.to_string(),
        }
    }

    /// Строка лога с ключом [`LogKey`], переведённая на текущий язык.
    pub fn log_line(self, level: LogLevel, key: LogKey, args: &[String]) -> String {
        let template = logs::strings(self).template(key);
        let body = format_template(template, args);
        decorate_line(key, level, body)
    }

    /// Переводит известные подписи/значения панели отчёта, которые ядро
    /// формирует на английском. Неизвестные строки возвращаются как есть.
    pub fn localize_report(self, text: &str) -> String {
        report::localize(self, text)
    }

    /// Локализует фиксированные английские вопросы и сообщения, которые ядро
    /// патчера отправляет через `Interaction::confirm` / `confirm_with_captcha`.
    /// Неизвестные строки возвращаются как есть.
    pub fn tr_worker<'a>(self, en: &'a str) -> Cow<'a, str> {
        if self == Lang::En {
            return Cow::Borrowed(en);
        }
        let s = self.strings();
        match en {
            "Restore agy from backup?" => Cow::Borrowed(s.w_restore_agy),
            "Restore Manager from backup?" => Cow::Borrowed(s.w_restore_manager),
            "Restore Antigravity VS Code extension.js from backup?" => {
                Cow::Borrowed(s.w_restore_vscode_extension)
            }
            "Restore backup?" => Cow::Borrowed(s.w_restore_backup),
            "Restore this backup anyway?" => Cow::Borrowed(s.w_restore_this_backup_anyway),
            "Restore this patched backup?" => Cow::Borrowed(s.w_restore_patched_backup),
            "Restore anyway?" => Cow::Borrowed(s.w_restore_anyway),
            "Restore from backup anyway?" => Cow::Borrowed(s.w_restore_from_backup_anyway),
            "Proceed anyway?" => Cow::Borrowed(s.w_proceed_anyway),
            "Proceed without version check?" => Cow::Borrowed(s.w_proceed_without_version_check),
            "Apply patch anyway?" => Cow::Borrowed(s.w_apply_patch_anyway),
            "Apply main.js patches anyway?" => Cow::Borrowed(s.w_apply_main_js_patches_anyway),
            "Would you like to automatically close running agy processes and retry?" => {
                Cow::Borrowed(s.w_close_agy_processes)
            }
            "Would you like to automatically close running Antigravity processes and retry?" => {
                Cow::Borrowed(s.w_close_antigravity_processes)
            }
            "Would you like to automatically close running processes and retry?" => {
                Cow::Borrowed(s.w_close_processes)
            }
            "A patcher update is available. Would you like to open the releases page to install it?" => {
                Cow::Borrowed(s.w_update_releases_page)
            }
            "Would you like to open GitLab to create an issue?" => {
                Cow::Borrowed(s.w_create_gitlab_issue)
            }
            _ => Cow::Borrowed(en),
        }
    }

    pub fn from_code(code: Option<&str>) -> Self {
        match code {
            // СНГ
            Some("ru") => Lang::Ru,
            Some("uk") => Lang::Uk,
            Some("be") => Lang::Be,
            Some("kk") => Lang::Kk,
            Some("ky") => Lang::Ky,
            Some("tg") => Lang::Tg,
            Some("tk") => Lang::Tk,
            Some("uz") => Lang::Uz,
            Some("az") => Lang::Az,
            Some("hy") => Lang::Hy,
            Some("ka") => Lang::Ka,
            // Европа
            Some("de") => Lang::De,
            Some("fr") => Lang::Fr,
            Some("es") => Lang::Es,
            Some("pt") => Lang::Pt,
            Some("it") => Lang::It,
            Some("nl") => Lang::Nl,
            Some("pl") => Lang::Pl,
            Some("cs") => Lang::Cs,
            Some("sk") => Lang::Sk,
            Some("hu") => Lang::Hu,
            Some("ro") => Lang::Ro,
            Some("bg") => Lang::Bg,
            Some("el") => Lang::El,
            Some("sv") => Lang::Sv,
            Some("no") => Lang::No,
            Some("da") => Lang::Da,
            Some("fi") => Lang::Fi,
            Some("et") => Lang::Et,
            Some("lv") => Lang::Lv,
            Some("lt") => Lang::Lt,
            Some("hr") => Lang::Hr,
            Some("sr") => Lang::Sr,
            Some("sl") => Lang::Sl,
            Some("sq") => Lang::Sq,
            Some("tr") => Lang::Tr,
            // Африка
            Some("ar") => Lang::Ar,
            Some("sw") => Lang::Sw,
            Some("am") => Lang::Am,
            Some("ha") => Lang::Ha,
            Some("yo") => Lang::Yo,
            Some("ig") => Lang::Ig,
            Some("zu") => Lang::Zu,
            Some("af") => Lang::Af,
            Some("so") => Lang::So,
            Some("mg") => Lang::Mg,
            Some("om") => Lang::Om,
            Some("sn") => Lang::Sn,
            _ => Lang::En,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::Ru => "ru",
            Lang::Uk => "uk",
            Lang::Be => "be",
            Lang::Kk => "kk",
            Lang::Ky => "ky",
            Lang::Tg => "tg",
            Lang::Tk => "tk",
            Lang::Uz => "uz",
            Lang::Az => "az",
            Lang::Hy => "hy",
            Lang::Ka => "ka",
            Lang::En => "en",
            Lang::De => "de",
            Lang::Fr => "fr",
            Lang::Es => "es",
            Lang::Pt => "pt",
            Lang::It => "it",
            Lang::Nl => "nl",
            Lang::Pl => "pl",
            Lang::Cs => "cs",
            Lang::Sk => "sk",
            Lang::Hu => "hu",
            Lang::Ro => "ro",
            Lang::Bg => "bg",
            Lang::El => "el",
            Lang::Sv => "sv",
            Lang::No => "no",
            Lang::Da => "da",
            Lang::Fi => "fi",
            Lang::Et => "et",
            Lang::Lv => "lv",
            Lang::Lt => "lt",
            Lang::Hr => "hr",
            Lang::Sr => "sr",
            Lang::Sl => "sl",
            Lang::Sq => "sq",
            Lang::Tr => "tr",
            Lang::Ar => "ar",
            Lang::Sw => "sw",
            Lang::Am => "am",
            Lang::Ha => "ha",
            Lang::Yo => "yo",
            Lang::Ig => "ig",
            Lang::Zu => "zu",
            Lang::Af => "af",
            Lang::So => "so",
            Lang::Mg => "mg",
            Lang::Om => "om",
            Lang::Sn => "sn",
        }
    }

    /// самоназвание языка (эндоним) — для отображения в выпадающем списке.
    #[cfg(any(feature = "gui", test))]
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::Ru => "Русский",
            Lang::Uk => "Українська",
            Lang::Be => "Беларуская",
            Lang::Kk => "Қазақ тілі",
            Lang::Ky => "Кыргызча",
            Lang::Tg => "Тоҷикӣ",
            Lang::Tk => "Türkmen dili",
            Lang::Uz => "Oʻzbekcha",
            Lang::Az => "Azərbaycan dili",
            Lang::Hy => "Հայերեն",
            Lang::Ka => "ქართული",
            Lang::En => "English",
            Lang::De => "Deutsch",
            Lang::Fr => "Français",
            Lang::Es => "Español",
            Lang::Pt => "Português",
            Lang::It => "Italiano",
            Lang::Nl => "Nederlands",
            Lang::Pl => "Polski",
            Lang::Cs => "Čeština",
            Lang::Sk => "Slovenčina",
            Lang::Hu => "Magyar",
            Lang::Ro => "Română",
            Lang::Bg => "Български",
            Lang::El => "Ελληνικά",
            Lang::Sv => "Svenska",
            Lang::No => "Norsk",
            Lang::Da => "Dansk",
            Lang::Fi => "Suomi",
            Lang::Et => "Eesti",
            Lang::Lv => "Latviešu",
            Lang::Lt => "Lietuvių",
            Lang::Hr => "Hrvatski",
            Lang::Sr => "Srpski",
            Lang::Sl => "Slovenščina",
            Lang::Sq => "Shqip",
            Lang::Tr => "Türkçe",
            Lang::Ar => "العربية",
            Lang::Sw => "Kiswahili",
            Lang::Am => "አማርኛ",
            Lang::Ha => "Hausa",
            Lang::Yo => "Yorùbá",
            Lang::Ig => "Igbo",
            Lang::Zu => "isiZulu",
            Lang::Af => "Afrikaans",
            Lang::So => "Soomaali",
            Lang::Mg => "Malagasy",
            Lang::Om => "Afaan Oromoo",
            Lang::Sn => "chiShona",
        }
    }

    /// Название языка на английском — дополнительная подпись в списке.
    #[cfg(any(feature = "gui", test))]
    pub fn english_name(self) -> &'static str {
        match self {
            Lang::Ru => "Russian",
            Lang::Uk => "Ukrainian",
            Lang::Be => "Belarusian",
            Lang::Kk => "Kazakh",
            Lang::Ky => "Kyrgyz",
            Lang::Tg => "Tajik",
            Lang::Tk => "Turkmen",
            Lang::Uz => "Uzbek",
            Lang::Az => "Azerbaijani",
            Lang::Hy => "Armenian",
            Lang::Ka => "Georgian",
            Lang::En => "English",
            Lang::De => "German",
            Lang::Fr => "French",
            Lang::Es => "Spanish",
            Lang::Pt => "Portuguese",
            Lang::It => "Italian",
            Lang::Nl => "Dutch",
            Lang::Pl => "Polish",
            Lang::Cs => "Czech",
            Lang::Sk => "Slovak",
            Lang::Hu => "Hungarian",
            Lang::Ro => "Romanian",
            Lang::Bg => "Bulgarian",
            Lang::El => "Greek",
            Lang::Sv => "Swedish",
            Lang::No => "Norwegian",
            Lang::Da => "Danish",
            Lang::Fi => "Finnish",
            Lang::Et => "Estonian",
            Lang::Lv => "Latvian",
            Lang::Lt => "Lithuanian",
            Lang::Hr => "Croatian",
            Lang::Sr => "Serbian",
            Lang::Sl => "Slovene",
            Lang::Sq => "Albanian",
            Lang::Tr => "Turkish",
            Lang::Ar => "Arabic",
            Lang::Sw => "Swahili",
            Lang::Am => "Amharic",
            Lang::Ha => "Hausa",
            Lang::Yo => "Yoruba",
            Lang::Ig => "Igbo",
            Lang::Zu => "Zulu",
            Lang::Af => "Afrikaans",
            Lang::So => "Somali",
            Lang::Mg => "Malagasy",
            Lang::Om => "Oromo",
            Lang::Sn => "Shona",
        }
    }

    #[cfg(feature = "gui")]
    pub fn region(self) -> Region {
        match self {
            Lang::Ru | Lang::Uk | Lang::Be | Lang::Kk | Lang::Ky | Lang::Tg | Lang::Tk
            | Lang::Uz | Lang::Az | Lang::Hy | Lang::Ka => Region::Cis,
            Lang::En | Lang::De | Lang::Fr | Lang::Es | Lang::Pt | Lang::It | Lang::Nl
            | Lang::Pl | Lang::Cs | Lang::Sk | Lang::Hu | Lang::Ro | Lang::Bg | Lang::El
            | Lang::Sv | Lang::No | Lang::Da | Lang::Fi | Lang::Et | Lang::Lv | Lang::Lt
            | Lang::Hr | Lang::Sr | Lang::Sl | Lang::Sq | Lang::Tr => Region::Europe,
            Lang::Ar | Lang::Sw | Lang::Am | Lang::Ha | Lang::Yo | Lang::Ig | Lang::Zu
            | Lang::Af | Lang::So | Lang::Mg | Lang::Om | Lang::Sn => Region::Africa,
        }
    }

    pub(crate) fn strings(self) -> &'static Strings {
        match self {
            Lang::Ru => &locales::ru::STRINGS,
            Lang::Uk => &locales::uk::STRINGS,
            Lang::Be => &locales::be::STRINGS,
            Lang::Kk => &locales::kk::STRINGS,
            Lang::Ky => &locales::ky::STRINGS,
            Lang::Tg => &locales::tg::STRINGS,
            Lang::Tk => &locales::tk::STRINGS,
            Lang::Uz => &locales::uz::STRINGS,
            Lang::Az => &locales::az::STRINGS,
            Lang::Hy => &locales::hy::STRINGS,
            Lang::Ka => &locales::ka::STRINGS,
            Lang::En => &locales::en::STRINGS,
            Lang::De => &locales::de::STRINGS,
            Lang::Fr => &locales::fr::STRINGS,
            Lang::Es => &locales::es::STRINGS,
            Lang::Pt => &locales::pt::STRINGS,
            Lang::It => &locales::it::STRINGS,
            Lang::Nl => &locales::nl::STRINGS,
            Lang::Pl => &locales::pl::STRINGS,
            Lang::Cs => &locales::cs::STRINGS,
            Lang::Sk => &locales::sk::STRINGS,
            Lang::Hu => &locales::hu::STRINGS,
            Lang::Ro => &locales::ro::STRINGS,
            Lang::Bg => &locales::bg::STRINGS,
            Lang::El => &locales::el::STRINGS,
            Lang::Sv => &locales::sv::STRINGS,
            Lang::No => &locales::no::STRINGS,
            Lang::Da => &locales::da::STRINGS,
            Lang::Fi => &locales::fi::STRINGS,
            Lang::Et => &locales::et::STRINGS,
            Lang::Lv => &locales::lv::STRINGS,
            Lang::Lt => &locales::lt::STRINGS,
            Lang::Hr => &locales::hr::STRINGS,
            Lang::Sr => &locales::sr::STRINGS,
            Lang::Sl => &locales::sl::STRINGS,
            Lang::Sq => &locales::sq::STRINGS,
            Lang::Tr => &locales::tr::STRINGS,
            Lang::Ar => &locales::ar::STRINGS,
            Lang::Sw => &locales::sw::STRINGS,
            Lang::Am => &locales::am::STRINGS,
            Lang::Ha => &locales::ha::STRINGS,
            Lang::Yo => &locales::yo::STRINGS,
            Lang::Ig => &locales::ig::STRINGS,
            Lang::Zu => &locales::zu::STRINGS,
            Lang::Af => &locales::af::STRINGS,
            Lang::So => &locales::so::STRINGS,
            Lang::Mg => &locales::mg::STRINGS,
            Lang::Om => &locales::om::STRINGS,
            Lang::Sn => &locales::sn::STRINGS,
        }
    }
}

/// Все переводы интерфейса в одном месте для каждого языка. Варианты с
/// плейсхолдером `{}` форматируются через [`Lang::fmt`]. Каждый locale-модуль
/// (`i18n/locales/<код>.rs`) заполняет все поля на своём языке.
pub struct Strings {
    // Общие подписи и статусы
    pub clear: &'static str,
    pub ready: &'static str,
    pub working: &'static str,
    pub set_path: &'static str,
    pub already_patched: &'static str,
    pub not_patched: &'static str,
    pub not_found: &'static str,
    pub unreadable: &'static str,
    pub targets: &'static str,
    pub output: &'static str,
    pub found: &'static str,
    pub missing: &'static str,
    pub patch: &'static str,
    pub restore: &'static str,
    pub size: &'static str,
    pub version: &'static str,
    pub not_detected: &'static str,
    pub expected: &'static str,
    // Заголовок и проверки обновлений
    pub update_available: &'static str,
    pub up_to_date: &'static str,
    pub update_failed: &'static str,
    pub checking_updates: &'static str,
    pub not_checked: &'static str,
    pub checking: &'static str,
    pub check_updates: &'static str,
    pub about: &'static str,
    pub toggle_theme: &'static str,
    pub tagline: &'static str,
    pub session: &'static str,
    pub footer_note: &'static str,
    pub opening: &'static str,
    // Карточки целей
    pub ide_subtitle: &'static str,
    pub agy_subtitle: &'static str,
    pub vscode_agy_title: &'static str,
    // Модальные окна
    pub confirmation: &'static str,
    pub yes: &'static str,
    pub no: &'static str,
    pub cancel: &'static str,
    pub apply: &'static str,
    pub close: &'static str,
    pub submit: &'static str,
    pub captcha_required: &'static str,
    pub captcha_hint: &'static str,
    pub captcha_error: &'static str,
    pub your_answer: &'static str,
    pub select_path: &'static str,
    pub path_subtitle: &'static str,
    pub path_placeholder: &'static str,
    pub path_empty: &'static str,
    pub apply_path: &'static str,
    pub example: &'static str,
    pub browse: &'static str,
    pub browse_folder: &'static str,
    // Ошибка resolving пути
    pub resolve_failed: &'static str,
    // Окно «О программе»
    pub about_tagline: &'static str,
    pub about_products: &'static str,
    pub what_gets_patched: &'static str,
    pub author_communities: &'static str,
    pub author: &'static str,
    pub ide_feature: &'static str,
    pub manager_feature: &'static str,
    pub agy_feature: &'static str,
    pub vscode_feature: &'static str,
    pub support_author: &'static str,
    pub donate_sub: &'static str,
    pub copied: &'static str,
    pub copy_card: &'static str,
    pub card_copied: &'static str,
    pub license_prefix: &'static str,
    pub license_mid: &'static str,
    pub license_suffix: &'static str,
    pub open_source: &'static str,
    pub telegram_chat: &'static str,
    // Предупреждения и сообщения лога
    pub sudo_hint: &'static str,
    pub update_net_error: &'static str,
    pub vpn_hint: &'static str,
    pub vpn_configs: &'static str,
    pub ide_path_unset: &'static str,
    pub ide_path_unset_verbose: &'static str,
    pub ide_main_js_missing: &'static str,
    pub ide_path_updated: &'static str,
    pub main_js_not_found: &'static str,
    pub manager_path_unset: &'static str,
    pub manager_path_unset_verbose: &'static str,
    pub manager_not_found: &'static str,
    pub manager_path_updated: &'static str,
    pub agy_path_unset: &'static str,
    pub agy_path_unset_verbose: &'static str,
    pub agy_binary_missing: &'static str,
    pub agy_path_updated: &'static str,
    pub vscode_path_unset: &'static str,
    pub vscode_path_updated: &'static str,
    pub vscode_agy_path_updated: &'static str,
    // Подсказки выбора пути (PathKind::prompt)
    pub path_prompt_ide: &'static str,
    pub path_prompt_manager: &'static str,
    pub path_prompt_agy: &'static str,
    pub path_prompt_vscode_js: &'static str,
    pub path_prompt_vscode_agy: &'static str,
    // Выпадающее меню выбора языка
    pub language: &'static str,
    pub region_cis: &'static str,
    pub region_europe: &'static str,
    pub region_africa: &'static str,
    pub lang_search_placeholder: &'static str,
    pub no_results: &'static str,
    // Фиксированные вопросы ядра патчера (Interaction::confirm)
    pub w_restore_agy: &'static str,
    pub w_restore_manager: &'static str,
    pub w_restore_vscode_extension: &'static str,
    pub w_restore_backup: &'static str,
    pub w_restore_this_backup_anyway: &'static str,
    pub w_restore_patched_backup: &'static str,
    pub w_restore_anyway: &'static str,
    pub w_restore_from_backup_anyway: &'static str,
    pub w_proceed_anyway: &'static str,
    pub w_proceed_without_version_check: &'static str,
    pub w_apply_patch_anyway: &'static str,
    pub w_apply_main_js_patches_anyway: &'static str,
    pub w_close_agy_processes: &'static str,
    pub w_close_antigravity_processes: &'static str,
    pub w_close_processes: &'static str,
    pub w_update_releases_page: &'static str,
    pub w_create_gitlab_issue: &'static str,
}

/// Все переводы интерфейса в одном месте. Варианты с плейсхолдером `{}`
/// форматируются через [`Lang::fmt`].
/// В CLI-only сборке часть подписей нужна только окну GPUI — они помечены
/// как допустимо неиспользуемые, чтобы не шуметь предупреждениями.
#[cfg_attr(not(feature = "gui"), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Text {
    // Общие подписи и статусы
    Clear,
    Ready,
    Working,
    SetPath,
    AlreadyPatched,
    NotPatched,
    NotFound,
    Unreadable,
    Targets,
    Output,
    Found,
    Missing,
    Patch,
    Restore,
    Size,
    Version,
    NotDetected,
    Expected,
    // Заголовок и проверки обновлений
    UpdateAvailable,
    UpToDate,
    UpdateFailed,
    CheckingUpdates,
    NotChecked,
    Checking,
    CheckUpdates,
    About,
    ToggleTheme,
    Tagline,
    Session,
    FooterNote,
    Opening,
    // Карточки целей
    IdeSubtitle,
    AgySubtitle,
    VscodeAgyTitle,
    // Модальные окна
    Confirmation,
    Yes,
    No,
    Cancel,
    Apply,
    Close,
    Submit,
    CaptchaRequired,
    CaptchaHint,
    CaptchaError,
    YourAnswer,
    SelectPath,
    PathSubtitle,
    PathPlaceholder,
    PathEmpty,
    ApplyPath,
    Example,
    Browse,
    BrowseFolder,
    // Ошибка resolving пути
    ResolveFailed,
    // Окно «О программе»
    AboutTagline,
    AboutProducts,
    WhatGetsPatched,
    AuthorCommunities,
    Author,
    IdeFeature,
    ManagerFeature,
    AgyFeature,
    VscodeFeature,
    SupportAuthor,
    DonateSub,
    Copied,
    CopyCard,
    CardCopied,
    LicensePrefix,
    LicenseMid,
    LicenseSuffix,
    OpenSource,
    TelegramChat,
    // Предупреждения и сообщения лога
    // Используется только под #[cfg(unix)] — на Windows помечен как неиспользуемый.
    #[cfg_attr(not(unix), allow(dead_code))]
    SudoHint,
    UpdateNetError,
    VpnHint,
    VpnConfigs,
    IdePathUnset,
    IdePathUnsetVerbose,
    IdeMainJsMissing,
    IdePathUpdated,
    MainJsNotFound,
    ManagerPathUnset,
    ManagerPathUnsetVerbose,
    ManagerNotFound,
    ManagerPathUpdated,
    AgyPathUnset,
    AgyPathUnsetVerbose,
    AgyBinaryMissing,
    AgyPathUpdated,
    VscodePathUnset,
    VscodePathUpdated,
    VscodeAgyPathUpdated,
    // Подсказки выбора пути (PathKind::prompt)
    PathPromptIde,
    PathPromptManager,
    PathPromptAgy,
    PathPromptVscodeJs,
    PathPromptVscodeAgy,
    // Выпадающее меню выбора языка
    Language,
    RegionCis,
    RegionEurope,
    RegionAfrica,
    SearchLang,
    NoResults,
}

impl Text {
    pub fn tr(self, lang: Lang) -> &'static str {
        let s = lang.strings();
        match self {
            // Общие подписи и статусы
            Text::Clear => s.clear,
            Text::Ready => s.ready,
            Text::Working => s.working,
            Text::SetPath => s.set_path,
            Text::AlreadyPatched => s.already_patched,
            Text::NotPatched => s.not_patched,
            Text::NotFound => s.not_found,
            Text::Unreadable => s.unreadable,
            Text::Targets => s.targets,
            Text::Output => s.output,
            Text::Found => s.found,
            Text::Missing => s.missing,
            Text::Patch => s.patch,
            Text::Restore => s.restore,
            Text::Size => s.size,
            Text::Version => s.version,
            Text::NotDetected => s.not_detected,
            Text::Expected => s.expected,
            // Заголовок и проверки обновлений
            Text::UpdateAvailable => s.update_available,
            Text::UpToDate => s.up_to_date,
            Text::UpdateFailed => s.update_failed,
            Text::CheckingUpdates => s.checking_updates,
            Text::NotChecked => s.not_checked,
            Text::Checking => s.checking,
            Text::CheckUpdates => s.check_updates,
            Text::About => s.about,
            Text::ToggleTheme => s.toggle_theme,
            Text::Tagline => s.tagline,
            Text::Session => s.session,
            Text::FooterNote => s.footer_note,
            Text::Opening => s.opening,
            // Карточки целей
            Text::IdeSubtitle => s.ide_subtitle,
            Text::AgySubtitle => s.agy_subtitle,
            Text::VscodeAgyTitle => s.vscode_agy_title,
            // Модальные окна
            Text::Confirmation => s.confirmation,
            Text::Yes => s.yes,
            Text::No => s.no,
            Text::Cancel => s.cancel,
            Text::Apply => s.apply,
            Text::Close => s.close,
            Text::Submit => s.submit,
            Text::CaptchaRequired => s.captcha_required,
            Text::CaptchaHint => s.captcha_hint,
            Text::CaptchaError => s.captcha_error,
            Text::YourAnswer => s.your_answer,
            Text::SelectPath => s.select_path,
            Text::PathSubtitle => s.path_subtitle,
            Text::PathPlaceholder => s.path_placeholder,
            Text::PathEmpty => s.path_empty,
            Text::ApplyPath => s.apply_path,
            Text::Example => s.example,
            Text::Browse => s.browse,
            Text::BrowseFolder => s.browse_folder,
            // Ошибка resolving пути
            Text::ResolveFailed => s.resolve_failed,
            // Окно «О программе»
            Text::AboutTagline => s.about_tagline,
            Text::AboutProducts => s.about_products,
            Text::WhatGetsPatched => s.what_gets_patched,
            Text::AuthorCommunities => s.author_communities,
            Text::Author => s.author,
            Text::IdeFeature => s.ide_feature,
            Text::ManagerFeature => s.manager_feature,
            Text::AgyFeature => s.agy_feature,
            Text::VscodeFeature => s.vscode_feature,
            Text::SupportAuthor => s.support_author,
            Text::DonateSub => s.donate_sub,
            Text::Copied => s.copied,
            Text::CopyCard => s.copy_card,
            Text::CardCopied => s.card_copied,
            Text::LicensePrefix => s.license_prefix,
            Text::LicenseMid => s.license_mid,
            Text::LicenseSuffix => s.license_suffix,
            Text::OpenSource => s.open_source,
            Text::TelegramChat => s.telegram_chat,
            // Предупреждения и сообщения лога
            Text::SudoHint => s.sudo_hint,
            Text::UpdateNetError => s.update_net_error,
            Text::VpnHint => s.vpn_hint,
            Text::VpnConfigs => s.vpn_configs,
            Text::IdePathUnset => s.ide_path_unset,
            Text::IdePathUnsetVerbose => s.ide_path_unset_verbose,
            Text::IdeMainJsMissing => s.ide_main_js_missing,
            Text::IdePathUpdated => s.ide_path_updated,
            Text::MainJsNotFound => s.main_js_not_found,
            Text::ManagerPathUnset => s.manager_path_unset,
            Text::ManagerPathUnsetVerbose => s.manager_path_unset_verbose,
            Text::ManagerNotFound => s.manager_not_found,
            Text::ManagerPathUpdated => s.manager_path_updated,
            Text::AgyPathUnset => s.agy_path_unset,
            Text::AgyPathUnsetVerbose => s.agy_path_unset_verbose,
            Text::AgyBinaryMissing => s.agy_binary_missing,
            Text::AgyPathUpdated => s.agy_path_updated,
            Text::VscodePathUnset => s.vscode_path_unset,
            Text::VscodePathUpdated => s.vscode_path_updated,
            Text::VscodeAgyPathUpdated => s.vscode_agy_path_updated,
            // Подсказки выбора пути (PathKind::prompt)
            Text::PathPromptIde => s.path_prompt_ide,
            Text::PathPromptManager => s.path_prompt_manager,
            Text::PathPromptAgy => s.path_prompt_agy,
            Text::PathPromptVscodeJs => s.path_prompt_vscode_js,
            Text::PathPromptVscodeAgy => s.path_prompt_vscode_agy,
            // Выпадающее меню выбора языка
            Text::Language => s.language,
            Text::RegionCis => s.region_cis,
            Text::RegionEurope => s.region_europe,
            Text::RegionAfrica => s.region_africa,
            Text::SearchLang => s.lang_search_placeholder,
            Text::NoResults => s.no_results,
        }
    }
}

#[cfg(test)]
impl Text {
    /// Все варианты [`Text`] — для проверки полноты локалей в тестах.
    pub const ALL: &'static [Text] = &[
        Text::Clear,
        Text::Ready,
        Text::Working,
        Text::SetPath,
        Text::AlreadyPatched,
        Text::NotPatched,
        Text::NotFound,
        Text::Unreadable,
        Text::Targets,
        Text::Output,
        Text::Found,
        Text::Missing,
        Text::Patch,
        Text::Restore,
        Text::Size,
        Text::Version,
        Text::NotDetected,
        Text::Expected,
        Text::UpdateAvailable,
        Text::UpToDate,
        Text::UpdateFailed,
        Text::CheckingUpdates,
        Text::NotChecked,
        Text::Checking,
        Text::CheckUpdates,
        Text::About,
        Text::ToggleTheme,
        Text::Tagline,
        Text::Session,
        Text::FooterNote,
        Text::Opening,
        Text::IdeSubtitle,
        Text::AgySubtitle,
        Text::VscodeAgyTitle,
        Text::Confirmation,
        Text::Yes,
        Text::No,
        Text::Cancel,
        Text::Apply,
        Text::Close,
        Text::Submit,
        Text::CaptchaRequired,
        Text::CaptchaHint,
        Text::CaptchaError,
        Text::YourAnswer,
        Text::SelectPath,
        Text::PathSubtitle,
        Text::PathPlaceholder,
        Text::PathEmpty,
        Text::ApplyPath,
        Text::Example,
        Text::Browse,
        Text::BrowseFolder,
        Text::ResolveFailed,
        Text::AboutTagline,
        Text::AboutProducts,
        Text::WhatGetsPatched,
        Text::AuthorCommunities,
        Text::Author,
        Text::IdeFeature,
        Text::ManagerFeature,
        Text::AgyFeature,
        Text::VscodeFeature,
        Text::SupportAuthor,
        Text::DonateSub,
        Text::Copied,
        Text::CopyCard,
        Text::CardCopied,
        Text::LicensePrefix,
        Text::LicenseMid,
        Text::LicenseSuffix,
        Text::OpenSource,
        Text::TelegramChat,
        Text::SudoHint,
        Text::UpdateNetError,
        Text::VpnHint,
        Text::VpnConfigs,
        Text::IdePathUnset,
        Text::IdePathUnsetVerbose,
        Text::IdeMainJsMissing,
        Text::IdePathUpdated,
        Text::MainJsNotFound,
        Text::ManagerPathUnset,
        Text::ManagerPathUnsetVerbose,
        Text::ManagerNotFound,
        Text::ManagerPathUpdated,
        Text::AgyPathUnset,
        Text::AgyPathUnsetVerbose,
        Text::AgyBinaryMissing,
        Text::AgyPathUpdated,
        Text::VscodePathUnset,
        Text::VscodePathUpdated,
        Text::VscodeAgyPathUpdated,
        Text::PathPromptIde,
        Text::PathPromptManager,
        Text::PathPromptAgy,
        Text::PathPromptVscodeJs,
        Text::PathPromptVscodeAgy,
        Text::Language,
        Text::RegionCis,
        Text::RegionEurope,
        Text::RegionAfrica,
        Text::SearchLang,
        Text::NoResults,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Фиксированные английские вопросы ядра, которые переводит `tr_worker`.
    const WORKER_MESSAGES: &[&str] = &[
        "Restore agy from backup?",
        "Restore Manager from backup?",
        "Restore Antigravity VS Code extension.js from backup?",
        "Restore backup?",
        "Restore this backup anyway?",
        "Restore this patched backup?",
        "Restore anyway?",
        "Restore from backup anyway?",
        "Proceed anyway?",
        "Proceed without version check?",
        "Apply patch anyway?",
        "Apply main.js patches anyway?",
        "Would you like to automatically close running agy processes and retry?",
        "Would you like to automatically close running Antigravity processes and retry?",
        "Would you like to automatically close running processes and retry?",
        "A patcher update is available. Would you like to open the releases page to install it?",
        "Would you like to open GitLab to create an issue?",
    ];

    #[test]
    fn languages_have_unique_codes_and_roundtrip() {
        let all = Lang::all();
        assert_eq!(all.len(), 49);
        let mut seen = std::collections::HashSet::new();
        for &lang in all {
            let code = lang.code();
            assert!(seen.insert(code), "duplicate language code: {code}");
            assert_eq!(Lang::from_code(Some(code)), lang, "from_code({code})");
            assert!(!lang.native_name().is_empty(), "{}: empty native name", code);
            assert!(!lang.english_name().is_empty(), "{}: empty english name", code);
        }
        assert_eq!(Lang::from_code(None), Lang::En);
        assert_eq!(Lang::from_code(Some("unknown")), Lang::En);
    }

    #[cfg(feature = "gui")]
    #[test]
    fn regions_split_is_expected() {
        let count = |region: Region| {
            Lang::all()
                .iter()
                .filter(|lang| lang.region() == region)
                .count()
        };
        assert_eq!(count(Region::Cis), 11);
        assert_eq!(count(Region::Europe), 26);
        assert_eq!(count(Region::Africa), 12);
    }

    #[test]
    fn every_locale_fills_every_ui_string() {
        let en = Lang::En;
        for &lang in Lang::all() {
            for &text in Text::ALL {
                let value = text.tr(lang);
                assert!(
                    !value.trim().is_empty(),
                    "{}: empty translation for {:?}",
                    lang.code(),
                    text
                );
                let expected = text.tr(en).matches("{}").count();
                let actual = value.matches("{}").count();
                assert_eq!(
                    actual,
                    expected,
                    "{}: placeholder count mismatch for {:?} ({value:?})",
                    lang.code(),
                    text
                );
            }
        }
    }

    fn placeholders(template: &str) -> Vec<String> {
        let mut out = Vec::new();
        let chars: Vec<char> = template.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if chars[i] == '{' {
                let mut j = i + 1;
                while j < chars.len() && chars[j].is_ascii_digit() {
                    j += 1;
                }
                if j > i + 1 && j < chars.len() && chars[j] == '}' {
                    out.push(chars[i..=j].iter().collect());
                    i = j + 1;
                    continue;
                }
            }
            i += 1;
        }
        out.sort();
        out
    }

    #[test]
    fn every_locale_translates_every_log_message() {
        for &lang in Lang::all() {
            let strings = logs::strings(lang);
            for &key in LogKey::ALL {
                let value = strings.template(key);
                assert!(
                    !value.trim().is_empty(),
                    "{}: empty log translation for {:?}",
                    lang.code(),
                    key
                );
                assert_eq!(
                    placeholders(value),
                    placeholders(key.template()),
                    "{}: log placeholder mismatch for {:?} ({value:?})",
                    lang.code(),
                    key
                );
            }
        }
    }

    #[test]
    fn log_lines_localize_report_and_step_markers() {
        let args = vec!["X".to_string()];
        let ru = Lang::Ru.log_line(LogLevel::Info, LogKey::Target, &args);
        assert_eq!(ru, "Цель: X");
        let en = Lang::En.log_line(LogLevel::Info, LogKey::Target, &args);
        assert_eq!(en, "Target: X");
        let step = Lang::En.log_line(LogLevel::Ok, LogKey::StepPatchManager, &args);
        assert_eq!(step, "✓ Patch manager binary — occurrences: X");
        assert_eq!(Lang::En.localize_report("1/2 applied"), "1/2 applied");
        assert_ne!(Lang::Ru.localize_report("1/2 applied"), "1/2 applied");
        assert_ne!(Lang::Ru.localize_report("PATCH COMPLETE"), "PATCH COMPLETE");
    }

    #[test]
    fn every_locale_translates_worker_messages() {
        for &lang in Lang::all() {
            for &source in WORKER_MESSAGES {
                let translated = lang.tr_worker(source);
                assert!(
                    !translated.trim().is_empty(),
                    "{}: empty worker translation for {source:?}",
                    lang.code()
                );
                if lang != Lang::En {
                    assert_ne!(
                        translated.as_ref(),
                        source,
                        "{}: worker message left untranslated: {source:?}",
                        lang.code()
                    );
                }
            }
            // Неизвестная строка возвращается как есть на любом языке.
            assert_eq!(lang.tr_worker("Unknown message"), "Unknown message");
        }
        // Английская локаль возвращает исходные строки как есть.
        for &source in WORKER_MESSAGES {
            assert_eq!(Lang::En.tr_worker(source), source);
        }
    }
}
