use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogLevel {
    Info,
    Hint,
    Ok,
    Warn,
    Error,
    Cancel,
}

#[derive(Clone, Debug)]
pub struct OpReport {
    pub title: String,
    pub rows: Vec<(String, String)>,
    pub success: bool,
}

/// Пользовательское взаимодействие: логи и подтверждения.
/// Реализация может быть консольной, GUI (через каналы) или автоматической в тестах.
pub trait Interaction: Send + Sync {
    fn log(&self, level: LogLevel, message: &str);
    fn confirm(&self, question: &str) -> bool;
    fn confirm_with_captcha(&self, message: &str) -> bool;

    fn info(&self, msg: &str) {
        self.log(LogLevel::Info, msg);
    }
    fn hint(&self, msg: &str) {
        self.log(LogLevel::Hint, msg);
    }
    fn ok(&self, msg: &str) {
        self.log(LogLevel::Ok, msg);
    }
    fn warn(&self, msg: &str) {
        self.log(LogLevel::Warn, msg);
    }
    fn err(&self, msg: &str) {
        self.log(LogLevel::Error, msg);
    }
    fn cancel(&self, msg: &str) {
        self.log(LogLevel::Cancel, msg);
    }
    fn step(&self, name: &str, applied: Option<bool>, detail: &str) {
        let marker = match applied {
            None => "•",
            Some(true) => "✓",
            Some(false) => "✗",
        };
        let line = if detail.is_empty() {
            format!("{marker} {name}")
        } else {
            format!("{marker} {name} — {detail}")
        };
        let level = match applied {
            None => LogLevel::Hint,
            Some(true) => LogLevel::Ok,
            Some(false) => LogLevel::Error,
        };
        self.log(level, &line);
    }
}

/// Автоматический режим для тестов и фоновых вызовов без пользователя.
pub struct AutoInteraction {
    pub answer: AtomicBool,
    pub logs: std::sync::Mutex<Vec<(LogLevel, String)>>,
}

impl AutoInteraction {
    pub fn new(confirm: bool) -> Self {
        Self {
            answer: AtomicBool::new(confirm),
            logs: std::sync::Mutex::new(Vec::new()),
        }
    }
}

impl Interaction for AutoInteraction {
    fn log(&self, level: LogLevel, message: &str) {
        self.logs.lock().unwrap().push((level, message.to_string()));
    }

    fn confirm(&self, _question: &str) -> bool {
        self.answer.load(Ordering::SeqCst)
    }

    fn confirm_with_captcha(&self, _message: &str) -> bool {
        self.answer.load(Ordering::SeqCst)
    }
}
