#![cfg_attr(target_family = "wasm", no_main)]
// Собранный Windows-бинарник — GUI-приложение без консольного окна CMD.
#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::time::Instant;

use async_channel::{Receiver, Sender};
use gpui::{
    App, Bounds, Context, Div, FocusHandle, FontWeight, KeyDownEvent, Stateful, Window,
    WindowBounds, WindowOptions, div, prelude::*, px, rgb, rgba, size,
};
use gpui_platform::application;

use open_ag_patcher::agy::discovery::{find_agy_binary, resolve_agy_path};
use open_ag_patcher::agy::patcher as agy_patcher;
use open_ag_patcher::constants::{REPOSITORY_URL, VERSION};
use open_ag_patcher::ide::discovery::{
    check_ag_version, find_install_root, find_main_js, resolve_target_path,
};
use open_ag_patcher::ide::patcher as ide_patcher;
use open_ag_patcher::interaction::{Interaction, LogLevel, OpReport};
use open_ag_patcher::manager::discovery::{
    find_manager_binary, get_antigravity_version, resolve_manager_path,
};
use open_ag_patcher::manager::patcher as manager_patcher;
use open_ag_patcher::utils::captcha::generate_math_captcha;
use open_ag_patcher::utils::file::{file_size, format_bytes};
use open_ag_patcher::utils::update::{
    UpdateResult, check_for_updates, get_last_update_result,
};
use open_ag_patcher::vscode::discovery::{
    describe_gemini_binary_path, find_extension_js, find_gemini_antigravity_binary,
    resolve_extension_path,
};
use open_ag_patcher::vscode::patcher as vscode_patcher;

const BG: u32 = 0x0b0f17;
const PANEL: u32 = 0x121826;
const PANEL_2: u32 = 0x171f30;
const BORDER: u32 = 0x263149;
const TEXT: u32 = 0xe5e7eb;
const MUTED: u32 = 0x94a3b8;
const GREEN: u32 = 0x30d158;
const BLUE: u32 = 0x38bdf8;
const YELLOW: u32 = 0xfacc15;
const RED: u32 = 0xf87171;

enum WorkerEvent {
    Log(LogLevel, String),
    Confirm {
        question: String,
        reply: Sender<bool>,
    },
    Captcha {
        message: String,
        reply: Sender<bool>,
    },
    Finished {
        report: Option<OpReport>,
    },
    UpdateDone(UpdateResult),
}

struct ChannelInteraction {
    tx: Sender<WorkerEvent>,
}

impl Interaction for ChannelInteraction {
    fn log(&self, level: LogLevel, message: &str) {
        let _ = self.tx.send_blocking(WorkerEvent::Log(level, message.to_string()));
    }

    fn confirm(&self, question: &str) -> bool {
        let (reply_tx, reply_rx) = async_channel::bounded(1);
        if self
            .tx
            .send_blocking(WorkerEvent::Confirm {
                question: question.to_string(),
                reply: reply_tx,
            })
            .is_err()
        {
            return false;
        }
        reply_rx.recv_blocking().unwrap_or(false)
    }

    fn confirm_with_captcha(&self, message: &str) -> bool {
        let (reply_tx, reply_rx) = async_channel::bounded(1);
        if self
            .tx
            .send_blocking(WorkerEvent::Captcha {
                message: message.to_string(),
                reply: reply_tx,
            })
            .is_err()
        {
            return false;
        }
        reply_rx.recv_blocking().unwrap_or(false)
    }
}

#[derive(Clone)]
struct TargetCard {
    path_display: String,
    found: bool,
    patched: bool,
    version: String,
    size: String,
    unreadable: bool,
}

impl TargetCard {
    fn empty() -> Self {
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
enum PathKind {
    Ide,
    Manager,
    Agy,
    VscodeJs,
    VscodeAgy,
}

impl PathKind {
    fn title(&self) -> &'static str {
        match self {
            PathKind::Ide => "Antigravity IDE",
            PathKind::Manager => "Antigravity 2.0",
            PathKind::Agy => "Antigravity CLI",
            PathKind::VscodeJs => "VS Code extension.js",
            PathKind::VscodeAgy => "VS Code agy binary",
        }
    }

    fn prompt(&self) -> &'static str {
        match self {
            PathKind::Ide => "Enter folder or main.js path for Antigravity IDE.",
            PathKind::Manager => "Enter app folder or language_server binary path.",
            PathKind::Agy => "Enter agy / agy.exe path or folder.",
            PathKind::VscodeJs => "Enter extension.js, extension folder, or extensions root.",
            PathKind::VscodeAgy => "Enter agy/antigravity binary path from ~/.gemini/bin.",
        }
    }

