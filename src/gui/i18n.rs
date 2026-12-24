use std::borrow::Cow;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Ru,
    En,
}

impl Lang {
    pub fn tr(self, en: &'static str, ru: &'static str) -> &'static str {
        match self {
            Lang::En => en,
            Lang::Ru => ru,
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
