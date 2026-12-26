use std::path::PathBuf;
use std::time::{Duration, Instant};

use async_channel::{Receiver, Sender};
use gpui::{
    ClipboardItem, Context, FocusHandle, KeyDownEvent, PathPromptOptions, ScrollHandle, Window,
};

use open_ag_patcher::agy::discovery::{find_agy_binary, resolve_agy_path};
use open_ag_patcher::agy::patcher as agy_patcher;
use open_ag_patcher::constants::{GOIDA_VPN_URL, SOURCEFORGE_FILES_URL, VERSION};
use open_ag_patcher::flow_ext;
use open_ag_patcher::ide::discovery::{
    check_ag_version, find_install_root, find_main_js, resolve_target_path,
};
use open_ag_patcher::ide::patcher as ide_patcher;
use open_ag_patcher::interaction::{Interaction, LogKey, LogLevel, OpReport};
use open_ag_patcher::manager::discovery::{
    find_manager_binary, get_antigravity_version, resolve_manager_path,
};
use open_ag_patcher::manager::patcher as manager_patcher;
use open_ag_patcher::net;
use open_ag_patcher::utils::captcha::generate_math_captcha;
use open_ag_patcher::utils::file::{file_size, format_bytes};
use open_ag_patcher::utils::update::{UpdateResult, check_for_updates, get_last_update_result};
use open_ag_patcher::vscode::discovery::{
    find_extension_js, find_gemini_antigravity_binary, resolve_extension_path,
};
use open_ag_patcher::vscode::patcher as vscode_patcher;

use crate::gui::constants::CARD_NUMBER_DIGITS;
use crate::gui::i18n::{Lang, Text};
use crate::gui::models::{LogContent, LogEntry, Modal, PathKind, TargetCard};
use crate::gui::settings::{
    MIN_WINDOW_SIDE, SavedPaths, WindowRect, load_settings, save_paths, save_settings, save_window,
};
use crate::gui::theme::{Theme, ThemeKind, lerp_theme};

const THEME_ANIM_SECS: f32 = 0.34;
const BOOT_ANIM_SECS: f32 = 0.42;
const LANG_FADE_OUT_SECS: f32 = 0.10;
const LANG_FADE_IN_SECS: f32 = 0.20;
pub(crate) const LOG_ANIM_SECS: f32 = 0.28;
const FRAME_MS: u64 = 16;
/// Пауза между записями геометрии окна в настройки (дебаунс ресайза/переноса).
const WINDOW_SAVE_DEBOUNCE: Duration = Duration::from_secs(1);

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
    Log(LogLevel, LogKey, Vec<String>),
    RawLog(LogLevel, String),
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
            .send_blocking(WorkerEvent::RawLog(level, message.to_string()));
    }

    fn log_key(&self, level: LogLevel, key: LogKey, args: Vec<String>) {
        let _ =
            self.tx
                .send_blocking(WorkerEvent::Log(level, key, args));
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
    /// GUI equivalent of CLI `apply --no-node`: skip Node.js syntax check for `main.js`.
    pub(crate) no_node_apply: bool,
    pub(crate) update_checking: bool,
    update_check_silent: bool,
    pub(crate) update_result: Option<UpdateResult>,
    pub(crate) input_focus: FocusHandle,
    pub(crate) focus_input_next: bool,
    pub(crate) started_at: Instant,
    pub(crate) lang: Lang,
    pub(crate) lang_menu_open: bool,
    /// Текущий запрос поиска в выпадающем списке языков.
    pub(crate) lang_search: String,
    pub(crate) lang_search_focus: FocusHandle,
    pub(crate) lang_search_focus_next: bool,
    pub(crate) theme_kind: ThemeKind,
    pub(crate) about_copied: bool,
    pub(crate) modal_seq: u64,
    pub(crate) targets_scroll: ScrollHandle,
    theme_transition: Option<ThemeTransition>,
    lang_transition: Option<LangTransition>,
    /// Запущен ли сейчас общий драйвер покадровых обновлений.
    anim_driver_running: bool,
    /// Когда был показан бейдж «скопировано»; двигает его таймер автоскрытия.
    copy_started: Option<Instant>,
    /// Последняя сохранённая геометрия окна (для дебаунса записи).
    saved_window: Option<WindowRect>,
    last_window_save: Instant,
}

