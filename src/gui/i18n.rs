use std::borrow::Cow;
use std::fmt::Display;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Ru,
    En,
}

impl Lang {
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

    /// Локализует фиксированные английские вопросы и сообщения, которые ядро
    /// патчера отправляет через `Interaction::confirm` / `confirm_with_captcha`.
    /// Неизвестные строки возвращаются как есть.
    pub fn tr_worker<'a>(self, en: &'a str) -> Cow<'a, str> {
        match self {
            Lang::En => Cow::Borrowed(en),
            Lang::Ru => {
                const WORKER_TEXTS: &[(&str, &str)] = &[
                    (
                        "Restore agy from backup?",
                        "Восстановить agy из резервной копии?",
                    ),
                    (
                        "Restore Manager from backup?",
                        "Восстановить Manager из резервной копии?",
                    ),
                    (
                        "Restore Antigravity VS Code extension.js from backup?",
                        "Восстановить extension.js расширения Antigravity для VS Code из резервной копии?",
                    ),
                    ("Restore backup?", "Восстановить резервную копию?"),
                    (
                        "Restore this backup anyway?",
                        "Всё равно восстановить эту резервную копию?",
                    ),
                    (
                        "Restore this patched backup?",
                        "Восстановить эту пропатченную резервную копию?",
                    ),
                    ("Restore anyway?", "Всё равно восстановить?"),
                    (
                        "Restore from backup anyway?",
                        "Всё равно восстановить из резервной копии?",
                    ),
                    ("Proceed anyway?", "Всё равно продолжить?"),
                    (
                        "Proceed without version check?",
                        "Продолжить без проверки версии?",
                    ),
                    ("Apply patch anyway?", "Всё равно применить патч?"),
                    (
                        "Apply main.js patches anyway?",
                        "Всё равно применить патчи main.js?",
                    ),
                    (
                        "Would you like to automatically close running agy processes and retry?",
                        "Автоматически закрыть запущенные процессы agy и повторить?",
                    ),
                    (
                        "Would you like to automatically close running Antigravity processes and retry?",
                        "Автоматически закрыть запущенные процессы Antigravity и повторить?",
                    ),
                    (
                        "Would you like to automatically close running processes and retry?",
                        "Автоматически закрыть запущенные процессы и повторить?",
                    ),
                    (
                        "A patcher update is available. Would you like to open the releases page to install it?",
                        "Доступно обновление патчера. Открыть страницу релизов, чтобы установить его?",
                    ),
                    (
                        "Would you like to open GitLab to create an issue?",
                        "Открыть GitLab, чтобы создать issue?",
                    ),
                ];
                WORKER_TEXTS
                    .iter()
                    .find(|(source, _)| *source == en)
                    .map_or_else(|| Cow::Borrowed(en), |(_, ru)| Cow::Borrowed(*ru))
            }
        }
    }

    pub fn from_code(code: Option<&str>) -> Self {
        match code {
            Some("ru") => Lang::Ru,
            _ => Lang::En,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::Ru => "ru",
            Lang::En => "en",
        }
    }
}

/// Все переводы интерфейса RU/EN в одном месте. Варианты с плейсхолдером `{}`
/// форматируются через [`Lang::fmt`].
#[derive(Clone, Copy, PartialEq, Eq)]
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
    OpenGitLab,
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
}