    fn example(&self) -> String {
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

struct LogEntry {
    level: LogLevel,
    text: String,
}

enum Modal {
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

struct AppView {
    ide: TargetCard,
    manager: TargetCard,
    agy: TargetCard,
    vscode: TargetCard,
    vscode_agy: TargetCard,
    main_js_path: Option<PathBuf>,
    manager_path: Option<PathBuf>,
    agy_path: Option<PathBuf>,
    vscode_path: Option<PathBuf>,
    vscode_agy_path: Option<PathBuf>,
    logs: Vec<LogEntry>,
    report: Option<OpReport>,
    modal: Option<Modal>,
    busy: bool,
    update_checking: bool,
    update_result: Option<UpdateResult>,
    input_focus: FocusHandle,
    focus_input_next: bool,
    started_at: Instant,
}

impl AppView {
    fn new(window: &mut Window, cx: &mut Context<Self>, initial_arg: Option<String>) -> Self {
        let mut main_js_path: Option<PathBuf> = None;
        let mut manager_path: Option<PathBuf> = None;
        let mut agy_path: Option<PathBuf> = None;

        if let Some(arg) = initial_arg {
            if let Some(ide) = resolve_target_path(&arg) {
                if ide.is_dir() {
                    main_js_path = find_main_js(&ide);
                } else if ide.is_file() && ide.ends_with("main.js") {
                    main_js_path = Some(ide);
                }
            }
            if main_js_path.is_none() {
                if let Some(mgr) = resolve_manager_path(&arg) {
                    if mgr.is_file() {
                        manager_path = Some(mgr);
                    }
                }
            }
            if main_js_path.is_none() && manager_path.is_none() {
                if let Some(agy) = resolve_agy_path(&arg) {
                    if agy.is_file() {
                        agy_path = Some(agy);
                    }
                }
            }
        }

        if main_js_path.is_none() {
            if let Ok(cwd) = std::env::current_dir() {
                let local = cwd.join("main.js");
                if local.exists() {
                    main_js_path = Some(local);
                }
            }
        }
        if main_js_path.is_none() && manager_path.is_none() && agy_path.is_none() {
            if let Some(root) = find_install_root() {
                main_js_path = find_main_js(&root);
            }
            manager_path = find_manager_binary();
            agy_path = find_agy_binary();
        }
        let vscode_path = find_extension_js();
        let vscode_agy_path = find_gemini_antigravity_binary();

        let input_focus = cx.focus_handle();
        let mut view = Self {
            ide: TargetCard::empty(),
            manager: TargetCard::empty(),
            agy: TargetCard::empty(),
            vscode: TargetCard::empty(),
            vscode_agy: TargetCard::empty(),
            main_js_path,
            manager_path,
            agy_path,
            vscode_path,
            vscode_agy_path,
            logs: Vec::new(),
            report: None,
            modal: None,
            busy: false,
            update_checking: false,
            update_result: get_last_update_result(),
            input_focus,
            focus_input_next: false,
            started_at: Instant::now(),
        };
        view.push_log(
            LogLevel::Info,
            &format!("Open AG Patcher v{VERSION} — Rust + GPUI"),
        );
        view.refresh_cards();
        #[cfg(unix)]
        if !open_ag_patcher::utils::admin::is_admin() {
            view.push_log(
                LogLevel::Warn,
                "Root access is not active. If writing fails, re-run the patcher with sudo.",
            );
        }
        view.start_update_check(cx, true);
        window.focus(&view.input_focus, cx);
        view
    }

    fn push_log(&mut self, level: LogLevel, text: &str) {
        self.logs.insert(
            0,
            LogEntry {
                level,
                text: text.to_string(),
            },
        );
        if self.logs.len() > 400 {
            self.logs.truncate(400);
        }
    }

    fn refresh_cards(&mut self) {
        self.ide = build_ide_card(self.main_js_path.as_deref());
        self.manager = build_manager_card(self.manager_path.as_deref());
        self.agy = build_agy_card(self.agy_path.as_deref());
        self.vscode = build_vscode_card(self.vscode_path.as_deref());
        self.vscode_agy = build_agy_card(self.vscode_agy_path.as_deref());
    }

    fn spawn_worker<F>(&mut self, cx: &mut Context<Self>, job: F)
    where
        F: FnOnce(&ChannelInteraction) -> Option<OpReport> + Send + 'static,
    {
        if self.busy {
            return;
        }
        self.busy = true;
        self.report = None;
        let (tx, rx) = async_channel::unbounded::<WorkerEvent>();
        let worker_tx = tx.clone();
        std::thread::spawn(move || {
            let interaction = ChannelInteraction { tx: worker_tx.clone() };
            let report = job(&interaction);
            let _ = worker_tx.send_blocking(WorkerEvent::Finished { report });
        });
        self.spawn_event_receiver(cx, rx);
    }

    fn spawn_event_receiver(&mut self, cx: &mut Context<Self>, rx: Receiver<WorkerEvent>) {
        cx.spawn(async move |this, cx| {
            while let Ok(event) = rx.recv().await {
                let finished = matches!(event, WorkerEvent::Finished { .. });
                let _ = this.update(cx, |this, cx| {
                    this.handle_worker_event(event, cx);
                });
                if finished {
                    break;
                }
            }
        })
        .detach();
    }

    fn handle_worker_event(&mut self, event: WorkerEvent, cx: &mut Context<Self>) {
        match event {
            WorkerEvent::Log(level, text) => self.push_log(level, &text),
            WorkerEvent::Confirm { question, reply } => {
                self.modal = Some(Modal::Confirm { question, reply });
            }
            WorkerEvent::Captcha { message, reply } => {
                let (question, expected) = generate_math_captcha();
                self.modal = Some(Modal::Captcha {
                    message,
                    question,
                    expected,
                    answer: String::new(),
                    error: None,
                    reply,
                });
                self.focus_input_next = true;
            }
            WorkerEvent::Finished { report } => {
                self.busy = false;
                if let Some(r) = report {
                    self.report = Some(r);
                }
                self.refresh_cards();
            }
            WorkerEvent::UpdateDone(result) => {
                self.update_checking = false;
                self.update_result = Some(result);
            }
        }
        cx.notify();
    }

    fn start_update_check(&mut self, cx: &mut Context<Self>, silent: bool) {
        if self.update_checking {
            return;
        }
        self.update_checking = true;
        let (tx, rx) = async_channel::unbounded::<WorkerEvent>();
        let worker_tx = tx.clone();
        std::thread::spawn(move || {
            let interaction = ChannelInteraction {
                tx: worker_tx.clone(),
            };
            check_for_updates(&interaction, silent, 5);
            let result = get_last_update_result().unwrap_or(UpdateResult::NetworkError);
            let _ = worker_tx.send_blocking(WorkerEvent::UpdateDone(result));
        });
        let rx_log = rx.clone();
        cx.spawn(async move |this, cx| {
            while let Ok(event) = rx_log.recv().await {
                let done = matches!(event, WorkerEvent::UpdateDone(_));
                let _ = this.update(cx, |this, cx| {
                    this.handle_worker_event(event, cx);
                });
                if done {
                    break;
                }
            }
        })
        .detach();
    }

    fn ensure_discovered(&mut self) {
        if self.vscode_path.is_none() {
            self.vscode_path = find_extension_js();
        }
        if self.vscode_agy_path.is_none() {
            self.vscode_agy_path = find_gemini_antigravity_binary();
        }
    }

    fn on_patch_ide(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let Some(path) = self.main_js_path.clone() else {
            self.push_log(
                LogLevel::Warn,
                "Antigravity IDE path is not set. Select a custom path first.",
            );
            self.open_custom_path(PathKind::Ide, cx);
            return;
        };
        if !path.is_file() {
            self.push_log(LogLevel::Error, "Antigravity IDE main.js not found at saved path.");
            self.open_custom_path(PathKind::Ide, cx);
            return;
        }
        self.spawn_worker(cx, move |ui| ide_patcher::do_patch(&path, ui));
    }

    fn on_restore_ide(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.main_js_path.clone() else {
            self.push_log(
                LogLevel::Error,
                "Antigravity IDE path is not set. Please select custom path first.",
            );
            cx.notify();
            return;
        };
        self.spawn_worker(cx, move |ui| ide_patcher::do_restore(&path, ui));
    }

    fn on_patch_manager(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let Some(path) = self.manager_path.clone() else {
            self.push_log(
                LogLevel::Warn,
                "Antigravity 2.0 path is not set. Select a custom path first.",
            );
            self.open_custom_path(PathKind::Manager, cx);
            return;
        };
        if !path.is_file() {
            self.push_log(LogLevel::Error, "Antigravity 2.0 language_server not found.");
            self.open_custom_path(PathKind::Manager, cx);
            return;
        }
        self.spawn_worker(cx, move |ui| manager_patcher::do_patch_manager(&path, ui));
    }

    fn on_restore_manager(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.manager_path.clone() else {
            self.push_log(
                LogLevel::Error,
                "Antigravity 2.0 path is not set. Please select custom path first.",
            );
            cx.notify();
            return;
        };
        self.spawn_worker(cx, move |ui| manager_patcher::do_restore_manager(&path, ui));
    }

    fn on_patch_agy(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let Some(path) = self.agy_path.clone() else {
            self.push_log(
                LogLevel::Warn,
                "Antigravity CLI path is not set. Select a custom path first.",
            );
            self.open_custom_path(PathKind::Agy, cx);
            return;
        };
        if !path.is_file() {
            self.push_log(LogLevel::Error, "Antigravity CLI binary not found.");
            self.open_custom_path(PathKind::Agy, cx);
            return;
        }
        self.spawn_worker(cx, move |ui| agy_patcher::do_patch_agy(&path, ui));
    }

    fn on_restore_agy(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.agy_path.clone() else {
            self.push_log(
                LogLevel::Error,
                "Antigravity CLI path is not set. Please select custom path first.",
            );
            cx.notify();
            return;
        };
        self.spawn_worker(cx, move |ui| agy_patcher::do_restore_agy(&path, ui));
    }

    fn on_patch_vscode(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.ensure_discovered();
        let mut vscode = self.vscode_path.clone();
        let mut agy = self.vscode_agy_path.clone();
        self.spawn_worker(cx, move |ui| {
            vscode_patcher::do_patch_vscode_flow(&mut vscode, &mut agy, ui);
            None
        });
    }

    fn on_restore_vscode(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.vscode_path.clone() else {
            self.push_log(
                LogLevel::Error,
                "Antigravity VS Code extension path is not set. Please select custom path first.",
            );
            cx.notify();
            return;
        };
        self.spawn_worker(cx, move |ui| vscode_patcher::do_restore_vscode(&path, ui));
    }

    fn on_check_updates(&mut self, cx: &mut Context<Self>) {
        if self.update_checking {
            return;
        }
        self.start_update_check(cx, false);
        cx.notify();
    }

    fn on_open_repo(&mut self, cx: &mut Context<Self>) {
        let _ = open::that(REPOSITORY_URL);
        self.push_log(LogLevel::Ok, &format!("Opening: {REPOSITORY_URL}"));
        cx.notify();
    }

    fn open_custom_path(&mut self, kind: PathKind, cx: &mut Context<Self>) {
        self.modal = Some(Modal::CustomPath {
            kind,
            input: String::new(),
            error: None,
        });
        self.focus_input_next = true;
        cx.notify();
    }

    fn submit_custom_path(&mut self, cx: &mut Context<Self>) {
        let Some(Modal::CustomPath { kind, input, .. }) = self.modal.as_ref() else {
            return;
        };
        let kind = *kind;
        let raw = input.trim().to_string();
        if raw.is_empty() {
            if let Some(Modal::CustomPath { error, .. }) = self.modal.as_mut() {
                *error = Some("Path is empty.".into());
            }
            cx.notify();
            return;
        }
        let resolved = match kind {
            PathKind::Ide => resolve_target_path(&raw).map(|p| {
                if p.is_dir() {
                    find_main_js(&p)
                } else {
                    Some(p)
                }
            }).flatten(),
            PathKind::Manager => resolve_manager_path(&raw),
            PathKind::Agy | PathKind::VscodeAgy => resolve_agy_path(&raw),
            PathKind::VscodeJs => resolve_extension_path(&raw),
        };
        match resolved {
            Some(path) if path.exists() => {
                match kind {
                    PathKind::Ide => {
                        if path.is_file() {
                            self.main_js_path = Some(path.clone());
                            self.push_log(
                                LogLevel::Ok,
                                &format!("Antigravity IDE path updated: {}", path.display()),
                            );
                        } else {
                            if let Some(Modal::CustomPath { error, .. }) = self.modal.as_mut() {
                                *error = Some("Could not find main.js in this path.".into());
                            }
                            cx.notify();
                            return;
                        }
                    }
                    PathKind::Manager => {
                        self.manager_path = Some(path.clone());
                        self.push_log(
                            LogLevel::Ok,
                            &format!("Antigravity 2.0 path updated: {}", path.display()),
                        );
                    }
                    PathKind::Agy => {
                        self.agy_path = Some(path.clone());
                        self.push_log(
                            LogLevel::Ok,
                            &format!("Antigravity CLI path updated: {}", path.display()),
                        );
                    }
                    PathKind::VscodeJs => {
                        self.vscode_path = Some(path.clone());
                        self.push_log(
                            LogLevel::Ok,
                            &format!("VS Code extension path updated: {}", path.display()),
                        );
                    }
                    PathKind::VscodeAgy => {
                        self.vscode_agy_path = Some(path.clone());
                        self.push_log(
                            LogLevel::Ok,
                            &format!("VS Code agy binary path updated: {}", path.display()),
                        );
                    }
                }
                self.modal = None;
                self.refresh_cards();
            }
            _ => {
                if let Some(Modal::CustomPath { error, .. }) = self.modal.as_mut() {
                    *error = Some(format!("Could not resolve a valid {} target.", kind.title()));
                }
            }
        }
        cx.notify();
    }

    fn close_modal(&mut self, cx: &mut Context<Self>) {
        self.modal = None;
        cx.notify();
    }

    fn handle_input_key(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        match key {
            "escape" => {
                if let Some(Modal::Captcha { reply, .. }) = self.modal.take() {
                    let _ = reply.send_blocking(false);
                }
                cx.notify();
            }
            "enter" => match self.modal.as_ref() {
                Some(Modal::CustomPath { .. }) => self.submit_custom_path(cx),
                Some(Modal::Captcha { .. }) => self.submit_captcha(cx),
                _ => {}
            },
            "backspace" => {
                match self.modal.as_mut() {
                    Some(Modal::CustomPath { input, .. }) => {
                        input.pop();
                    }
                    Some(Modal::Captcha { answer, .. }) => {
                        answer.pop();
                    }
                    _ => {}
                }
                cx.notify();
            }
            "v" if modifiers.control || modifiers.platform => {
                if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    let clean = text.replace(['\r', '\n'], " ");
                    match self.modal.as_mut() {
                        Some(Modal::CustomPath { input, .. }) => input.push_str(&clean),
                        Some(Modal::Captcha { answer, .. }) => answer.push_str(&clean),
                        _ => {}
                    }
                    cx.notify();
                }
            }
            _ => {
                if let Some(ch) = event.keystroke.key_char.as_ref() {
                    if !modifiers.control && !modifiers.alt && !modifiers.platform {
                        match self.modal.as_mut() {
                            Some(Modal::CustomPath { input, .. }) => input.push_str(ch.as_ref()),
                            Some(Modal::Captcha { answer, .. }) => answer.push_str(ch.as_ref()),
                            _ => {}
                        }
                        cx.notify();
                    }
                }
            }
        }
    }

    fn submit_captcha(&mut self, cx: &mut Context<Self>) {
        let outcome = match self.modal.as_ref() {
            Some(Modal::Captcha {
                answer,
                expected,
                reply,
                ..
            }) => {
                let a = answer.trim();
                if a.is_empty() {
                    Some((Some(reply.clone()), false))
                } else if a == expected {
                    Some((Some(reply.clone()), true))
                } else {
                    None
                }
            }
            _ => None,
        };
        if let Some((Some(reply), ok)) = outcome {
            let _ = reply.send_blocking(ok);
            self.modal = None;
        } else if let Some(Modal::Captcha {
            question,
            expected,
            answer,
            error,
            ..
        }) = self.modal.as_mut()
        {
            let (q, e) = generate_math_captcha();
            *question = q;
            *expected = e;
            answer.clear();
            *error = Some("Incorrect answer. Try again with a new CAPTCHA.".into());
        }
        cx.notify();
    }

    fn render_header(&self, cx: &mut Context<Self>) -> Div {
        let status = match &self.update_result {
            Some(UpdateResult::UpdateAvailable { tag, .. }) => {
                (format!("Update available: {tag}"), YELLOW)
            }
            Some(UpdateResult::UpToDate) => (format!("Up to date · v{VERSION}"), GREEN),
            Some(UpdateResult::NetworkError) => ("Update check failed — VPN recommended".into(), YELLOW),
            None => (
                if self.update_checking {
                    "Checking updates...".into()
                } else {
                    "Not checked".into()
                },
                MUTED,
            ),
        };
        let update_label = if self.update_checking {
            "Checking..."
        } else {
            "Check updates"
        };
        div()
            .flex()
            .items_center()
            .justify_between()
            .px_6()
            .py_4()
            .border_b_1()
            .border_color(rgb(BORDER))
            .bg(rgb(PANEL))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_2xl()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(TEXT))
                                    .child("Open AG Patcher"),
                            )
                            .child(
                                pill(&format!("v{VERSION}"), GREEN, 0x12291a),
                            )
                            .child(pill(&status.0, status.1, 0x1b2233)),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(MUTED))
                            .child("Region bypass for Antigravity · Clean · No keys · No telemetry"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        button("btn-update", update_label, BLUE)
                            .on_click(cx.listener(|this, _, _, cx| this.on_check_updates(cx))),
                    )
                    .child(
                        button("btn-repo", "GitHub", 0x334155)
                            .on_click(cx.listener(|this, _, _, cx| this.on_open_repo(cx))),
                    )
                    .child(
                        button("btn-about", "About", 0x334155)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.modal = Some(Modal::About);
                                cx.notify();
                            })),
                    ),
            )
    }

    fn render_card(
        &self,
        cx: &mut Context<Self>,
        title: &'static str,
        subtitle: &'static str,
        card: TargetCard,
        patch_action: usize,
        restore_action: usize,
        path_kind: PathKind,
    ) -> Div {
        let status_text = if !card.found {
            "Not found".to_string()
        } else if card.unreadable {
            "Unreadable".to_string()
        } else if card.patched {
            "Already patched".to_string()
        } else {
            "Not patched".to_string()
        };
        let status_color = if !card.found || card.unreadable {
            RED
        } else if card.patched {
            YELLOW
        } else {
            GREEN
        };
        let found_badge = if card.found { "FOUND" } else { "MISSING" };
        let found_color = if card.found { GREEN } else { RED };
        let actions_disabled = self.busy;
        let (patch_id, restore_id, path_id) = match patch_action {
            0 => ("ide-patch", "ide-restore", "ide-path"),
            1 => ("mgr-patch", "mgr-restore", "mgr-path"),
            2 => ("agy-patch", "agy-restore", "agy-path"),
            _ => ("vsc-patch", "vsc-restore", "vsc-path"),
        };
        let mut patch_btn = button(patch_id, "Patch", if actions_disabled { 0x2b4a34 } else { GREEN })
            .on_click(cx.listener(move |this, _, _, cx| match patch_action {
                0 => this.on_patch_ide(cx),
                1 => this.on_patch_manager(cx),
                2 => this.on_patch_agy(cx),
                _ => this.on_patch_vscode(cx),
            }));
        let mut restore_btn = button(restore_id, "Restore", 0x4b3f1a)
            .on_click(cx.listener(move |this, _, _, cx| match restore_action {
                0 => this.on_restore_ide(cx),
                1 => this.on_restore_manager(cx),
                2 => this.on_restore_agy(cx),
                _ => this.on_restore_vscode(cx),
            }));
        let mut path_btn = button(path_id, "Set path", 0x1e293b)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.open_custom_path(path_kind, cx);
            }));
        if actions_disabled {
            patch_btn = patch_btn.opacity(0.6);
            restore_btn = restore_btn.opacity(0.6);
            path_btn = path_btn.opacity(0.6);
        }

        div()
            .flex()
            .flex_col()
            .gap_3()
            .w_full()
            .p_4()
            .rounded_lg()
            .border_1()
            .border_color(rgb(if card.found { BORDER } else { 0x3a2430 }))
            .bg(rgb(PANEL))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(TEXT))
                                    .child(title),
                            )
                            .child(div().text_xs().text_color(rgb(MUTED)).child(subtitle)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(pill(found_badge, found_color, 0x1b2233))
                            .child(pill(&status_text, status_color, 0x1b2233)),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(if card.found { BLUE } else { MUTED }))
                    .child(card.path_display.clone())
                    .child(
                        div()
                            .mt_1()
                            .flex()
                            .gap_4()
                            .text_xs()
                            .text_color(rgb(MUTED))
                            .child(if card.size.is_empty() {
                                "Size: —".to_string()
                            } else {
                                format!("Size: {}", card.size)
                            })
                            .child(if card.version.is_empty() {
                                "Version: not detected".to_string()
                            } else {
                                format!("Version: {}", card.version)
                            }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(patch_btn)
                    .child(restore_btn)
                    .child(path_btn),
            )
    }

    fn render_modal(&self, cx: &mut Context<Self>) -> Option<Div> {
        let modal = self.modal.as_ref()?;
        let card = match modal {
            Modal::Confirm { question, reply } => {
                let reply_yes = reply.clone();
                let reply_no = reply.clone();
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .p_6()
                    .w(px(520.))
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(BORDER))
                    .bg(rgb(PANEL_2))
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(TEXT))
                            .child("Confirmation"),
                    )
                    .child(div().text_sm().text_color(rgb(TEXT)).child(question.clone()))
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap_2()
                            .child(
                                button("modal-no", "No", 0x334155)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let _ = reply_no.send_blocking(false);
                                        this.close_modal(cx);
                                    })),
                            )
                            .child(
                                button("modal-yes", "Yes", GREEN)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let _ = reply_yes.send_blocking(true);
                                        this.close_modal(cx);
                                    })),
                            ),
                    )
            }
            Modal::Captcha {
                message,
                question,
                answer,
                error,
                ..
            } => div()
                .flex()
                .flex_col()
                .gap_3()
                .p_6()
                .w(px(560.))
                .rounded_lg()
                .border_1()
                .border_color(rgb(YELLOW))
                .bg(rgb(PANEL_2))
                .child(
                    div()
                        .text_lg()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(YELLOW))
                        .child("CAPTCHA required"),
                )
                .child(div().text_sm().text_color(rgb(TEXT)).child(message.clone()))
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(MUTED))
                        .child("Solve the math expression. Leave empty to cancel."),
                )
                .child(
                    div()
                        .text_xl()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(BLUE))
                        .child(format!("{question}")),
                )
                .child(self.render_text_input(
                    "captcha-input",
                    &format!("{answer}▌"),
                    answer.is_empty(),
                    cx,
                ))
                .child(if let Some(err) = error {
                    div().text_xs().text_color(rgb(RED)).child(err.clone())
                } else {
                    div()
                })
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .gap_2()
                        .child(
                            button("captcha-cancel", "Cancel", 0x334155)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(Modal::Captcha { reply, .. }) = this.modal.take() {
                                        let _ = reply.send_blocking(false);
                                    }
                                    cx.notify();
                                })),
                        )
                        .child(
                            button("captcha-submit", "Submit", GREEN)
                                .on_click(cx.listener(|this, _, _, cx| this.submit_captcha(cx))),
                        ),
                ),
            Modal::CustomPath {
                kind,
                input,
                error,
            } => div()
                .flex()
                .flex_col()
                .gap_3()
                .p_6()
                .w(px(680.))
                .rounded_lg()
                .border_1()
                .border_color(rgb(BORDER))
                .bg(rgb(PANEL_2))
                .child(
                    div()
                        .text_lg()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(TEXT))
                        .child("Select custom path"),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(
                            button("kind-ide", "Antigravity IDE", if *kind == PathKind::Ide { BLUE } else { 0x334155 })
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(Modal::CustomPath { kind, .. }) = this.modal.as_mut() {
                                        *kind = PathKind::Ide;
                                    }
                                    cx.notify();
                                })),
                        )
                        .child(
                            button("kind-mgr", "Antigravity 2.0", if *kind == PathKind::Manager { BLUE } else { 0x334155 })
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(Modal::CustomPath { kind, .. }) = this.modal.as_mut() {
                                        *kind = PathKind::Manager;
                                    }
                                    cx.notify();
                                })),
                        )
                        .child(
                            button("kind-agy", "Antigravity CLI", if *kind == PathKind::Agy { BLUE } else { 0x334155 })
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(Modal::CustomPath { kind, .. }) = this.modal.as_mut() {
                                        *kind = PathKind::Agy;
                                    }
                                    cx.notify();
                                })),
                        )
                        .child(
                            button("kind-vsjs", "VS Code JS", if *kind == PathKind::VscodeJs { BLUE } else { 0x334155 })
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(Modal::CustomPath { kind, .. }) = this.modal.as_mut() {
                                        *kind = PathKind::VscodeJs;
                                    }
                                    cx.notify();
                                })),
                        )
                        .child(
                            button("kind-vsagy", "VS Code agy", if *kind == PathKind::VscodeAgy { BLUE } else { 0x334155 })
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(Modal::CustomPath { kind, .. }) = this.modal.as_mut() {
                                        *kind = PathKind::VscodeAgy;
                                    }
                                    cx.notify();
                                })),
                        ),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(TEXT))
                        .child(kind.prompt()),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(MUTED))
                        .child(format!("Example: {}", kind.example())),
                )
                .child(self.render_text_input(
                    "path-input",
                    &format!("{input}▌"),
                    input.is_empty(),
                    cx,
                ))
                .child(if let Some(err) = error {
                    div().text_xs().text_color(rgb(RED)).child(err.clone())
                } else {
                    div()
                })
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .gap_2()
                        .child(
                            button("path-cancel", "Cancel", 0x334155)
                                .on_click(cx.listener(|this, _, _, cx| this.close_modal(cx))),
                        )
                        .child(
                            button("path-save", "Apply path", GREEN)
                                .on_click(cx.listener(|this, _, _, cx| this.submit_custom_path(cx))),
                        ),
                ),
            Modal::About => div()
                .flex()
                .flex_col()
                .gap_3()
                .p_6()
                .w(px(620.))
                .rounded_lg()
                .border_1()
                .border_color(rgb(BORDER))
                .bg(rgb(PANEL_2))
                .child(
                    div()
                        .text_lg()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(BLUE))
                        .child("Open AG Patcher"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(TEXT))
                        .child("Open-source region lock bypass tool for Antigravity products:"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(MUTED))
                        .child("Antigravity IDE, Antigravity 2.0 (language_server), Antigravity CLI (agy) and the Google Antigravity VS Code extension."),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(GREEN))
                        .child("• Antigravity IDE patch — main.js isGoogleInternal bypass"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(GREEN))
                        .child("• Antigravity 2.0 patch — language_server binary patch"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(GREEN))
                        .child("• Antigravity CLI patch — agy eligibility check bypass"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(GREEN))
                        .child("• VS Code extension patch — extension.js + downloaded agy binary"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(YELLOW))
                        .child("Author: AvenCores · Telegram: t.me/avencoresyt · Chat: t.me/avencoreschat"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(MUTED))
                        .child("YouTube: youtube.com/@avencores · VK: vk.ru/avencoresreuploads · Dzen: dzen.ru/avencores"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(MUTED))
                        .child("Support author SBER: 2202 2050 1464 4675"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(MUTED))
                        .child("GPL-3.0 License · Based on eligibility-antigravity-patcher (MIT) and ag-unblock-rs (GPL-3.0)"),
                )
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .child(
                            button("about-close", "Close", GREEN)
                                .on_click(cx.listener(|this, _, _, cx| this.close_modal(cx))),
                        ),
                ),
        };
        Some(card)
    }

    fn render_text_input(
        &self,
        id: &'static str,
        text: &str,
        empty: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let _ = empty;
        div()
            .id(id)
            .track_focus(&self.input_focus)
            .on_key_down(cx.listener(Self::handle_input_key))
            .on_click(cx.listener(|this, _, window, cx| {
                window.focus(&this.input_focus, cx);
                cx.notify();
            }))
            .w_full()
            .min_h(px(40.))
            .px_3()
            .py_2()
            .rounded_md()
            .border_1()
            .border_color(rgb(BORDER))
            .focus(|style| style.border_color(rgb(BLUE)))
            .bg(rgb(0x0f1624))
            .text_color(rgb(TEXT))
            .child(text.to_string())
    }
}