impl AppView {
    pub(crate) fn tr(&self, text: Text) -> &'static str {
        self.lang.t(text)
    }

    /// Minimal EN/RU helper for newly added UI strings that are not part of
    /// the 49-locale catalog yet.
    pub(crate) fn bi<'a>(&self, ru: &'a str, en: &'a str) -> &'a str {
        if self.lang == Lang::Ru { ru } else { en }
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

    /// Единый драйвер покадрового обновления всех таймеров и анимаций:
    /// загрузочного затухания, перехода темы, перехода языка, появления
    /// записей лога и бейджа «скопировано». Работает, пока активна хотя бы
    /// одна анимация, и не зависит от того, в фокусе ли окно: кадры
    /// продолжаются и для неактивного окна.
    fn start_anim_driver(&mut self, cx: &mut Context<Self>) {
        if self.anim_driver_running {
            return;
        }
        if !self.any_animation_active(cx) {
            return;
        }
        self.anim_driver_running = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(FRAME_MS))
                    .await;
                let mut stop = false;
                let ok = this.update(cx, |this, cx| {
                    this.step_animations();
                    if !this.any_animation_active(cx) {
                        this.anim_driver_running = false;
                        stop = true;
                    }
                    cx.notify();
                });
                if stop || ok.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    /// Тикер таймера сессии: раз в секунду перерисовывает интерфейс, чтобы
    /// «Сессия: Nс» в футере продолжала считать реальное время — и когда
    /// окно не в фокусе, и когда другие анимации сейчас не идут.
    fn start_session_tick(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_secs(1))
                    .await;
                let ok = this.update(cx, |_, cx| {
                    cx.notify();
                });
                if ok.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    /// Есть ли сейчас активные анимации/таймеры, которым нужны покадровые
    /// обновления.
    fn any_animation_active(&self, cx: &Context<Self>) -> bool {
        let boot_active = self.started_at.elapsed() < Duration::from_secs_f32(BOOT_ANIM_SECS);
        let theme_active = self.theme_transition.is_some();
        let lang_active = self.lang_transition.is_some();
        let logs_active = !cx.reduce_motion()
            && self.logs.last().is_some_and(|entry| {
                entry.born_at.elapsed() < Duration::from_secs_f32(LOG_ANIM_SECS)
            });
        let copy_active = self.about_copied;
        boot_active || theme_active || lang_active || logs_active || copy_active
    }

    /// Продвигает состояния анимаций на один кадр: завершает переход темы и
    /// перехода языка, меняет язык на середине перехода языка и сбрасывает
    /// бейдж «скопировано».
    fn step_animations(&mut self) {
        let theme_done = self.theme_transition.as_ref().is_some_and(|t| {
            t.started.elapsed() >= Duration::from_secs_f32(THEME_ANIM_SECS)
        });
        if theme_done {
            self.theme_transition = None;
        }
        if let Some((swapped, target, elapsed)) =
            self.lang_transition.as_ref().map(|t| (t.swapped, t.target, t.started.elapsed()))
        {
            let swap_at = Duration::from_secs_f32(LANG_FADE_OUT_SECS);
            let total = Duration::from_secs_f32(LANG_FADE_OUT_SECS + LANG_FADE_IN_SECS);
            if !swapped && elapsed >= swap_at {
                self.lang = target;
                save_settings(self.lang, self.theme_kind);
                if let Some(t) = &mut self.lang_transition {
                    t.swapped = true;
                }
            }
            if elapsed >= total {
                self.lang_transition = None;
            }
        }
        if self.about_copied
            && self
                .copy_started
                .is_some_and(|started| started.elapsed() >= Duration::from_millis(1800))
        {
            self.about_copied = false;
            self.copy_started = None;
        }
    }

    pub(crate) fn set_lang(&mut self, lang: Lang, cx: &mut Context<Self>) {
        if self.lang == lang {
            if self
                .lang_transition
                .as_ref()
                .is_some_and(|t| t.target != lang)
            {
                self.lang_transition = None;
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
        self.start_anim_driver(cx);
        cx.notify();
    }

    /// Opens/closes the language dropdown under the header button.
    pub(crate) fn toggle_lang_menu(&mut self, cx: &mut Context<Self>) {
        self.lang_menu_open = !self.lang_menu_open;
        if self.lang_menu_open {
            // При открытии меню запрос сбрасывается, а фокус переходит
            // в поле поиска (флаг обрабатывается в рендере).
            self.lang_search.clear();
            self.lang_search_focus_next = true;
        }
        cx.notify();
    }

    /// Closes the language dropdown without changing the language.
    pub(crate) fn close_lang_menu(&mut self, cx: &mut Context<Self>) {
        if self.lang_menu_open {
            self.lang_menu_open = false;
            self.lang_search.clear();
            cx.notify();
        }
    }

    /// Языки, подходящие под текущий запрос поиска: поиск идёт по самоназванию,
    /// английскому названию и коду языка (без учёта регистра).
    pub(crate) fn filtered_langs(&self) -> Vec<Lang> {
        let query = self.lang_search.trim().to_lowercase();
        if query.is_empty() {
            return Lang::all().to_vec();
        }
        Lang::all()
            .iter()
            .copied()
            .filter(|lang| {
                lang.native_name().to_lowercase().contains(&query)
                    || lang.english_name().to_lowercase().contains(&query)
                    || lang.code().contains(&query)
            })
            .collect()
    }

    /// Клавиши в поле поиска языка выпадающего списка.
    pub(crate) fn handle_lang_search_key(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        match key {
            "escape" => self.close_lang_menu(cx),
            "enter" => {
                // Enter выбирает первый найденный язык (при непустом запросе).
                if !self.lang_search.trim().is_empty() {
                    if let Some(first) = self.filtered_langs().first().copied() {
                        self.select_lang(first, cx);
                    }
                }
            }
            "backspace" => {
                self.lang_search.pop();
                cx.notify();
            }
            "v" if modifiers.control || modifiers.platform => {
                if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    let clean = text.replace(['\r', '\n'], " ");
                    self.lang_search.push_str(&clean);
                    cx.notify();
                }
            }
            _ => {
                if let Some(ch) = event.keystroke.key_char.as_ref() {
                    if !modifiers.control && !modifiers.alt && !modifiers.platform {
                        self.lang_search.push_str(ch.as_ref());
                        cx.notify();
                    }
                }
            }
        }
    }

    /// Picks a language from the dropdown: closes the menu and applies the
    /// choice with the usual crossfade transition.
    pub(crate) fn select_lang(&mut self, lang: Lang, cx: &mut Context<Self>) {
        self.lang_menu_open = false;
        self.set_lang(lang, cx);
    }

    pub(crate) fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        let from = self.theme();
        self.theme_kind = self.theme_kind.toggled();
        save_settings(self.lang, self.theme_kind);
        if cx.reduce_motion() {
            self.theme_transition = None;
            cx.notify();
            return;
        }
        self.theme_transition = Some(ThemeTransition {
            from,
            started: Instant::now(),
        });
        self.start_anim_driver(cx);
        cx.notify();
    }

    pub(crate) fn open_link(&mut self, url: &str, cx: &mut Context<Self>) {
        let _ = open::that(url);
        self.push_log_fmt(LogLevel::Ok, Text::Opening, url, cx);
        cx.notify();
    }

    pub(crate) fn copy_card_number(&mut self, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(CARD_NUMBER_DIGITS.to_string()));
        self.about_copied = true;
        // Автоскрытие бейджа теперь драйвит общий драйвер анимаций
        // (см. [`Self::step_animations`]) — без отдельного таймера.
        self.copy_started = Some(Instant::now());
        self.push_log_text(LogLevel::Ok, Text::CardCopied, cx);
        cx.notify();
    }

    pub(crate) fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        initial_arg: Option<String>,
        lang_override: Option<Lang>,
    ) -> Self {
        let settings = load_settings();
        let saved_paths = settings.paths;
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

        // Сохранённые пути приоритетнее автопоиска: пользователь задал их
        // вручную через «Указать путь». Аргумент запуска — приоритетнее них.
        main_js_path = main_js_path
            .or_else(|| saved_paths.main_js.clone().filter(|p| p.is_file()));
        manager_path = manager_path
            .or_else(|| saved_paths.manager.clone().filter(|p| p.is_file()));
        agy_path = agy_path.or_else(|| saved_paths.agy.clone().filter(|p| p.is_file()));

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
        let vscode_path = saved_paths
            .vscode
            .clone()
            .filter(|p| p.is_file())
            .or_else(find_extension_js);
        let vscode_agy_path = saved_paths
            .vscode_agy
            .clone()
            .filter(|p| p.is_file())
            .or_else(find_gemini_antigravity_binary);

        let input_focus = cx.focus_handle();
        let lang_search_focus = cx.focus_handle();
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
            no_node_apply: false,
            update_checking: false,
            update_check_silent: false,
            update_result: get_last_update_result(),
            input_focus,
            focus_input_next: false,
            started_at: Instant::now(),
            lang: lang_override.unwrap_or(settings.lang),
            lang_menu_open: false,
            lang_search: String::new(),
            lang_search_focus,
            lang_search_focus_next: false,
            theme_kind: settings.theme,
            saved_window: settings.window,
            last_window_save: Instant::now(),
            about_copied: false,
            modal_seq: 0,
            targets_scroll: ScrollHandle::new(),
            theme_transition: None,
            lang_transition: None,
            anim_driver_running: false,
            copy_started: None,
        };
        view.push_log_key(
            LogLevel::Info,
            LogKey::Startup,
            vec![VERSION.to_string()],
            cx,
        );
        view.refresh_cards();
        #[cfg(unix)]
        if !open_ag_patcher::utils::admin::is_admin() {
            view.push_log_text(LogLevel::Warn, Text::SudoHint, cx);
        }
        view.start_update_check(cx, true);
        view.start_anim_driver(cx);
        // Таймер сессии должен тикать всегда и независимо от фокуса окна.
        view.start_session_tick(cx);
        window.focus(&view.input_focus, cx);
        view
    }

    fn insert_log(
        &mut self,
        level: LogLevel,
        content: LogContent,
        cx: &mut Context<Self>,
    ) {
        self.logs.insert(
            0,
            LogEntry {
                level,
                content,
                born_at: Instant::now(),
            },
        );
        if self.logs.len() > 400 {
            self.logs.truncate(400);
        }
        // Появление новых записей анимируется общим драйвером анимаций —
        // независимо от того, в фокусе ли окно.
        self.start_anim_driver(cx);
    }

    pub(crate) fn push_log_key(
        &mut self,
        level: LogLevel,
        key: LogKey,
        args: Vec<String>,
        cx: &mut Context<Self>,
    ) {
        self.insert_log(level, LogContent::Key(key, args), cx);
    }

    pub(crate) fn push_log_text(
        &mut self,
        level: LogLevel,
        text: Text,
        cx: &mut Context<Self>,
    ) {
        self.insert_log(level, LogContent::Text(text), cx);
    }

    pub(crate) fn push_log_fmt(
        &mut self,
        level: LogLevel,
        text: Text,
        arg: impl std::fmt::Display,
        cx: &mut Context<Self>,
    ) {
        self.insert_log(level, LogContent::TextArg(text, arg.to_string()), cx);
    }

    pub(crate) fn push_log_raw(&mut self, level: LogLevel, text: &str, cx: &mut Context<Self>) {
        self.insert_log(level, LogContent::Raw(text.to_string()), cx);
    }

    /// Сохраняет текущие пути целей в настройки.
    fn persist_paths(&self) {
        save_paths(&SavedPaths {
            main_js: self.main_js_path.clone(),
            manager: self.manager_path.clone(),
            agy: self.agy_path.clone(),
            vscode: self.vscode_path.clone(),
            vscode_agy: self.vscode_agy_path.clone(),
        });
    }

    /// Запоминает геометрию окна: при изменении (не чаще раза в
    /// [`WINDOW_SAVE_DEBOUNCE`]) записывает её в настройки. Рендер вызывает
    /// тикер сессии (1 Гц), поэтому финальная позиция после переноса или
    /// ресайза обязательно попадёт в файл.
    pub(crate) fn track_window(&mut self, window: &Window) {
        let bounds = window.bounds();
        let rect: WindowRect = [
            bounds.origin.x.into(),
            bounds.origin.y.into(),
            bounds.size.width.into(),
            bounds.size.height.into(),
        ];
        if rect[2] < MIN_WINDOW_SIDE || rect[3] < MIN_WINDOW_SIDE {
            return;
        }
        if self.saved_window.is_some_and(|saved| saved == rect) {
            return;
        }
        let now = Instant::now();
        if now.duration_since(self.last_window_save) < WINDOW_SAVE_DEBOUNCE {
            return;
        }
        self.last_window_save = now;
        self.saved_window = Some(rect);
        save_window(rect);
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
            WorkerEvent::Log(level, key, args) => {
                self.push_log_key(level, key, args, cx);
            }
            WorkerEvent::RawLog(level, text) => self.push_log_raw(level, &text, cx),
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
        self.push_log_text(LogLevel::Warn, Text::UpdateNetError, cx);
        self.push_log_text(LogLevel::Hint, Text::VpnHint, cx);
        self.push_log_fmt(LogLevel::Hint, Text::VpnConfigs, GOIDA_VPN_URL, cx);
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
            self.push_log_text(LogLevel::Warn, Text::IdePathUnset, cx);
            self.open_custom_path(PathKind::Ide, cx);
            return;
        };
        if !path.is_file() {
            self.push_log_text(LogLevel::Error, Text::IdeMainJsMissing, cx);
            self.open_custom_path(PathKind::Ide, cx);
            return;
        }
        let skip_node = self.no_node_apply;
        self.spawn_worker(cx, move |ui| {
            ide_patcher::do_patch_with_options(&path, ui, skip_node)
        });
    }

    pub(crate) fn toggle_no_node(&mut self, cx: &mut Context<Self>) {
        self.no_node_apply = !self.no_node_apply;
        cx.notify();
    }

    /// GUI equivalent of CLI `verify`.
    pub(crate) fn on_verify_network(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let lang = self.lang;
        let title = self.bi("Проверка сети", "Network verify").to_string();
        let start = self
            .bi(
                "Проверка DNS, TLS, IPv4/IPv6, геолокации Google и API 401...",
                "Checking DNS, TLS, IPv4/IPv6, Google Geolocation and API 401 probe...",
            )
            .to_string();
        self.spawn_worker(cx, move |ui| {
            ui.info(&start);
            net::set_ru(lang == Lang::Ru);
            let (ok, output) = net::run_verify_output();
            for line in output.lines() {
                if !line.trim().is_empty() {
                    ui.info(line);
                }
            }
            Some(OpReport {
                title,
                rows: Vec::new(),
                success: ok,
            })
        });
    }

    /// GUI equivalent of CLI `flow-ext`.
    pub(crate) fn on_flow_ext(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let lang = self.lang;
        let title = self
            .bi("Расширение Google Flow", "Google Flow extension")
            .to_string();
        self.spawn_worker(cx, move |ui| {
            match flow_ext::extract_flow_extension() {
                Ok(dir) => {
                    ui.ok(&format!(
                        "{}: {}",
                        if lang == Lang::Ru {
                            "Расширение Google Flow распаковано в"
                        } else {
                            "Google Flow extension extracted to"
                        },
                        dir.display()
                    ));
                    let guide: [&str; 6] = if lang == Lang::Ru {
                        [
                            "Как установить (Chrome / Edge / Brave / Opera / Vivaldi):",
                            "1. Включите VPN (рекомендуется US или EU).",
                            "2. Откройте chrome://extensions в браузере.",
                            "3. Включите «Режим разработчика» (переключатель справа сверху).",
                            "4. Нажмите «Загрузить распакованное расширение» и выберите папку выше.",
                            "5. Откройте или обновите https://flow.google.com (Ctrl+Shift+R).",
                        ]
                    } else {
                        [
                            "How to install (Chrome / Edge / Brave / Opera / Vivaldi):",
                            "1. Turn on your VPN (US or EU recommended).",
                            "2. Open chrome://extensions in your browser.",
                            "3. Enable Developer mode (top-right toggle).",
                            "4. Click \"Load unpacked\" and select the folder above.",
                            "5. Open or refresh https://flow.google.com (Ctrl+Shift+R).",
                        ]
                    };
                    for line in guide {
                        ui.info(line);
                    }
                    Some(OpReport {
                        title,
                        rows: vec![(
                            if lang == Lang::Ru { "Путь" } else { "Path" }.to_string(),
                            dir.display().to_string(),
                        )],
                        success: true,
                    })
                }
                Err(e) => {
                    ui.err(&format!(
                        "{}: {e}",
                        if lang == Lang::Ru {
                            "Ошибка распаковки расширения Google Flow"
                        } else {
                            "Failed to extract Google Flow extension"
                        }
                    ));
                    Some(OpReport {
                        title,
                        rows: Vec::new(),
                        success: false,
                    })
                }
            }
        });
    }

    pub(crate) fn on_restore_ide(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.main_js_path.clone() else {
            self.push_log_text(LogLevel::Error, Text::IdePathUnsetVerbose, cx);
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
            self.push_log_text(LogLevel::Warn, Text::ManagerPathUnset, cx);
            self.open_custom_path(PathKind::Manager, cx);
            return;
        };
        if !path.is_file() {
            self.push_log_text(LogLevel::Error, Text::ManagerNotFound, cx);
            self.open_custom_path(PathKind::Manager, cx);
            return;
        }
        self.spawn_worker(cx, move |ui| manager_patcher::do_patch_manager(&path, ui));
    }

    pub(crate) fn on_restore_manager(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.manager_path.clone() else {
            self.push_log_text(LogLevel::Error, Text::ManagerPathUnsetVerbose, cx);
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
            self.push_log_text(LogLevel::Warn, Text::AgyPathUnset, cx);
            self.open_custom_path(PathKind::Agy, cx);
            return;
        };
        if !path.is_file() {
            self.push_log_text(LogLevel::Error, Text::AgyBinaryMissing, cx);
            self.open_custom_path(PathKind::Agy, cx);
            return;
        }
        self.spawn_worker(cx, move |ui| agy_patcher::do_patch_agy(&path, ui));
    }

    pub(crate) fn on_restore_agy(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.agy_path.clone() else {
            self.push_log_text(LogLevel::Error, Text::AgyPathUnsetVerbose, cx);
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
            self.push_log_text(LogLevel::Error, Text::VscodePathUnset, cx);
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

    pub(crate) fn browse_custom_path(&self, folder_only: bool, cx: &mut Context<Self>) {
        let Some(Modal::CustomPath { kind, .. }) = &self.modal else {
            return;
        };
        let kind = *kind;
        let modal_seq = self.modal_seq;
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: !folder_only,
            directories: folder_only || cx.can_select_mixed_files_and_dirs(),
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            let result = picker.await;
            let _ = this.update(cx, |this, cx| {
                let Some(Modal::CustomPath {
                    kind: current,
                    input,
                    error,
                }) = &mut this.modal
                else {
                    return;
                };
                if this.modal_seq != modal_seq || *current != kind {
                    return;
                }
                match result {
                    Ok(Ok(Some(paths))) => {
                        if let Some(path) = paths.first() {
                            *input = path.display().to_string();
                            *error = None;
                        }
                    }
                    Ok(Ok(None)) => {}
                    Ok(Err(err)) => *error = Some(err.to_string()),
                    Err(err) => *error = Some(err.to_string()),
                }
                this.focus_input_next = true;
                cx.notify();
            });
        })
        .detach();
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
            let msg = self.tr(Text::PathEmpty);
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
                            self.push_log_fmt(
                                LogLevel::Ok,
                                Text::IdePathUpdated,
                                path.display(),
                                cx,
                            );
                        } else {
                            let msg = self.tr(Text::MainJsNotFound);
                            if let Some(Modal::CustomPath { error, .. }) = self.modal.as_mut() {
                                *error = Some(msg.into());
                            }
                            cx.notify();
                            return;
                        }
                    }
                    PathKind::Manager => {
                        self.manager_path = Some(path.clone());
                        self.push_log_fmt(
                            LogLevel::Ok,
                            Text::ManagerPathUpdated,
                            path.display(),
                            cx,
                        );
                    }
                    PathKind::Agy => {
                        self.agy_path = Some(path.clone());
                        self.push_log_fmt(
                            LogLevel::Ok,
                            Text::AgyPathUpdated,
                            path.display(),
                            cx,
                        );
                    }
                    PathKind::VscodeJs => {
                        self.vscode_path = Some(path.clone());
                        self.push_log_fmt(
                            LogLevel::Ok,
                            Text::VscodePathUpdated,
                            path.display(),
                            cx,
                        );
                    }
                    PathKind::VscodeAgy => {
                        self.vscode_agy_path = Some(path.clone());
                        self.push_log_fmt(
                            LogLevel::Ok,
                            Text::VscodeAgyPathUpdated,
                            path.display(),
                            cx,
                        );
                    }
                }
                self.modal = None;
                self.refresh_cards();
                self.persist_paths();
            }
            _ => {
                let msg = self.lang.fmt(Text::ResolveFailed, kind.title());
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
                if self.lang_menu_open {
                    self.lang_menu_open = false;
                }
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
        let captcha_error = self.tr(Text::CaptchaError);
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
