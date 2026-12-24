use std::time::Instant;

use async_channel::Sender;

use open_ag_patcher::interaction::LogLevel;

use crate::gui::i18n::Lang;
use crate::gui::icons;

#[derive(Clone)]
pub struct TargetCard {
    pub path_display: String,
    pub found: bool,
    pub patched: bool,
    pub version: String,
    pub size: String,
    pub unreadable: bool,
}

impl TargetCard {
    pub fn empty() -> Self {
        Self {
            path_display: "Not found".into(),
            found: false,
            patched: false,
            version: String::new(),
            size: String::new(),
            unreadable: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PathKind {
    Ide,
    Manager,
    Agy,
    VscodeJs,
    VscodeAgy,
}

impl PathKind {
    pub fn title(&self) -> &'static str {
        match self {
            PathKind::Ide => "Antigravity IDE",
            PathKind::Manager => "Antigravity 2.0",
            PathKind::Agy => "Antigravity CLI",
            PathKind::VscodeJs => "VS Code extension.js",
            PathKind::VscodeAgy => "VS Code agy binary",
        }
    }

    pub fn index(self) -> usize {
        match self {
            PathKind::Ide => 0,
            PathKind::Manager => 1,
            PathKind::Agy => 2,
            PathKind::VscodeJs => 3,
            PathKind::VscodeAgy => 4,
        }
    }

    pub fn tab_label(self) -> &'static str {
        match self {
            PathKind::Ide => "Antigravity IDE",
            PathKind::Manager => "Antigravity 2.0",
            PathKind::Agy => "Antigravity CLI",
            PathKind::VscodeJs => "VS Code JS",
            PathKind::VscodeAgy => "VS Code agy",
        }
    }

    pub fn tab_hint(self) -> &'static str {
        match self {
            PathKind::Ide => "main.js",
            PathKind::Manager => "language_server",
            PathKind::Agy => "agy / agy.exe",
            PathKind::VscodeJs => "extension.js",
            PathKind::VscodeAgy => "agy binary",
        }
    }

    pub fn icon(self) -> &'static [u8] {
        match self {
            PathKind::Ide => icons::CODE,
            PathKind::Manager => icons::MEMORY,
            PathKind::Agy => icons::TERMINAL,
            PathKind::VscodeJs => icons::EXTENSION,
            PathKind::VscodeAgy => icons::DOWNLOAD,
        }
    }

    pub fn prompt(&self, lang: Lang) -> &'static str {
        match (self, lang) {
            (PathKind::Ide, Lang::En) => "Enter folder or main.js path for Antigravity IDE.",
            (PathKind::Ide, Lang::Ru) => "Укажите папку или путь к main.js для Antigravity IDE.",
            (PathKind::Manager, Lang::En) => "Enter app folder or language_server binary path.",
            (PathKind::Manager, Lang::Ru) => {
                "Укажите папку приложения или путь к бинарнику language_server."
            }
            (PathKind::Agy, Lang::En) => "Enter agy / agy.exe path or folder.",
            (PathKind::Agy, Lang::Ru) => "Укажите путь к agy / agy.exe или папку.",
            (PathKind::VscodeJs, Lang::En) => {
                "Enter extension.js, extension folder, or extensions root."
            }
            (PathKind::VscodeJs, Lang::Ru) => {
                "Укажите extension.js, папку расширения или корень extensions."
            }
            (PathKind::VscodeAgy, Lang::En) => {
                "Enter agy/antigravity binary path from ~/.gemini/bin."
            }
            (PathKind::VscodeAgy, Lang::Ru) => {
                "Укажите путь к бинарнику agy/antigravity из ~/.gemini/bin."
            }
        }
    }

    pub fn example(&self) -> String {
        if cfg!(windows) {
            match self {
                PathKind::Ide => r"C:\Users\Name\AppData\Local\Programs\Antigravity IDE".into(),
                PathKind::Manager => {
                    r"C:\Users\Name\AppData\Local\Programs\Antigravity\resources\bin\language_server.exe".into()
                }
                PathKind::Agy => r"C:\Users\Name\AppData\Local\agy\bin\agy.exe".into(),
                PathKind::VscodeJs => {
                    r"C:\Users\Name\.vscode\extensions\google.google-antigravity-1.14.0\extension.js".into()
                }
                PathKind::VscodeAgy => r"C:\Users\Name\.gemini\bin\antigravity.exe".into(),
            }
        } else if cfg!(target_os = "macos") {
            match self {
                PathKind::Ide => "/Applications/Antigravity IDE.app".into(),
                PathKind::Manager => "/Applications/Antigravity.app".into(),
                PathKind::Agy => "/usr/local/bin/agy".into(),
                PathKind::VscodeJs => {
                    "~/.vscode/extensions/google.google-antigravity-1.14.0/extension.js".into()
                }
                PathKind::VscodeAgy => "~/.gemini/bin/antigravity".into(),
            }
        } else {
            match self {
                PathKind::Ide => "/usr/share/antigravity-ide".into(),
                PathKind::Manager => "/opt/Antigravity/resources/bin/language_server".into(),
                PathKind::Agy => "/usr/local/bin/agy".into(),
                PathKind::VscodeJs => {
                    "~/.vscode/extensions/google.google-antigravity-1.14.0/extension.js".into()
                }
                PathKind::VscodeAgy => "~/.gemini/bin/antigravity".into(),
            }
        }
    }
}

pub struct LogEntry {
    pub level: LogLevel,
    pub text: String,
    /// Момент появления записи — используется для анимации в панели вывода.
    pub born_at: Instant,
}

pub enum Modal {
    Confirm {
        question: String,
        reply: Sender<bool>,
    },
    Captcha {
        message: String,
        question: String,
        expected: String,
        answer: String,
        error: Option<String>,
        reply: Sender<bool>,
    },
    CustomPath {
        kind: PathKind,
        input: String,
        error: Option<String>,
    },
    About,
}