impl Render for AppView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.focus_input_next {
            self.focus_input_next = false;
            window.focus(&self.input_focus, cx);
        }
        let ide = self.ide.clone();
        let manager = self.manager.clone();
        let agy = self.agy.clone();
        let vscode = self.vscode.clone();
        let vscode_agy = self.vscode_agy.clone();
        let busy_note = if self.busy {
            "Working... please wait"
        } else {
            "Ready"
        };

        let left_column = div()
            .flex()
            .flex_col()
            .gap_3()
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(MUTED))
                            .child("TARGETS"),
                    )
                    .child(pill(busy_note, if self.busy { YELLOW } else { GREEN }, 0x1b2233)),
            )
            .child(self.render_card(
                cx,
                "Antigravity IDE",
                "main.js · isGoogleInternal bypass",
                ide,
                0,
                0,
                PathKind::Ide,
            ))
            .child(self.render_card(
                cx,
                "Antigravity 2.0",
                "language_server · literal patch",
                manager,
                1,
                1,
                PathKind::Manager,
            ))
            .child(self.render_card(
                cx,
                "Antigravity CLI (agy)",
                "agy/agy.exe · eligibility check bypass",
                agy,
                2,
                2,
                PathKind::Agy,
            ))
            .child(self.render_card(
                cx,
                "Antigravity VS Code Extension",
                "extension.js + ~/.gemini/bin binary",
                vscode,
                3,
                3,
                PathKind::VscodeJs,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .p_4()
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(BORDER))
                    .bg(rgb(PANEL))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(TEXT))
                                    .child("VS Code downloaded binary (agy)"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(if vscode_agy.found { BLUE } else { MUTED }))
                                    .child(vscode_agy.path_display.clone()),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(MUTED))
                                    .child(format!(
                                        "Expected: {} · {}",
                                        describe_gemini_binary_path(),
                                        if vscode_agy.found {
                                            if vscode_agy.patched { "Already patched" } else { "Not patched" }
                                        } else {
                                            "Not found"
                                        }
                                    )),
                            ),
                    )
                    .child(
                        button("vsagy-path", "Set path", 0x1e293b)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_custom_path(PathKind::VscodeAgy, cx);
                            })),
                    ),
            );

        let logs_panel = div()
            .flex()
            .flex_col()
            .gap_2()
            .w(px(430.))
            .flex_none()
            .h_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(MUTED))
                            .child("OUTPUT"),
                    )
                    .child(
                        button("clear-logs", "Clear", 0x1e293b)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.logs.clear();
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id("report-panel")
                            .when(self.report.is_some(), |el| {
                                if let Some(report) = &self.report {
                                    let mut col = div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .p_3()
                                        .rounded_lg()
                                        .border_1()
                                        .border_color(rgb(if report.success { GREEN } else { RED }))
                                        .bg(rgb(PANEL))
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(if report.success { GREEN } else { RED }))
                                                .child(report.title.clone()),
                                        );
                                    for (k, v) in &report.rows {
                                        col = col.child(
                                            div()
                                                .flex()
                                                .justify_between()
                                                .gap_3()
                                                .text_xs()
                                                .child(
                                                    div().text_color(rgb(MUTED)).child(k.clone()),
                                                )
                                                .child(
                                                    div().text_color(rgb(BLUE)).child(v.clone()),
                                                ),
                                        );
                                    }
                                    el.child(col)
                                } else {
                                    el
                                }
                            }),
                    )
                    .child(
                        div()
                            .id("logs")
                            .flex()
                            .flex_col()
                            .gap_1()
                            .flex_1()
                            .min_h_0()
                            .overflow_scroll()
                            .p_3()
                            .rounded_lg()
                            .border_1()
                            .border_color(rgb(BORDER))
                            .bg(rgb(PANEL))
                            .children(self.logs.iter().map(|entry| {
                                let color = match entry.level {
                                    LogLevel::Info => BLUE,
                                    LogLevel::Hint => MUTED,
                                    LogLevel::Ok => GREEN,
                                    LogLevel::Warn => YELLOW,
                                    LogLevel::Error => RED,
                                    LogLevel::Cancel => MUTED,
                                };
                                let prefix = match entry.level {
                                    LogLevel::Info => "[*]",
                                    LogLevel::Hint => "[i]",
                                    LogLevel::Ok => "[+]",
                                    LogLevel::Warn | LogLevel::Error => "[!]",
                                    LogLevel::Cancel => "[x]",
                                };
                                div()
                                    .text_xs()
                                    .text_color(rgb(color))
                                    .child(format!("{prefix} {}", entry.text))
                            })),
                    ),
            );

        let footer = div()
            .flex()
            .items_center()
            .justify_between()
            .px_6()
            .py_2()
            .border_t_1()
            .border_color(rgb(BORDER))
            .bg(rgb(PANEL))
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(MUTED))
                    .child("Patches are reversible — use Restore any time. Backups: .bak / .agybak / .vscodebak"),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(MUTED))
                    .child(format!(
                        "Session: {}s",
                        self.started_at.elapsed().as_secs()
                    )),
            );

        let modal_element = self.render_modal(cx);

        div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(BG))
            .text_color(rgb(TEXT))
            .child(self.render_header(cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .gap_4()
                    .p_5()
                    .child(
                        div()
                            .id("left-scroll")
                            .flex_1()
                            .min_w_0()
                            .overflow_scroll()
                            .pr_2()
                            .child(left_column),
                    )
                    .child(logs_panel),
            )
            .child(footer)
            .children(modal_element.map(|modal| {
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(rgba(0x000000cc))
                    .occlude()
                    .child(modal)
            }))
    }
}

