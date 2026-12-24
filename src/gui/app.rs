use std::path::PathBuf;
use std::time::{Duration, Instant};

use async_channel::{Receiver, Sender};
use gpui::{ClipboardItem, Context, FocusHandle, KeyDownEvent, ScrollHandle, Window};

use open_ag_patcher::agy::discovery::{find_agy_binary, resolve_agy_path};
use open_ag_patcher::agy::patcher as agy_patcher;
use open_ag_patcher::constants::{GOIDA_VPN_URL, REPOSITORY_URL, SOURCEFORGE_FILES_URL, VERSION};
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
use open_ag_patcher::utils::update::{UpdateResult, check_for_updates, get_last_update_result};
use open_ag_patcher::vscode::discovery::{
    find_extension_js, find_gemini_antigravity_binary, resolve_extension_path,
};
use open_ag_patcher::vscode::patcher as vscode_patcher;

use crate::gui::constants::CARD_NUMBER_DIGITS;
use crate::gui::i18n::Lang;
use crate::gui::models::{LogEntry, Modal, PathKind, TargetCard};
use crate::gui::settings::{load_settings, save_settings};
use crate::gui::theme::{Theme, ThemeKind, lerp_theme};

const THEME_ANIM_SECS: f32 = 0.34;
const BOOT_ANIM_SECS: f32 = 0.42;
const LANG_FADE_OUT_SECS: f32 = 0.10;
const LANG_FADE_IN_SECS: f32 = 0.20;
pub(crate) const LOG_ANIM_SECS: f32 = 0.28;
const FRAME_MS: u64 = 16;

pub(crate) fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    1.0 - inv * inv * inv
}

struct ThemeTransition {
    from: Theme,
    started: Instant,
}

struct LangTransition {
    target: Lang,
    started: Instant,
    swapped: bool,
}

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
        let _ = self
            .tx
            .send_blocking(WorkerEvent::Log(level, message.to_string()));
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

pub struct AppView {
    pub(crate) ide: TargetCard,
    pub(crate) manager: TargetCard,
    pub(crate) agy: TargetCard,
    pub(crate) vscode: TargetCard,
    pub(crate) vscode_agy: TargetCard,
    pub(crate) main_js_path: Option<PathBuf>,
    pub(crate) manager_path: Option<PathBuf>,
    pub(crate) agy_path: Option<PathBuf>,
    pub(crate) vscode_path: Option<PathBuf>,
    pub(crate) vscode_agy_path: Option<PathBuf>,
    pub(crate) logs: Vec<LogEntry>,
    pub(crate) report: Option<OpReport>,
    pub(crate) modal: Option<Modal>,
    pub(crate) busy: bool,
    pub(crate) update_checking: bool,
    update_check_silent: bool,
    pub(crate) update_result: Option<UpdateResult>,
    pub(crate) input_focus: FocusHandle,
    pub(crate) focus_input_next: bool,
    pub(crate) started_at: Instant,
    pub(crate) lang: Lang,
    pub(crate) theme_kind: ThemeKind,
    pub(crate) about_copied: bool,
    pub(crate) copy_generation: u64,
    pub(crate) modal_seq: u64,
    pub(crate) targets_scroll: ScrollHandle,
    logs_anim_running: bool,
    theme_transition: Option<ThemeTransition>,
    theme_generation: u64,
    lang_transition: Option<LangTransition>,
    lang_generation: u64,
}