impl Text {
    pub fn tr(self, lang: Lang) -> &'static str {
        match (self, lang) {
            // Общие подписи и статусы
            (Text::Clear, Lang::En) => "Clear",
            (Text::Clear, Lang::Ru) => "Очистить",
            (Text::Ready, Lang::En) => "Ready",
            (Text::Ready, Lang::Ru) => "Готово",
            (Text::Working, Lang::En) => "Working... please wait",
            (Text::Working, Lang::Ru) => "Выполняется... подождите",
            (Text::SetPath, Lang::En) => "Set path",
            (Text::SetPath, Lang::Ru) => "Указать путь",
            (Text::AlreadyPatched, Lang::En) => "Already patched",
            (Text::AlreadyPatched, Lang::Ru) => "Уже пропатчено",
            (Text::NotPatched, Lang::En) => "Not patched",
            (Text::NotPatched, Lang::Ru) => "Не пропатчено",
            (Text::NotFound, Lang::En) => "Not found",
            (Text::NotFound, Lang::Ru) => "Не найдено",
            (Text::Unreadable, Lang::En) => "Unreadable",
            (Text::Unreadable, Lang::Ru) => "Нечитаемо",
            (Text::Targets, Lang::En) => "TARGETS",
            (Text::Targets, Lang::Ru) => "ЦЕЛИ",
            (Text::Output, Lang::En) => "OUTPUT",
            (Text::Output, Lang::Ru) => "ВЫВОД",
            (Text::Found, Lang::En) => "FOUND",
            (Text::Found, Lang::Ru) => "ЕСТЬ",
            (Text::Missing, Lang::En) => "MISSING",
            (Text::Missing, Lang::Ru) => "НЕТ",
            (Text::Patch, Lang::En) => "Patch",
            (Text::Patch, Lang::Ru) => "Пропатчить",
            (Text::Restore, Lang::En) => "Restore",
            (Text::Restore, Lang::Ru) => "Восстановить",
            (Text::Size, Lang::En) => "Size",
            (Text::Size, Lang::Ru) => "Размер",
            (Text::Version, Lang::En) => "Version",
            (Text::Version, Lang::Ru) => "Версия",
            (Text::NotDetected, Lang::En) => "not detected",
            (Text::NotDetected, Lang::Ru) => "не определена",
            (Text::Expected, Lang::En) => "Expected",
            (Text::Expected, Lang::Ru) => "Ожидается",
            // Заголовок и проверки обновлений
            (Text::UpdateAvailable, Lang::En) => "Update available: {}",
            (Text::UpdateAvailable, Lang::Ru) => "Доступно обновление: {}",
            (Text::UpToDate, Lang::En) => "Up to date · v{}",
            (Text::UpToDate, Lang::Ru) => "Актуальная версия · v{}",
            (Text::UpdateFailed, Lang::En) => "Update check failed — VPN recommended",
            (Text::UpdateFailed, Lang::Ru) => "Ошибка проверки — включите VPN",
            (Text::CheckingUpdates, Lang::En) => "Checking updates...",
            (Text::CheckingUpdates, Lang::Ru) => "Проверка обновлений...",
            (Text::NotChecked, Lang::En) => "Not checked",
            (Text::NotChecked, Lang::Ru) => "Не проверялось",
            (Text::Checking, Lang::En) => "Checking...",
            (Text::Checking, Lang::Ru) => "Проверка...",
            (Text::CheckUpdates, Lang::En) => "Check updates",
            (Text::CheckUpdates, Lang::Ru) => "Проверить обновления",
            (Text::About, Lang::En) => "About",
            (Text::About, Lang::Ru) => "О программе",
            (Text::OpenGitLab, Lang::En) => "Open GitLab",
            (Text::OpenGitLab, Lang::Ru) => "Открыть GitLab",
            (Text::ToggleTheme, Lang::En) => "Toggle theme",
            (Text::ToggleTheme, Lang::Ru) => "Сменить тему",
            (Text::Tagline, Lang::En) => {
                "Region bypass for Antigravity · Clean · No keys · No telemetry"
            }
            (Text::Tagline, Lang::Ru) => {
                "Обход региона для Antigravity · Чисто · Без ключей · Без телеметрии"
            }
            (Text::Session, Lang::En) => "Session: {}s",
            (Text::Session, Lang::Ru) => "Сессия: {}с",
            (Text::FooterNote, Lang::En) => {
                "Patches are reversible — use Restore any time. Backups: .bak / .agybak / .vscodebak"
            }
            (Text::FooterNote, Lang::Ru) => {
                "Патчи обратимы — используйте «Восстановить» в любой момент. Резервные копии: .bak / .agybak / .vscodebak"
            }
            (Text::Opening, Lang::En) => "Opening: {}",
            (Text::Opening, Lang::Ru) => "Открытие: {}",
            // Карточки целей
            (Text::IdeSubtitle, Lang::En) => "main.js · isGoogleInternal bypass",
            (Text::IdeSubtitle, Lang::Ru) => "main.js · обход isGoogleInternal",
            (Text::AgySubtitle, Lang::En) => "agy/agy.exe · eligibility check bypass",
            (Text::AgySubtitle, Lang::Ru) => "agy/agy.exe · обход проверки eligibility",
            (Text::VscodeAgyTitle, Lang::En) => "VS Code downloaded binary (agy)",
            (Text::VscodeAgyTitle, Lang::Ru) => "Загружаемый бинарник VS Code (agy)",
            // Модальные окна
            (Text::Confirmation, Lang::En) => "Confirmation",
            (Text::Confirmation, Lang::Ru) => "Подтверждение",
            (Text::Yes, Lang::En) => "Yes",
            (Text::Yes, Lang::Ru) => "Да",
            (Text::No, Lang::En) => "No",
            (Text::No, Lang::Ru) => "Нет",
            (Text::Cancel, Lang::En) => "Cancel",
            (Text::Cancel, Lang::Ru) => "Отмена",
            (Text::Apply, Lang::En) => "Apply",
            (Text::Apply, Lang::Ru) => "Применить",
            (Text::Close, Lang::En) => "Close",
            (Text::Close, Lang::Ru) => "Закрыть",
            (Text::Submit, Lang::En) => "Submit",
            (Text::Submit, Lang::Ru) => "Отправить",
            (Text::CaptchaRequired, Lang::En) => "CAPTCHA required",
            (Text::CaptchaRequired, Lang::Ru) => "Требуется капча",
            (Text::CaptchaHint, Lang::En) => "Solve the math expression. Leave empty to cancel.",
            (Text::CaptchaHint, Lang::Ru) => {
                "Решите математическое выражение. Оставьте поле пустым для отмены."
            }
            (Text::CaptchaError, Lang::En) => "Incorrect answer. Try again with a new CAPTCHA.",
            (Text::CaptchaError, Lang::Ru) => "Неверный ответ. Попробуйте с новой капчей.",
            (Text::YourAnswer, Lang::En) => "Your answer",
            (Text::YourAnswer, Lang::Ru) => "Ваш ответ",
            (Text::SelectPath, Lang::En) => "Select custom path",
            (Text::SelectPath, Lang::Ru) => "Выберите путь вручную",
            (Text::PathSubtitle, Lang::En) => {
                "Choose a target and enter the path to its binary or folder."
            }
            (Text::PathSubtitle, Lang::Ru) => {
                "Выберите цель и укажите путь к её бинарнику или папке."
            }
            (Text::PathPlaceholder, Lang::En) => "Paste or type the path here...",
            (Text::PathPlaceholder, Lang::Ru) => "Вставьте или введите путь...",
            (Text::PathEmpty, Lang::En) => "Path is empty.",
            (Text::PathEmpty, Lang::Ru) => "Путь не указан.",
            (Text::ApplyPath, Lang::En) => "Apply path",
            (Text::ApplyPath, Lang::Ru) => "Применить путь",
            (Text::Example, Lang::En) => "Example",
            (Text::Example, Lang::Ru) => "Пример",
            // Ошибка resolving пути
            (Text::ResolveFailed, Lang::En) => "Could not resolve a valid {} target.",
            (Text::ResolveFailed, Lang::Ru) => "Не удалось определить корректный путь для {}.",
            // Окно «О программе»
            (Text::AboutTagline, Lang::En) => {
                "Open-source region lock bypass tool for Antigravity products:"
            }
            (Text::AboutTagline, Lang::Ru) => {
                "Открытый инструмент для обхода региональных ограничений продуктов Antigravity:"
            }
            (Text::AboutProducts, Lang::En) => {
                "Antigravity IDE, Antigravity 2.0 (language_server), Antigravity CLI (agy) and the Google Antigravity VS Code extension."
            }
            (Text::AboutProducts, Lang::Ru) => {
                "Antigravity IDE, Antigravity 2.0 (language_server), Antigravity CLI (agy) и расширение Google Antigravity для VS Code."
            }
            (Text::WhatGetsPatched, Lang::En) => "WHAT GETS PATCHED",
            (Text::WhatGetsPatched, Lang::Ru) => "ЧТО ПАТЧИТСЯ",
            (Text::AuthorCommunities, Lang::En) => "AUTHOR & COMMUNITIES",
            (Text::AuthorCommunities, Lang::Ru) => "АВТОР И СООБЩЕСТВА",
            (Text::Author, Lang::En) => "Author: AvenCores",
            (Text::Author, Lang::Ru) => "Автор: AvenCores",
            (Text::IdeFeature, Lang::En) => "main.js · isGoogleInternal bypass",
            (Text::IdeFeature, Lang::Ru) => "main.js · обход проверки isGoogleInternal",
            (Text::ManagerFeature, Lang::En) => "language_server · binary patch",
            (Text::ManagerFeature, Lang::Ru) => "language_server · патч бинарника",
            (Text::AgyFeature, Lang::En) => "agy · eligibility check bypass",
            (Text::AgyFeature, Lang::Ru) => "agy · обход проверки eligibility",
            (Text::VscodeFeature, Lang::En) => "extension.js + downloaded agy binary",
            (Text::VscodeFeature, Lang::Ru) => "extension.js + загружаемый бинарник agy",
            (Text::SupportAuthor, Lang::En) => "Support the author",
            (Text::SupportAuthor, Lang::Ru) => "Поддержать автора",
            (Text::DonateSub, Lang::En) => "SBER bank card · secure transfer",
            (Text::DonateSub, Lang::Ru) => "Карта Сбербанка · перевод по номеру",
            (Text::Copied, Lang::En) => "Copied!",
            (Text::Copied, Lang::Ru) => "Скопировано!",
            (Text::CopyCard, Lang::En) => "Copy card",
            (Text::CopyCard, Lang::Ru) => "Скопировать",
            (Text::CardCopied, Lang::En) => "Card number copied to clipboard",
            (Text::CardCopied, Lang::Ru) => "Номер карты скопирован в буфер обмена",
            (Text::LicensePrefix, Lang::En) => "GPL-3.0 License · Based on ",
            (Text::LicensePrefix, Lang::Ru) => "Лицензия GPL-3.0 · На основе ",
            (Text::LicenseMid, Lang::En) => " (MIT) and ",
            (Text::LicenseMid, Lang::Ru) => " (MIT) и ",
            (Text::LicenseSuffix, Lang::En) => " (GPL-3.0)",
            (Text::LicenseSuffix, Lang::Ru) => " (GPL-3.0)",
            (Text::OpenSource, Lang::En) => "Open source",
            (Text::OpenSource, Lang::Ru) => "Open source",
            (Text::TelegramChat, Lang::En) => "Telegram Chat",
            (Text::TelegramChat, Lang::Ru) => "Telegram-чат",
            // Предупреждения и сообщения лога
            (Text::SudoHint, Lang::En) => {
                "Root access is not active. If writing fails, re-run the patcher with sudo."
            }
            (Text::SudoHint, Lang::Ru) => {
                "Права root не активны. Если запись не удаётся, запустите патчер через sudo."
            }
            (Text::UpdateNetError, Lang::En) => "Could not check for updates (network error).",
            (Text::UpdateNetError, Lang::Ru) => "Не удалось проверить обновления (ошибка сети).",
            (Text::VpnHint, Lang::En) => {
                "Recommendation: turn on VPN to connect to SourceForge and check for updates."
            }
            (Text::VpnHint, Lang::Ru) => {
                "Рекомендация: включите VPN, чтобы подключиться к SourceForge и проверить обновления."
            }
            (Text::VpnConfigs, Lang::En) => {
                "Free VPN configs: {} (auto-updated V2Ray/VLESS/Hysteria configs by AvenCores)"
            }
            (Text::VpnConfigs, Lang::Ru) => {
                "Бесплатные VPN-конфигурации: {} (автообновляемые V2Ray/VLESS/Hysteria конфиги от AvenCores)"
            }
            (Text::IdePathUnset, Lang::En) => {
                "Antigravity IDE path is not set. Select a custom path first."
            }
            (Text::IdePathUnset, Lang::Ru) => {
                "Путь Antigravity IDE не задан. Сначала укажите путь вручную."
            }
            (Text::IdePathUnsetVerbose, Lang::En) => {
                "Antigravity IDE path is not set. Please select custom path first."
            }
            (Text::IdePathUnsetVerbose, Lang::Ru) => {
                "Путь Antigravity IDE не задан. Сначала укажите путь вручную."
            }
            (Text::IdeMainJsMissing, Lang::En) => {
                "Antigravity IDE main.js not found at saved path."
            }
            (Text::IdeMainJsMissing, Lang::Ru) => {
                "main.js Antigravity IDE не найден по сохранённому пути."
            }
            (Text::IdePathUpdated, Lang::En) => "Antigravity IDE path updated: {}",
            (Text::IdePathUpdated, Lang::Ru) => "Путь Antigravity IDE обновлён: {}",
            (Text::MainJsNotFound, Lang::En) => "Could not find main.js in this path.",
            (Text::MainJsNotFound, Lang::Ru) => "Не удалось найти main.js по этому пути.",
            (Text::ManagerPathUnset, Lang::En) => {
                "Antigravity 2.0 path is not set. Select a custom path first."
            }
            (Text::ManagerPathUnset, Lang::Ru) => {
                "Путь Antigravity 2.0 не задан. Сначала укажите путь вручную."
            }
            (Text::ManagerPathUnsetVerbose, Lang::En) => {
                "Antigravity 2.0 path is not set. Please select custom path first."
            }
            (Text::ManagerPathUnsetVerbose, Lang::Ru) => {
                "Путь Antigravity 2.0 не задан. Сначала укажите путь вручную."
            }
            (Text::ManagerNotFound, Lang::En) => "Antigravity 2.0 language_server not found.",
            (Text::ManagerNotFound, Lang::Ru) => "language_server Antigravity 2.0 не найден.",
            (Text::ManagerPathUpdated, Lang::En) => "Antigravity 2.0 path updated: {}",
            (Text::ManagerPathUpdated, Lang::Ru) => "Путь Antigravity 2.0 обновлён: {}",
            (Text::AgyPathUnset, Lang::En) => {
                "Antigravity CLI path is not set. Select a custom path first."
            }
            (Text::AgyPathUnset, Lang::Ru) => {
                "Путь Antigravity CLI не задан. Сначала укажите путь вручную."
            }
            (Text::AgyPathUnsetVerbose, Lang::En) => {
                "Antigravity CLI path is not set. Please select custom path first."
            }
            (Text::AgyPathUnsetVerbose, Lang::Ru) => {
                "Путь Antigravity CLI не задан. Сначала укажите путь вручную."
            }
            (Text::AgyBinaryMissing, Lang::En) => "Antigravity CLI binary not found.",
            (Text::AgyBinaryMissing, Lang::Ru) => "Бинарник Antigravity CLI не найден.",
            (Text::AgyPathUpdated, Lang::En) => "Antigravity CLI path updated: {}",
            (Text::AgyPathUpdated, Lang::Ru) => "Путь Antigravity CLI обновлён: {}",
            (Text::VscodePathUnset, Lang::En) => {
                "Antigravity VS Code extension path is not set. Please select custom path first."
            }
            (Text::VscodePathUnset, Lang::Ru) => {
                "Путь расширения Antigravity для VS Code не задан. Сначала укажите путь вручную."
            }
            (Text::VscodePathUpdated, Lang::En) => "VS Code extension path updated: {}",
            (Text::VscodePathUpdated, Lang::Ru) => "Путь расширения VS Code обновлён: {}",
            (Text::VscodeAgyPathUpdated, Lang::En) => "VS Code agy binary path updated: {}",
            (Text::VscodeAgyPathUpdated, Lang::Ru) => {
                "Путь к бинарнику agy для VS Code обновлён: {}"
            }
            // Подсказки выбора пути (PathKind::prompt)
            (Text::PathPromptIde, Lang::En) => "Enter folder or main.js path for Antigravity IDE.",
            (Text::PathPromptIde, Lang::Ru) => {
                "Укажите папку или путь к main.js для Antigravity IDE."
            }
            (Text::PathPromptManager, Lang::En) => {
                "Enter app folder or language_server binary path."
            }
            (Text::PathPromptManager, Lang::Ru) => {
                "Укажите папку приложения или путь к бинарнику language_server."
            }
            (Text::PathPromptAgy, Lang::En) => "Enter agy / agy.exe path or folder.",
            (Text::PathPromptAgy, Lang::Ru) => "Укажите путь к agy / agy.exe или папку.",
            (Text::PathPromptVscodeJs, Lang::En) => {
                "Enter extension.js, extension folder, or extensions root."
            }
            (Text::PathPromptVscodeJs, Lang::Ru) => {
                "Укажите extension.js, папку расширения или корень extensions."
            }
            (Text::PathPromptVscodeAgy, Lang::En) => {
                "Enter agy/antigravity binary path from ~/.gemini/bin."
            }
            (Text::PathPromptVscodeAgy, Lang::Ru) => {
                "Укажите путь к бинарнику agy/antigravity из ~/.gemini/bin."
            }
        }
    }
}