fn pill(text: &str, fg: u32, bg: u32) -> Div {
    div()
        .px_2()
        .py_1()
        .rounded_full()
        .bg(rgb(bg))
        .text_xs()
        .text_color(rgb(fg))
        .child(text.to_string())
}

fn button(id: &'static str, label: &'static str, bg: u32) -> Stateful<Div> {
    let fg = if matches!(bg, GREEN | BLUE | YELLOW) {
        0x0b0f17
    } else {
        TEXT
    };
    div()
        .id(id)
        .px_3()
        .py_2()
        .rounded_md()
        .bg(rgb(bg))
        .text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(fg))
        .cursor_pointer()
        .hover(|style| style.opacity(0.9))
        .child(label)
}

fn build_ide_card(path: Option<&std::path::Path>) -> TargetCard {
    let Some(path) = path else {
        return TargetCard::empty();
    };
    let found = path.is_file();
    let mut card = TargetCard {
        path_display: path.display().to_string(),
        found,
        patched: false,
        version: String::new(),
        size: String::new(),
        unreadable: false,
    };
    if found {
        card.size = format_bytes(file_size(path));
        match std::fs::read_to_string(path) {
            Ok(content) => {
                card.patched = ide_patcher::is_already_patched(&content);
            }
            Err(_) => {
                card.unreadable = true;
            }
        }
        if let (_, Some(ver)) = check_ag_version(path) {
            card.version = ver;
        }
    }
    card
}