impl AppView {
    pub(crate) fn tr(&self, en: &'static str, ru: &'static str) -> &'static str {
        self.lang.tr(en, ru)
    }

    pub(crate) fn theme(&self) -> Theme {
        let target = self.theme_kind.theme();
        if let Some(transition) = &self.theme_transition {
            let t = (transition.started.elapsed().as_secs_f32() / THEME_ANIM_SECS).clamp(0.0, 1.0);
            if t < 1.0 {
                return lerp_theme(transition.from, target, ease_out_cubic(t));
            }
        }
        target
    }

    /// Combined opacity for the main window content: startup fade-in multiplied
    /// by the language-switch crossfade.
    pub(crate) fn content_opacity(&self) -> f32 {
        let boot_t =
            (self.started_at.elapsed().as_secs_f32() / BOOT_ANIM_SECS).clamp(0.0, 1.0);
        let boot = ease_out_cubic(boot_t);
        let lang = if let Some(transition) = &self.lang_transition {
            let elapsed = transition.started.elapsed().as_secs_f32();
            if elapsed < LANG_FADE_OUT_SECS {
                let t = (elapsed / LANG_FADE_OUT_SECS).clamp(0.0, 1.0);
                1.0 - t * t
            } else if elapsed < LANG_FADE_OUT_SECS + LANG_FADE_IN_SECS {
                let t =
                    ((elapsed - LANG_FADE_OUT_SECS) / LANG_FADE_IN_SECS).clamp(0.0, 1.0);
                ease_out_cubic(t)
            } else {
                1.0
            }
        } else {
            1.0
        };
        (boot * lang).clamp(0.0, 1.0)
    }

    /// Vertical slide (in pixels) paired with [`Self::content_opacity`].
    pub(crate) fn content_shift(&self) -> f32 {
        let boot_t =
            (self.started_at.elapsed().as_secs_f32() / BOOT_ANIM_SECS).clamp(0.0, 1.0);
        let mut shift = (1.0 - ease_out_cubic(boot_t)) * 10.0;
        if let Some(transition) = &self.lang_transition {
            let elapsed = transition.started.elapsed().as_secs_f32();
            if elapsed < LANG_FADE_OUT_SECS {
                let t = (elapsed / LANG_FADE_OUT_SECS).clamp(0.0, 1.0);
                shift -= t * t * 4.0;
            } else if elapsed < LANG_FADE_OUT_SECS + LANG_FADE_IN_SECS {
                let t =
                    ((elapsed - LANG_FADE_OUT_SECS) / LANG_FADE_IN_SECS).clamp(0.0, 1.0);
                shift += (1.0 - ease_out_cubic(t)) * 7.0;
            }
        }
        shift
    }

    fn start_boot_animation(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let total = Duration::from_secs_f32(BOOT_ANIM_SECS);
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(FRAME_MS))
                    .await;
                let mut done = false;
                let ok = this.update(cx, |this, cx| {
                    if this.started_at.elapsed() >= total {
                        done = true;
                    }
                    cx.notify();
                });
                if done || ok.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    pub(crate) fn set_lang(&mut self, lang: Lang, cx: &mut Context<Self>) {
        if self.lang == lang {
            if self
                .lang_transition
                .as_ref()
                .is_some_and(|t| t.target != lang)
            {
                self.lang_transition = None;
                self.lang_generation = self.lang_generation.wrapping_add(1);
                cx.notify();
            }
            return;
        }
        if self
            .lang_transition
            .as_ref()
            .is_some_and(|t| t.target == lang)
        {
            return;
        }
        if cx.reduce_motion() {
            self.lang_transition = None;
            self.lang_generation = self.lang_generation.wrapping_add(1);
            self.lang = lang;
            save_settings(self.lang, self.theme_kind);
            cx.notify();
            return;
        }
        self.lang_transition = Some(LangTransition {
            target: lang,
            started: Instant::now(),
            swapped: false,
        });
        self.lang_generation = self.lang_generation.wrapping_add(1);
        let generation = self.lang_generation;
        cx.spawn(async move |this, cx| {
            let total = Duration::from_secs_f32(LANG_FADE_OUT_SECS + LANG_FADE_IN_SECS);
            let swap_at = Duration::from_secs_f32(LANG_FADE_OUT_SECS);
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(FRAME_MS))
                    .await;
                let mut done = false;
                let ok = this.update(cx, |this, cx| {
                    if this.lang_generation != generation {
                        done = true;
                        return;
                    }
                    let Some(transition) = this.lang_transition.as_mut() else {
                        done = true;
                        return;
                    };
                    let elapsed = transition.started.elapsed();
                    let target = transition.target;
                    let mut swapped_now = false;
                    if !transition.swapped && elapsed >= swap_at {
                        transition.swapped = true;
                        swapped_now = true;
                    }
                    if swapped_now {
                        this.lang = target;
                        save_settings(this.lang, this.theme_kind);
                    }
                    if elapsed >= total {
                        this.lang_transition = None;
                        done = true;
                    }
                    cx.notify();
                });
                if done || ok.is_err() {
                    break;
                }
            }
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        let from = self.theme();
        self.theme_kind = self.theme_kind.toggled();
        save_settings(self.lang, self.theme_kind);
        self.theme_generation = self.theme_generation.wrapping_add(1);
        let generation = self.theme_generation;
        if cx.reduce_motion() {
            self.theme_transition = None;
            cx.notify();
            return;
        }
        self.theme_transition = Some(ThemeTransition {
            from,
            started: Instant::now(),
        });
        cx.spawn(async move |this, cx| {
            let total = Duration::from_secs_f32(THEME_ANIM_SECS);
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(FRAME_MS))
                    .await;
                let mut done = false;
                let ok = this.update(cx, |this, cx| {
                    if this.theme_generation != generation {
                        done = true;
                        return;
                    }
                    if this
                        .theme_transition
                        .as_ref()
                        .is_some_and(|transition| transition.started.elapsed() >= total)
                    {
                        this.theme_transition = None;
                        done = true;
                    }
                    cx.notify();
                });
                if done || ok.is_err() {
                    break;
                }
            }
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn open_link(&mut self, url: &str, cx: &mut Context<Self>) {
        let _ = open::that(url);
        let message = match self.lang {
            Lang::En => format!("Opening: {url}"),
            Lang::Ru => format!("Открытие: {url}"),
        };
        self.push_log(LogLevel::Ok, &message, cx);
        cx.notify();
    }

    pub(crate) fn copy_card_number(&mut self, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(CARD_NUMBER_DIGITS.to_string()));
        self.about_copied = true;
        let message = match self.lang {
            Lang::En => "Card number copied to clipboard".to_string(),
            Lang::Ru => "Номер карты скопирован в буфер обмена".to_string(),
        };
        self.push_log(LogLevel::Ok, &message, cx);
        self.copy_generation = self.copy_generation.wrapping_add(1);
        let generation = self.copy_generation;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(1800))
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.copy_generation == generation {
                    this.about_copied = false;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        initial_arg: Option<String>,
    ) -> Self {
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
        let (lang, theme_kind) = load_settings();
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
            update_check_silent: false,
            update_result: get_last_update_result(),
            input_focus,
            focus_input_next: false,
            started_at: Instant::now(),
            lang,
            theme_kind,
            about_copied: false,
            copy_generation: 0,
            modal_seq: 0,
            targets_scroll: ScrollHandle::new(),
            logs_anim_running: false,
            theme_transition: None,
            theme_generation: 0,
            lang_transition: None,
            lang_generation: 0,
        };
        view.push_log(
            LogLevel::Info,
            &format!("Open AG Patcher v{VERSION} — Rust + GPUI"),
            cx,
        );
        view.refresh_cards();
        #[cfg(unix)]
        if !open_ag_patcher::utils::admin::is_admin() {
            view.push_log(
                LogLevel::Warn,
                view.tr(
                    "Root access is not active. If writing fails, re-run the patcher with sudo.",
                    "Права root не активны. Если запись не удаётся, запустите патчер через sudo.",
                ),
                cx,
            );
        }
        view.start_update_check(cx, true);
        view.start_boot_animation(cx);
        window.focus(&view.input_focus, cx);
        view
    }

    pub(crate) fn push_log(&mut self, level: LogLevel, text: &str, cx: &mut Context<Self>) {
        self.logs.insert(
            0,
            LogEntry {
                level,
                text: text.to_string(),
                born_at: Instant::now(),
            },
        );
        if self.logs.len() > 400 {
            self.logs.truncate(400);
        }
        if !self.logs_anim_running && !cx.reduce_motion() {
            self.start_logs_animation(cx);
        }
    }

    /// Пока новые записи лога анимируются, кадры обновляются через таймер —
    /// по тому же принципу, что и [`Self::start_boot_animation`].
    fn start_logs_animation(&mut self, cx: &mut Context<Self>) {
        self.logs_anim_running = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(FRAME_MS))
                    .await;
                let mut done = false;
                let ok = this.update(cx, |this, cx| {
                    // Записки вставляются в начало, поэтому последняя —
                    // самая старая: если она устоялась, анимировать нечего.
                    let settled = this.logs.last().map_or(true, |entry| {
                        entry.born_at.elapsed().as_secs_f32() >= LOG_ANIM_SECS
                    });
                    if settled {
                        this.logs_anim_running = false;
                        done = true;
                    }
                    cx.notify();
                });
                if done || ok.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    pub(crate) fn refresh_cards(&mut self) {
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
            let interaction = ChannelInteraction {
                tx: worker_tx.clone(),
            };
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
            WorkerEvent::Log(level, text) => self.push_log(level, &text, cx),
            WorkerEvent::Confirm { question, reply } => {
                self.modal = Some(Modal::Confirm { question, reply });
                self.modal_seq = self.modal_seq.wrapping_add(1);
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
                self.modal_seq = self.modal_seq.wrapping_add(1);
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
                let network_error = result == UpdateResult::NetworkError;
                let silent = self.update_check_silent;
                self.update_result = Some(result);
                // Тихая фоновая проверка не печатает предупреждение сама —
                // логируем его здесь, чтобы ссылка на VPN-конфиги не потерялась.
                if network_error && silent {
                    self.log_update_network_error(cx);
                }
            }
        }
        cx.notify();
    }

    pub(crate) fn start_update_check(&mut self, cx: &mut Context<Self>, silent: bool) {
        if self.update_checking {
            return;
        }
        self.update_checking = true;
        self.update_check_silent = silent;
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

    /// Пишет в лог рекомендацию включить VPN со ссылкой на бесплатные конфиги,
    /// когда фоновая (тихая) проверка обновлений завершилась сетевой ошибкой.
    fn log_update_network_error(&mut self, cx: &mut Context<Self>) {
        let warn = self.tr(
            "Could not check for updates (network error).",
            "Не удалось проверить обновления (ошибка сети).",
        );
        self.push_log(LogLevel::Warn, warn, cx);
        let hint = self.tr(
            "Recommendation: turn on VPN to connect to SourceForge and check for updates.",
            "Рекомендация: включите VPN, чтобы подключиться к SourceForge и проверить обновления.",
        );
        self.push_log(LogLevel::Hint, hint, cx);
        let configs = match self.lang {
            Lang::Ru => format!(
                "Бесплатные VPN-конфигурации: {GOIDA_VPN_URL} (автообновляемые V2Ray/VLESS/Hysteria конфиги от AvenCores)"
            ),
            Lang::En => format!(
                "Free VPN configs: {GOIDA_VPN_URL} (auto-updated V2Ray/VLESS/Hysteria configs by AvenCores)"
            ),
        };
        self.push_log(LogLevel::Hint, &configs, cx);
    }

    pub(crate) fn ensure_discovered(&mut self) {
        if self.vscode_path.is_none() {
            self.vscode_path = find_extension_js();
        }
        if self.vscode_agy_path.is_none() {
            self.vscode_agy_path = find_gemini_antigravity_binary();
        }
    }

    pub(crate) fn on_patch_ide(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let Some(path) = self.main_js_path.clone() else {
            let msg = self.tr(
                "Antigravity IDE path is not set. Select a custom path first.",
                "Путь Antigravity IDE не задан. Сначала укажите путь вручную.",
            );
            self.push_log(LogLevel::Warn, msg, cx);
            self.open_custom_path(PathKind::Ide, cx);
            return;
        };
        if !path.is_file() {
            let msg = self.tr(
                "Antigravity IDE main.js not found at saved path.",
                "main.js Antigravity IDE не найден по сохранённому пути.",
            );
            self.push_log(LogLevel::Error, msg, cx);
            self.open_custom_path(PathKind::Ide, cx);
            return;
        }
        self.spawn_worker(cx, move |ui| ide_patcher::do_patch(&path, ui));
    }

    pub(crate) fn on_restore_ide(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.main_js_path.clone() else {
            let msg = self.tr(
                "Antigravity IDE path is not set. Please select custom path first.",
                "Путь Antigravity IDE не задан. Сначала укажите путь вручную.",
            );
            self.push_log(LogLevel::Error, msg, cx);
            cx.notify();
            return;
        };
        self.spawn_worker(cx, move |ui| ide_patcher::do_restore(&path, ui));
    }

    pub(crate) fn on_patch_manager(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let Some(path) = self.manager_path.clone() else {
            let msg = self.tr(
                "Antigravity 2.0 path is not set. Select a custom path first.",
                "Путь Antigravity 2.0 не задан. Сначала укажите путь вручную.",
            );
            self.push_log(LogLevel::Warn, msg, cx);
            self.open_custom_path(PathKind::Manager, cx);
            return;
        };
        if !path.is_file() {
            let msg = self.tr(
                "Antigravity 2.0 language_server not found.",
                "language_server Antigravity 2.0 не найден.",
            );
            self.push_log(LogLevel::Error, msg, cx);
            self.open_custom_path(PathKind::Manager, cx);
            return;
        }
        self.spawn_worker(cx, move |ui| manager_patcher::do_patch_manager(&path, ui));
    }

    pub(crate) fn on_restore_manager(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.manager_path.clone() else {
            let msg = self.tr(
                "Antigravity 2.0 path is not set. Please select custom path first.",
                "Путь Antigravity 2.0 не задан. Сначала укажите путь вручную.",
            );
            self.push_log(LogLevel::Error, msg, cx);
            cx.notify();
            return;
        };
        self.spawn_worker(cx, move |ui| manager_patcher::do_restore_manager(&path, ui));
    }

    pub(crate) fn on_patch_agy(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let Some(path) = self.agy_path.clone() else {
            let msg = self.tr(
                "Antigravity CLI path is not set. Select a custom path first.",
                "Путь Antigravity CLI не задан. Сначала укажите путь вручную.",
            );
            self.push_log(LogLevel::Warn, msg, cx);
            self.open_custom_path(PathKind::Agy, cx);
            return;
        };
        if !path.is_file() {
            let msg = self.tr(
                "Antigravity CLI binary not found.",
                "Бинарник Antigravity CLI не найден.",
            );
            self.push_log(LogLevel::Error, msg, cx);
            self.open_custom_path(PathKind::Agy, cx);
            return;
        }
        self.spawn_worker(cx, move |ui| agy_patcher::do_patch_agy(&path, ui));
    }

    pub(crate) fn on_restore_agy(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.agy_path.clone() else {
            let msg = self.tr(
                "Antigravity CLI path is not set. Please select custom path first.",
                "Путь Antigravity CLI не задан. Сначала укажите путь вручную.",
            );
            self.push_log(LogLevel::Error, msg, cx);
            cx.notify();
            return;
        };
        self.spawn_worker(cx, move |ui| agy_patcher::do_restore_agy(&path, ui));
    }

    pub(crate) fn on_patch_vscode(&mut self, cx: &mut Context<Self>) {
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

    pub(crate) fn on_restore_vscode(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.vscode_path.clone() else {
            let msg = self.tr(
                "Antigravity VS Code extension path is not set. Please select custom path first.",
                "Путь расширения Antigravity для VS Code не задан. Сначала укажите путь вручную.",
            );
            self.push_log(LogLevel::Error, msg, cx);
            cx.notify();
            return;
        };
        self.spawn_worker(cx, move |ui| vscode_patcher::do_restore_vscode(&path, ui));
    }

    pub(crate) fn on_check_updates(&mut self, cx: &mut Context<Self>) {
        if self.update_checking {
            return;
        }
        self.start_update_check(cx, false);
        cx.notify();
    }

    pub(crate) fn on_open_repo(&mut self, cx: &mut Context<Self>) {
        self.open_link(REPOSITORY_URL, cx);
    }

    /// Opens the SourceForge release folder for the current version (e.g. `files/V1.4.0/`).
    pub(crate) fn on_open_version_release(&mut self, cx: &mut Context<Self>) {
        let url = format!("{SOURCEFORGE_FILES_URL}V{VERSION}/");
        self.open_link(&url, cx);
    }

    pub(crate) fn open_custom_path(&mut self, kind: PathKind, cx: &mut Context<Self>) {
        self.modal = Some(Modal::CustomPath {
            kind,
            input: String::new(),
            error: None,
        });
        self.modal_seq = self.modal_seq.wrapping_add(1);
        self.focus_input_next = true;
        cx.notify();
    }

    pub(crate) fn open_about(&mut self, cx: &mut Context<Self>) {
        self.modal = Some(Modal::About);
        self.modal_seq = self.modal_seq.wrapping_add(1);
        cx.notify();
    }

    pub(crate) fn submit_custom_path(&mut self, cx: &mut Context<Self>) {
        let Some(Modal::CustomPath { kind, input, .. }) = self.modal.as_ref() else {
            return;
        };
        let kind = *kind;
        let raw = input.trim().to_string();
        if raw.is_empty() {
            let msg = self.tr("Path is empty.", "Путь не указан.");
            if let Some(Modal::CustomPath { error, .. }) = self.modal.as_mut() {
                *error = Some(msg.into());
            }
            cx.notify();
            return;
        }
        let resolved = match kind {
            PathKind::Ide => resolve_target_path(&raw)
                .map(|p| {
                    if p.is_dir() {
                        find_main_js(&p)
                    } else {
                        Some(p)
                    }
                })
                .flatten(),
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
                            let msg = match self.lang {
                                Lang::En => {
                                    format!("Antigravity IDE path updated: {}", path.display())
                                }
                                Lang::Ru => {
                                    format!("Путь Antigravity IDE обновлён: {}", path.display())
                                }
                            };
                            self.push_log(LogLevel::Ok, &msg, cx);
                        } else {
                            let msg = self.tr(
                                "Could not find main.js in this path.",
                                "Не удалось найти main.js по этому пути.",
                            );
                            if let Some(Modal::CustomPath { error, .. }) = self.modal.as_mut() {
                                *error = Some(msg.into());
                            }
                            cx.notify();
                            return;
                        }
                    }
                    PathKind::Manager => {
                        self.manager_path = Some(path.clone());
                        let msg = match self.lang {
                            Lang::En => format!("Antigravity 2.0 path updated: {}", path.display()),
                            Lang::Ru => {
                                format!("Путь Antigravity 2.0 обновлён: {}", path.display())
                            }
                        };
                        self.push_log(LogLevel::Ok, &msg, cx);
                    }
                    PathKind::Agy => {
                        self.agy_path = Some(path.clone());
                        let msg = match self.lang {
                            Lang::En => format!("Antigravity CLI path updated: {}", path.display()),
                            Lang::Ru => {
                                format!("Путь Antigravity CLI обновлён: {}", path.display())
                            }
                        };
                        self.push_log(LogLevel::Ok, &msg, cx);
                    }
                    PathKind::VscodeJs => {
                        self.vscode_path = Some(path.clone());
                        let msg = match self.lang {
                            Lang::En => {
                                format!("VS Code extension path updated: {}", path.display())
                            }
                            Lang::Ru => {
                                format!("Путь расширения VS Code обновлён: {}", path.display())
                            }
                        };
                        self.push_log(LogLevel::Ok, &msg, cx);
                    }
                    PathKind::VscodeAgy => {
                        self.vscode_agy_path = Some(path.clone());
                        let msg = match self.lang {
                            Lang::En => {
                                format!("VS Code agy binary path updated: {}", path.display())
                            }
                            Lang::Ru => format!(
                                "Путь к бинарнику agy для VS Code обновлён: {}",
                                path.display()
                            ),
                        };
                        self.push_log(LogLevel::Ok, &msg, cx);
                    }
                }
                self.modal = None;
                self.refresh_cards();
            }
            _ => {
                let msg = match self.lang {
                    Lang::En => format!("Could not resolve a valid {} target.", kind.title()),
                    Lang::Ru => format!(
                        "Не удалось определить корректный путь для {}.",
                        kind.title()
                    ),
                };
                if let Some(Modal::CustomPath { error, .. }) = self.modal.as_mut() {
                    *error = Some(msg);
                }
            }
        }
        cx.notify();
    }

    pub(crate) fn close_modal(&mut self, cx: &mut Context<Self>) {
        self.modal = None;
        cx.notify();
    }

    pub(crate) fn handle_input_key(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        match key {
            "escape" => {
                match self.modal.take() {
                    Some(Modal::Captcha { reply, .. }) | Some(Modal::Confirm { reply, .. }) => {
                        let _ = reply.send_blocking(false);
                    }
                    _ => {}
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

    pub(crate) fn submit_captcha(&mut self, cx: &mut Context<Self>) {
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
        let retry_captcha = matches!(
            self.modal.as_ref(),
            Some(Modal::Captcha { answer, expected, .. })
                if !answer.trim().is_empty() && answer.trim() != expected
        );
        let captcha_error = self.tr(
            "Incorrect answer. Try again with a new CAPTCHA.",
            "Неверный ответ. Попробуйте с новой капчей.",
        );
        if let Some((Some(reply), ok)) = outcome {
            let _ = reply.send_blocking(ok);
            self.modal = None;
        } else if retry_captcha {
            if let Some(Modal::Captcha {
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
                *error = Some(captcha_error.into());
            }
        }
        cx.notify();
    }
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