fn build_manager_card(path: Option<&std::path::Path>) -> TargetCard {
    let Some(path) = path else {
        return TargetCard::empty();
    };
    let found = path.is_file();
    let mut card = TargetCard {
        path_display: path.display().to_string(),
        found,
        patched: false,
        version: String::new(),
        size: String::new(),
        unreadable: false,
    };
    if found {
        card.size = format_bytes(file_size(path));
        card.patched = manager_patcher::is_already_patched(path);
        if let Some(ver) = get_antigravity_version(path) {
            card.version = ver;
        }
    }
    card
}

fn build_agy_card(path: Option<&std::path::Path>) -> TargetCard {
    let Some(path) = path else {
        return TargetCard::empty();
    };
    let found = path.is_file();
    let mut card = TargetCard {
        path_display: path.display().to_string(),
        found,
        patched: false,
        version: String::new(),
        size: String::new(),
        unreadable: false,
    };
    if found {
        card.size = format_bytes(file_size(path));
        card.patched = agy_patcher::is_already_patched(path);
    }
    card
}

fn build_vscode_card(path: Option<&std::path::Path>) -> TargetCard {
    let Some(path) = path else {
        return TargetCard::empty();
    };
    let found = path.is_file();
    let mut card = TargetCard {
        path_display: path.display().to_string(),
        found,
        patched: false,
        version: String::new(),
        size: String::new(),
        unreadable: false,
    };
    if found {
        card.size = format_bytes(file_size(path));
        match std::fs::read_to_string(path) {
            Ok(content) => card.patched = vscode_patcher::is_already_patched(&content),
            Err(_) => card.unreadable = true,
        }
    }
    card
}

#[cfg(not(any(windows, unix)))]
fn is_admin_platform() -> bool {
    true
}

fn main() {
    let initial_arg = std::env::args()
        .skip(1)
        .filter(|a| a != "--rollback" && a != "-r")
        .collect::<Vec<_>>()
        .join(" ");
    let initial_arg = if initial_arg.trim().is_empty() {
        None
    } else {
        Some(initial_arg.trim().to_string())
    };

    // На Windows автоматически запрашиваем повышение прав (UAC).
    #[cfg(windows)]
    {
        if std::env::var("SKIP_ELEVATION").ok().as_deref() != Some("1")
            && !open_ag_patcher::utils::admin::is_admin()
        {
            if open_ag_patcher::utils::admin::run_as_admin() {
                return;
            }
            eprintln!("[!] Could not elevate privileges. The patcher may fail to modify files.");
        }
    }

    application().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1240.), px(820.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some(format!("Open AG Patcher v{VERSION}").into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |window, cx| {
                let arg = initial_arg.clone();
                cx.new(|cx| AppView::new(window, cx, arg))
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
