//! Console rendering helpers for the interactive CLI UI.
//!
//! Mirrors the layout of the original Python console version: framed banner,
//! framed operation report panels, sectioned menus and colored log lines.

use std::io::{self, IsTerminal, Write};
use std::path::PathBuf;
use std::sync::OnceLock;

use open_ag_patcher::agy::patcher as agy_patcher;
use open_ag_patcher::constants::{
    AG_UNBLOCK_RS_URL, ELIGIBILITY_PATCHER_URL, GOIDA_VPN_URL, REPOSITORY_URL, VERSION,
};
use open_ag_patcher::ide::discovery::check_ag_version;
use open_ag_patcher::ide::patcher as ide_patcher;
use open_ag_patcher::interaction::{LogKey, LogLevel, OpReport};
use open_ag_patcher::manager::discovery::get_antigravity_version;
use open_ag_patcher::manager::patcher as manager_patcher;
use open_ag_patcher::utils::captcha::generate_math_captcha;
use open_ag_patcher::utils::file::{file_size, format_bytes};
use open_ag_patcher::utils::update::{UpdateResult, get_last_update_result};
use open_ag_patcher::vscode::patcher as vscode_patcher;

use crate::gui::constants::CARD_NUMBER;
use crate::gui::i18n::{Lang, Text};

pub const COLOR_RESET: &str = "\x1b[0m";
pub const COLOR_CYAN: &str = "\x1b[36m";
pub const COLOR_GREEN: &str = "\x1b[32m";
pub const COLOR_YELLOW: &str = "\x1b[33m";
pub const COLOR_RED: &str = "\x1b[31m";
pub const COLOR_BOLD: &str = "\x1b[1m";
pub const COLOR_DIM: &str = "\x1b[2m";
pub const COLOR_GRAY: &str = "\x1b[90m";
pub const COLOR_WHITE: &str = "\x1b[97m";
pub const COLOR_UNDERLINE: &str = "\x1b[4m";

pub const BANNER_INNER_WIDTH: usize = 47;
pub const MENU_WIDTH: usize = BANNER_INNER_WIDTH + 2;

#[derive(Clone, Copy)]
struct ConsoleCaps {
    color: bool,
    ansi: bool,
    tty: bool,
}

static CONSOLE: OnceLock<ConsoleCaps> = OnceLock::new();

#[cfg(windows)]
fn enable_ansi(tty: bool) -> bool {
    if !tty {
        return false;
    }
    use windows_sys::Win32::System::Console::{
        ENABLE_VIRTUAL_TERMINAL_PROCESSING, GetConsoleMode, GetStdHandle, STD_OUTPUT_HANDLE,
        SetConsoleCP, SetConsoleMode, SetConsoleOutputCP,
    };
    unsafe {
        let _ = SetConsoleOutputCP(65001);
        let _ = SetConsoleCP(65001);
        let handle = GetStdHandle(STD_OUTPUT_HANDLE);
        if handle.is_null() {
            return false;
        }
        let mut mode = 0u32;
        if GetConsoleMode(handle, &mut mode) == 0 {
            return false;
        }
        let new_mode = mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING;
        if new_mode == mode {
            return true;
        }
        SetConsoleMode(handle, new_mode) != 0
    }
}

#[cfg(not(windows))]
fn enable_ansi(tty: bool) -> bool {
    tty
}

fn detect_caps() -> ConsoleCaps {
    let tty = io::stdout().is_terminal();
    let ansi = enable_ansi(tty);
    let no_color = std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty());
    let force_color = std::env::var_os("FORCE_COLOR").is_some_and(|v| v != "0");
    let color = ansi && !no_color && (tty || force_color);
    ConsoleCaps {
        color,
        ansi: ansi && tty,
        tty,
    }
}

/// Attaches the GUI-subsystem binary to a console for CLI modes on Windows.
///
/// The executable is built with `windows_subsystem = "windows"` so launching it
/// from Explorer (including before the UAC elevation) never flashes a console
/// window. When a CLI command is requested, attach to the parent terminal, or
/// allocate a console if there is none (e.g. `--cli` launched by double click).
#[cfg(windows)]
fn ensure_console() {
    use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows_sys::Win32::System::Console::{
        ATTACH_PARENT_PROCESS, AllocConsole, AttachConsole, GetConsoleWindow, GetStdHandle,
        STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, SetStdHandle,
    };

    const GENERIC_READ: u32 = 0x8000_0000;
    const GENERIC_WRITE: u32 = 0x4000_0000;

    let valid = |handle: windows_sys::Win32::Foundation::HANDLE| {
        !handle.is_null() && handle != INVALID_HANDLE_VALUE
    };
    let has_redirected_std_io = unsafe {
        valid(GetStdHandle(STD_INPUT_HANDLE))
            || valid(GetStdHandle(STD_OUTPUT_HANDLE))
            || valid(GetStdHandle(STD_ERROR_HANDLE))
    };

    let attached = unsafe {
        if !GetConsoleWindow().is_null() {
            true
        } else if AttachConsole(ATTACH_PARENT_PROCESS) != 0 {
            true
        } else if has_redirected_std_io {
            // Piped/redirected CLI invocation without a parent console:
            // keep inherited handles and do not spawn a new console window.
            false
        } else {
            AllocConsole() != 0
        }
    };
    if !attached {
        return;
    }

    let bind = |std_id: u32, device: &str| {
        unsafe {
            let existing = GetStdHandle(std_id);
            if !existing.is_null() && existing != INVALID_HANDLE_VALUE {
                return;
            }
            let name: Vec<u16> = device.encode_utf16().chain([0]).collect();
            let handle = CreateFileW(
                name.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null(),
                OPEN_EXISTING,
                0,
                std::ptr::null_mut(),
            );
            if !handle.is_null() && handle != INVALID_HANDLE_VALUE {
                SetStdHandle(std_id, handle);
            }
        }
    };

    bind(STD_OUTPUT_HANDLE, "CONOUT$");
    bind(STD_ERROR_HANDLE, "CONOUT$");
    bind(STD_INPUT_HANDLE, "CONIN$");
}

#[cfg(not(windows))]
fn ensure_console() {}

/// Initializes console capabilities once (UTF-8 code page and ANSI output on
/// Windows, TTY/color detection on all platforms).
pub fn setup_console() {
    ensure_console();
    let _ = CONSOLE.get_or_init(detect_caps);
}

fn caps() -> ConsoleCaps {
    *CONSOLE.get_or_init(detect_caps)
}

pub fn flush() {
    let _ = io::stdout().flush();
}

/// Bilingual helper matching the existing CLI convention (Russian or English).
pub fn t(lang: Lang, ru: &'static str, en: &'static str) -> &'static str {
    if lang == Lang::Ru { ru } else { en }
}

pub fn color(text: &str, styles: &[&str]) -> String {
    if !caps().color || styles.is_empty() {
        return text.to_string();
    }
    let mut out = String::new();
    for style in styles {
        out.push_str(style);
    }
    out.push_str(text);
    out.push_str(COLOR_RESET);
    out
}

/// Formats text as an ANSI OSC 8 terminal hyperlink with optional styling.
pub fn link(url: &str, text: &str, styles: &[&str]) -> String {
    let styled = color(text, styles);
    if !caps().color {
        return text.to_string();
    }
    format!("\x1b]8;;{url}\x1b\\{styled}\x1b]8;;\x1b\\")
}

/// Visible length without ANSI color/link escape codes.
pub fn visible_len(text: &str) -> usize {
    let bytes = text.as_bytes();
    let mut i = 0usize;
    let mut count = 0usize;
    while i < bytes.len() {
        if bytes[i] == 0x1b {
            if i + 1 < bytes.len() && bytes[i + 1] == b'[' {
                i += 2;
                while i < bytes.len() && !(0x40..=0x7e).contains(&bytes[i]) {
                    i += 1;
                }
                if i < bytes.len() {
                    i += 1;
                }
            } else if i + 1 < bytes.len() && bytes[i + 1] == b']' {
                i += 2;
                while i < bytes.len() {
                    if bytes[i] == 0x07 {
                        i += 1;
                        break;
                    }
                    if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'\\' {
                        i += 2;
                        break;
                    }
                    i += 1;
                }
            } else {
                i += 1;
            }
            continue;
        }
        let ch = text[i..].chars().next().unwrap_or('\u{fffd}');
        count += 1;
        i += ch.len_utf8();
    }
    count
}

/// Splits text into ANSI escape tokens and visible character tokens.
fn tokens(text: &str) -> Vec<(&str, usize)> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == 0x1b {
            let start = i;
            if i + 1 < bytes.len() && bytes[i + 1] == b'[' {
                i += 2;
                while i < bytes.len() && !(0x40..=0x7e).contains(&bytes[i]) {
                    i += 1;
                }
                if i < bytes.len() {
                    i += 1;
                }
            } else if i + 1 < bytes.len() && bytes[i + 1] == b']' {
                i += 2;
                while i < bytes.len() {
                    if bytes[i] == 0x07 {
                        i += 1;
                        break;
                    }
                    if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'\\' {
                        i += 2;
                        break;
                    }
                    i += 1;
                }
            } else {
                i += 1;
            }
            out.push((&text[start..i], 0));
            continue;
        }
        let ch = text[i..].chars().next().unwrap_or('\u{fffd}');
        let end = i + ch.len_utf8();
        out.push((&text[i..end], 1));
        i = end;
    }
    out
}

fn truncate_visible(text: &str, max: usize, keep_end: bool) -> String {
    if visible_len(text) <= max {
        return text.to_string();
    }
    if max == 0 {
        return String::new();
    }
    let toks = tokens(text);
    let visible: Vec<usize> = toks
        .iter()
        .enumerate()
        .filter(|(_, (_, w))| *w > 0)
        .map(|(idx, _)| idx)
        .collect();
    let keep = max.saturating_sub(1);
    let skip = visible.len().saturating_sub(keep);
    let (start_vis, end_vis) = if keep_end {
        (skip, visible.len())
    } else {
        (0, keep)
    };
    let first_idx = visible[start_vis];
    let last_idx = visible[end_vis - 1];
    let mut out = String::new();
    let mut added_ellipsis = false;
    for (idx, (tok, w)) in toks.iter().enumerate() {
        if *w == 0 {
            // Keep escape starts from the beginning and resets from the end.
            if idx <= last_idx {
                out.push_str(tok);
            }
            continue;
        }
        if idx < first_idx {
            if keep_end && !added_ellipsis {
                out.push('…');
                added_ellipsis = true;
            }
            continue;
        }
        if idx > last_idx {
            break;
        }
        out.push_str(tok);
        if !keep_end && !added_ellipsis && idx == last_idx {
            out.push('…');
            added_ellipsis = true;
        }
    }
    if !added_ellipsis {
        if keep_end {
            out.insert(0, '…');
        } else {
            out.push('…');
        }
    }
    out
}

pub fn clear_screen() {
    let c = caps();
    if !c.tty {
        return;
    }
    flush();
    if c.ansi {
        print!("\x1b[2J\x1b[H");
        flush();
        return;
    }
    #[cfg(windows)]
    let _ = std::process::Command::new("cmd").args(["/C", "cls"]).status();
    #[cfg(not(windows))]
    let _ = std::process::Command::new("clear").status();
}

pub fn read_line() -> Option<String> {
    let mut line = String::new();
    match io::stdin().read_line(&mut line) {
        Ok(0) => None,
        Ok(_) => Some(line.trim_end_matches(['\r', '\n']).to_string()),
        Err(_) => None,
    }
}

pub fn prompt(prompt_text: &str) -> Option<String> {
    print!("{}", color(prompt_text, &[COLOR_CYAN, COLOR_BOLD]));
    flush();
    read_line()
}

pub fn confirmed(lang: Lang, question: &str) -> bool {
    let question = lang.tr_worker(question);
    let yes = color("y", &[COLOR_GREEN]);
    let no = color("n", &[COLOR_RED]);
    print!("  [?] {question} ({yes}/{no}): ");
    flush();
    let Some(ans) = read_line() else {
        return false;
    };
    matches!(
        ans.trim().to_lowercase().as_str(),
        "y" | "yes" | "д" | "да"
    )
}

pub fn captcha_prompt(lang: Lang, message: &str) -> bool {
    let message = lang.tr_worker(message);
    loop {
        let (question, expected) = generate_math_captcha();
        println!("  [?] {message}");
        let prompt_text = format!(
            "        {question} ({}): ",
            color(t(lang, "ответ", "answer"), &[COLOR_CYAN])
        );
        print!("{}", color(&prompt_text, &[]));
        flush();
        let Some(raw) = read_line() else {
            return false;
        };
        let raw = raw.trim();
        if raw.is_empty() {
            return false;
        }
        if raw == expected {
            return true;
        }
        warn(t(
            lang,
            "Неверный ответ. Попробуйте с новой капчей.",
            "Incorrect answer. Try again with a new CAPTCHA.",
        ));
    }
}

// ─── Log lines ────────────────────────────────────────────────────────────────

fn log_tag(level: LogLevel) -> (&'static str, &'static [&'static str]) {
    match level {
        LogLevel::Info => ("[*]", &[]),
        LogLevel::Hint => ("[i]", &[COLOR_DIM]),
        LogLevel::Ok => ("[+]", &[COLOR_GREEN, COLOR_BOLD]),
        LogLevel::Warn => ("[!]", &[COLOR_YELLOW]),
        LogLevel::Error => ("[!]", &[COLOR_RED]),
        LogLevel::Cancel => ("[x]", &[COLOR_DIM]),
    }
}

pub fn print_log_key(lang: Lang, level: LogLevel, key: LogKey, args: &[String]) {
    let line = lang.log_line(level, key, args);
    if key.is_step() {
        let mut chars = line.chars();
        let marker = chars.next().unwrap_or('•');
        let rest: String = chars.collect();
        let marker_colored = match level {
            LogLevel::Ok => color(&marker.to_string(), &[COLOR_GREEN, COLOR_BOLD]),
            LogLevel::Error => color(&marker.to_string(), &[COLOR_RED, COLOR_BOLD]),
            _ => color(&marker.to_string(), &[COLOR_DIM]),
        };
        println!("  {marker_colored}{rest}");
    } else {
        let (tag, styles) = log_tag(level);
        let text = format!("  {tag} {line}");
        if styles.is_empty() {
            println!("{text}");
        } else {
            println!("{}", color(&text, styles));
        }
    }
    flush();
}

pub fn print_raw_log(level: LogLevel, message: &str) {
    let (tag, styles) = log_tag(level);
    let text = format!("  {tag} {message}");
    if styles.is_empty() {
        println!("{text}");
    } else {
        println!("{}", color(&text, styles));
    }
    flush();
}

pub fn info(message: &str) {
    println!("  [*] {message}");
}

pub fn hint(message: &str) {
    println!("{}", color(&format!("  [i] {message}"), &[COLOR_DIM]));
}

pub fn ok(message: &str) {
    println!("{}", color(&format!("  [+] {message}"), &[COLOR_GREEN, COLOR_BOLD]));
}

pub fn warn(message: &str) {
    println!("{}", color(&format!("  [!] {message}"), &[COLOR_YELLOW]));
}

pub fn err(message: &str) {
    println!("{}", color(&format!("  [!] {message}"), &[COLOR_RED]));
}

pub fn cancel(message: &str) {
    println!("{}", color(&format!("  [x] {message}"), &[COLOR_DIM]));
}

// ─── Frames, banner and panels ───────────────────────────────────────────────

pub fn frame_border(left_ch: &str, fill_ch: &str, right_ch: &str, accent: &str) -> String {
    let fill = fill_ch.repeat(BANNER_INNER_WIDTH);
    color(
        &format!("{left_ch}{fill}{right_ch}"),
        &[accent, COLOR_BOLD],
    )
}

pub fn frame_row(left: &str, right: &str, accent: &str) -> String {
    let max = BANNER_INNER_WIDTH;
    let left_str = format!("  {left}");
    let lv = visible_len(&left_str);
    let max_right = max.saturating_sub(lv + 1);
    let right_owned = if visible_len(right) > max_right {
        truncate_visible(right, max_right, true)
    } else {
        right.to_string()
    };
    let rv = visible_len(&right_owned);
    let fill = max.saturating_sub(lv + rv + 1);
    let body = format!("{left_str}{}{right_owned} ", " ".repeat(fill));
    format!(
        "{}{}{}",
        color("║", &[accent, COLOR_BOLD]),
        body,
        color("║", &[accent, COLOR_BOLD])
    )
}

pub fn print_banner() {
    let title_left = color("Open AG Patcher", &[COLOR_BOLD]);
    let title_right = color(&format!("v{VERSION}"), &[COLOR_GREEN, COLOR_BOLD]);
    let label_col = 12usize;
    let telegram = format!(
        "{}{}",
        color(&format!("{:<label_col$}", "Telegram"), &[COLOR_YELLOW]),
        link(
            "https://t.me/avencoresyt",
            "t.me/avencoresyt",
            &[COLOR_DIM, COLOR_UNDERLINE]
        )
    );
    let youtube = format!(
        "{}{}",
        color(&format!("{:<label_col$}", "YouTube"), &[COLOR_YELLOW]),
        link(
            "https://youtube.com/@avencores",
            "youtube.com/@avencores",
            &[COLOR_DIM, COLOR_UNDERLINE]
        )
    );

    println!();
    println!("  {}", frame_border("╔", "═", "╗", COLOR_CYAN));
    println!("  {}", frame_row(&title_left, &title_right, COLOR_CYAN));
    println!(
        "  {}",
        frame_row(
            &color("Region bypass for Antigravity", &[COLOR_CYAN]),
            "",
            COLOR_CYAN
        )
    );
    println!(
        "  {}",
        frame_row(
            &color("Clean • No keys • No telemetry", &[COLOR_GREEN]),
            "",
            COLOR_CYAN
        )
    );
    println!("  {}", frame_border("╟", "─", "╢", COLOR_CYAN));
    println!("  {}", frame_row(&telegram, "", COLOR_CYAN));
    println!("  {}", frame_row(&youtube, "", COLOR_CYAN));
    println!("  {}", frame_border("╚", "═", "╝", COLOR_CYAN));
    println!();
}

/// Renders a compact framed summary panel for operation results.
pub fn print_panel(title: &str, rows: &[(String, String)], accent: &str) {
    println!();
    println!("  {}", frame_border("╔", "═", "╗", accent));
    println!(
        "  {}",
        frame_row(&color(title, &[COLOR_BOLD]), "", accent)
    );
    println!("  {}", frame_border("╟", "─", "╢", accent));
    for (label, value) in rows {
        let label_text = color(&format!("{label}:"), &[COLOR_WHITE]);
        let value_text = if value.contains("\x1b[") {
            value.clone()
        } else {
            color(value, &[COLOR_CYAN])
        };
        println!(
            "  {}",
            frame_row(&label_text, &value_text, accent)
        );
    }
    println!("  {}", frame_border("╚", "═", "╝", accent));
    println!();
}

pub fn print_report_panel(lang: Lang, report: &OpReport) {
    let title = lang.localize_report(&report.title);
    let rows: Vec<(String, String)> = report
        .rows
        .iter()
        .map(|(key, value)| {
            (
                lang.localize_report(key),
                lang.localize_report(value),
            )
        })
        .collect();
    let accent = if report.success {
        COLOR_GREEN
    } else {
        COLOR_RED
    };
    print_panel(&title, &rows, accent);
}

// ─── Menu helpers ────────────────────────────────────────────────────────────

pub fn print_menu_section(title: &str) {
    let label = format!(" {title} ");
    let visible = label.chars().count();
    let dashes = MENU_WIDTH.saturating_sub(visible + 1).max(1);
    let line = format!(
        "{}{}{}",
        color("─", &[COLOR_GRAY]),
        color(&label, &[COLOR_CYAN, COLOR_BOLD]),
        color(&"─".repeat(dashes), &[COLOR_GRAY])
    );
    println!("  {line}");
}

pub fn print_menu_row(number: &str, label: &str, hint_text: &str, accent: &str) {
    let num_part = if number.is_empty() {
        color("  ", &[COLOR_GRAY])
    } else {
        color(&format!("[{number}]"), &[accent, COLOR_BOLD])
    };
    let label_part = color(label, &[COLOR_WHITE]);
    let left = format!("  {num_part}  {label_part}");
    if hint_text.is_empty() {
        println!("{left}");
        return;
    }
    let left_visible = visible_len(&left);
    let gap = (MENU_WIDTH + 2)
        .saturating_sub(left_visible + visible_len(hint_text))
        .max(2);
    println!(
        "{left}{}{}",
        " ".repeat(gap),
        color(hint_text, &[COLOR_DIM])
    );
}

pub fn print_menu_footer(note: &str) {
    println!("  {}", color(&"─".repeat(MENU_WIDTH), &[COLOR_GRAY]));
    if !note.is_empty() {
        println!("  {}", color(note, &[COLOR_DIM]));
    }
}

pub fn print_path_examples(lang: Lang) {
    hint(t(lang, "Примеры путей:", "Path examples:"));
    println!(
        "      Windows: {}",
        color(
            r"C:\Users\Name\AppData\Local\Programs\Antigravity IDE",
            &[COLOR_YELLOW]
        )
    );
    println!(
        "      macOS:   {}",
        color("/Applications/Antigravity IDE.app", &[COLOR_YELLOW])
    );
    println!(
        "      Linux:   {}",
        color("/usr/share/antigravity-ide", &[COLOR_YELLOW])
    );
}

// ─── Target info and update notice ───────────────────────────────────────────

#[derive(Clone, Debug, Default)]
pub struct CliTargets {
    pub ide: Option<PathBuf>,
    pub manager: Option<PathBuf>,
    pub agy: Option<PathBuf>,
    pub vscode: Option<PathBuf>,
    pub vscode_agy: Option<PathBuf>,
}

impl CliTargets {
    pub fn primary_found(&self) -> bool {
        self.ide.is_some() || self.manager.is_some() || self.agy.is_some()
    }
}

fn kv(label: &str, value: &str, value_color: &str) {
    println!("      {:<9}{}", label, color(value, &[value_color]));
}

pub fn print_target_info(lang: Lang, targets: &CliTargets, show_search_line: bool) {
    if show_search_line {
        info(t(
            lang,
            "Поиск установок...",
            "Searching for installations...",
        ));
    }

    // 1. Antigravity IDE
    print_menu_section("ANTIGRAVITY IDE");
    match &targets.ide {
        Some(path) => {
            kv("Target:", &path.display().to_string(), COLOR_CYAN);
            if path.is_file() {
                match std::fs::read_to_string(path) {
                    Ok(content) => {
                        kv("Status:", t(lang, "найдено", "found"), COLOR_GREEN);
                        let patched = ide_patcher::is_already_patched(&content);
                        kv(
                            "Patch:",
                            if patched {
                                t(lang, "уже пропатчено", "already patched")
                            } else {
                                t(lang, "не пропатчено", "not patched")
                            },
                            if patched { COLOR_YELLOW } else { COLOR_GREEN },
                        );
                    }
                    Err(_) => {
                        kv("Status:", t(lang, "нечитаемо", "unreadable"), COLOR_RED);
                        kv("Patch:", t(lang, "нечитаемо", "unreadable"), COLOR_RED);
                    }
                }
                let (_, version) = check_ag_version(path);
                kv(
                    "Version:",
                    version
                        .as_deref()
                        .unwrap_or(t(lang, "не определена", "not detected")),
                    if version.is_some() {
                        COLOR_GREEN
                    } else {
                        COLOR_YELLOW
                    },
                );
                let size = file_size(path);
                kv(
                    "Size:",
                    &format_bytes(size),
                    if size > 0 { COLOR_GREEN } else { COLOR_YELLOW },
                );
            } else {
                kv("Status:", t(lang, "не найдено", "not found"), COLOR_RED);
            }
        }
        None => {
            kv(
                "Target:",
                t(lang, "Не найдено", "Not found"),
                COLOR_CYAN,
            );
            kv("Status:", t(lang, "не найдено", "not found"), COLOR_RED);
        }
    }
    println!();

    // 2. Antigravity 2.0
    print_menu_section("ANTIGRAVITY 2.0");
    match &targets.manager {
        Some(path) => {
            kv("Target:", &path.display().to_string(), COLOR_CYAN);
            if path.is_file() {
                kv("Status:", t(lang, "найдено", "found"), COLOR_GREEN);
                let patched = manager_patcher::is_already_patched(path);
                kv(
                    "Patch:",
                    if patched {
                        t(lang, "уже пропатчено", "already patched")
                    } else {
                        t(lang, "не пропатчено", "not patched")
                    },
                    if patched { COLOR_YELLOW } else { COLOR_GREEN },
                );
                let version = get_antigravity_version(path);
                kv(
                    "Version:",
                    version
                        .as_deref()
                        .unwrap_or(t(lang, "не определена", "not detected")),
                    if version.is_some() {
                        COLOR_GREEN
                    } else {
                        COLOR_YELLOW
                    },
                );
                let size = file_size(path);
                kv(
                    "Size:",
                    &format_bytes(size),
                    if size > 0 { COLOR_GREEN } else { COLOR_YELLOW },
                );
            } else {
                kv("Status:", t(lang, "не найдено", "not found"), COLOR_YELLOW);
            }
        }
        None => {
            kv(
                "Target:",
                t(lang, "Не найдено", "Not found"),
                COLOR_CYAN,
            );
            kv("Status:", t(lang, "не найдено", "not found"), COLOR_YELLOW);
        }
    }
    println!();

    // 3. Antigravity CLI
    print_menu_section("ANTIGRAVITY CLI");
    match &targets.agy {
        Some(path) => {
            kv("Target:", &path.display().to_string(), COLOR_CYAN);
            if path.is_file() {
                kv("Status:", t(lang, "найдено", "found"), COLOR_GREEN);
                let patched = agy_patcher::is_already_patched(path);
                kv(
                    "Patch:",
                    if patched {
                        t(lang, "уже пропатчено", "already patched")
                    } else {
                        t(lang, "не пропатчено", "not patched")
                    },
                    if patched { COLOR_YELLOW } else { COLOR_GREEN },
                );
                let size = file_size(path);
                kv(
                    "Size:",
                    &format_bytes(size),
                    if size > 0 { COLOR_GREEN } else { COLOR_YELLOW },
                );
            } else {
                kv("Status:", t(lang, "не найдено", "not found"), COLOR_YELLOW);
            }
        }
        None => {
            kv(
                "Target:",
                t(lang, "Не найдено", "Not found"),
                COLOR_CYAN,
            );
            kv("Status:", t(lang, "не найдено", "not found"), COLOR_YELLOW);
        }
    }
    println!();

    // 4. Antigravity VS Code extension (extension.js + downloaded agy binary)
    print_menu_section("ANTIGRAVITY VS CODE EXTENSION");
    match &targets.vscode {
        Some(path) => {
            kv("Target:", &path.display().to_string(), COLOR_CYAN);
            if path.is_file() {
                kv("Status:", t(lang, "найдено", "found"), COLOR_GREEN);
                match std::fs::read_to_string(path) {
                    Ok(content) => {
                        let patched = vscode_patcher::is_already_patched(&content);
                        kv(
                            "Patch:",
                            if patched {
                                t(lang, "уже пропатчено", "already patched")
                            } else {
                                t(lang, "не пропатчено", "not patched")
                            },
                            if patched { COLOR_YELLOW } else { COLOR_GREEN },
                        );
                    }
                    Err(_) => {
                        kv("Patch:", t(lang, "нечитаемо", "unreadable"), COLOR_RED);
                    }
                }
                let size = file_size(path);
                kv(
                    "Size:",
                    &format_bytes(size),
                    if size > 0 { COLOR_GREEN } else { COLOR_YELLOW },
                );
            } else {
                kv("Status:", t(lang, "не найдено", "not found"), COLOR_YELLOW);
            }
        }
        None => {
            kv(
                "Target:",
                t(lang, "Не найдено", "Not found"),
                COLOR_CYAN,
            );
            kv("Status:", t(lang, "не найдено", "not found"), COLOR_YELLOW);
        }
    }

    println!();

    match &targets.vscode_agy {
        Some(path) => {
            kv("AGY Bin:", &path.display().to_string(), COLOR_CYAN);
            if path.is_file() {
                kv("Status:", t(lang, "найдено", "found"), COLOR_GREEN);
                let patched = agy_patcher::is_already_patched(path);
                kv(
                    "Patch:",
                    if patched {
                        t(lang, "уже пропатчено", "already patched")
                    } else {
                        t(lang, "не пропатчено", "not patched")
                    },
                    if patched { COLOR_YELLOW } else { COLOR_GREEN },
                );
                let size = file_size(path);
                kv(
                    "Size:",
                    &format_bytes(size),
                    if size > 0 { COLOR_GREEN } else { COLOR_YELLOW },
                );
            } else {
                kv("Status:", t(lang, "не найдено", "not found"), COLOR_YELLOW);
            }
        }
        None => {
            kv(
                "AGY Bin:",
                t(lang, "Не найдено", "Not found"),
                COLOR_CYAN,
            );
            kv("Status:", t(lang, "не найдено", "not found"), COLOR_YELLOW);
        }
    }
}

pub fn print_update_status_notice(lang: Lang) {
    match get_last_update_result() {
        Some(UpdateResult::NetworkError) => {
            let title = t(
                lang,
                "ВНИМАНИЕ: не удалось проверить обновления (ошибка сети)",
                "WARNING: Update check failed (network error)",
            );
            let line2 = t(
                lang,
                "Включите VPN, чтобы проверить обновления на SourceForge",
                "Turn on VPN to check for updates on SourceForge",
            );
            let vpn_link = link(
                GOIDA_VPN_URL,
                "goida-vpn-configs",
                &[COLOR_CYAN, COLOR_UNDERLINE],
            );
            let line3 = format!(
                "{}: {vpn_link}",
                t(lang, "Бесплатные VPN-конфиги", "Free VPN configs")
            );
            println!("  {}", frame_border("╔", "═", "╗", COLOR_YELLOW));
            println!(
                "  {}",
                frame_row(&color(title, &[COLOR_YELLOW, COLOR_BOLD]), "", COLOR_YELLOW)
            );
            println!(
                "  {}",
                frame_row(&color(line2, &[COLOR_CYAN, COLOR_BOLD]), "", COLOR_YELLOW)
            );
            println!(
                "  {}",
                frame_row(&color(&line3, &[COLOR_CYAN]), "", COLOR_YELLOW)
            );
            println!("  {}", frame_border("╚", "═", "╝", COLOR_YELLOW));
            println!();
        }
        Some(UpdateResult::UpdateAvailable { tag, url }) => {
            info(&format!(
                "{}: {} ({}: {})",
                t(lang, "Доступна новая версия", "New version available"),
                color(&tag, &[COLOR_GREEN, COLOR_BOLD]),
                t(lang, "текущая", "current"),
                color(VERSION, &[COLOR_YELLOW])
            ));
            hint(&format!(
                "{}: {}",
                t(lang, "Скачать", "Download"),
                color(&url, &[COLOR_CYAN])
            ));
            println!();
        }
        Some(UpdateResult::UpToDate) => {
            ok(&format!(
                "{} (v{VERSION})",
                t(lang, "Патчер актуален", "Patcher is up to date")
            ));
            println!();
        }
        None => {}
    }
}

pub fn show_about(lang: Lang) {
    clear_screen();
    print_banner();
    print_menu_section(t(
        lang,
        "О ПРОГРАММЕ OPEN AG PATCHER",
        "ABOUT OPEN AG PATCHER",
    ));
    println!();
    println!(
        "  {} {}",
        color("Open AG Patcher", &[COLOR_BOLD, COLOR_CYAN]),
        color(&format!("v{VERSION}"), &[COLOR_GREEN, COLOR_BOLD])
    );
    println!("  {}", lang.t(Text::AboutTagline));
    println!("  {}", lang.t(Text::AboutProducts));
    println!();
    hint(&format!("{}:", lang.t(Text::WhatGetsPatched)));
    println!(
        "   • {} — {}",
        color("Antigravity IDE", &[COLOR_GREEN]),
        lang.t(Text::IdeFeature)
    );
    println!(
        "   • {} — {}",
        color("Antigravity 2.0", &[COLOR_GREEN]),
        lang.t(Text::ManagerFeature)
    );
    println!(
        "   • {} — {}",
        color("Antigravity CLI", &[COLOR_GREEN]),
        lang.t(Text::AgyFeature)
    );
    println!(
        "   • {} — {}",
        color("VS Code Extension", &[COLOR_GREEN]),
        lang.t(Text::VscodeFeature)
    );
    println!(
        "   • {} — {}",
        color(t(lang, "Резервные копии", "Backup & Restore"), &[COLOR_GREEN]),
        t(
            lang,
            "безопасные, полностью обратимые изменения",
            "safe, fully reversible modifications"
        )
    );
    println!();
    hint(&format!("{}:", lang.t(Text::AuthorCommunities)));
    let tg_main = link(
        "https://t.me/avencoresyt",
        "t.me/avencoresyt",
        &[COLOR_CYAN, COLOR_UNDERLINE],
    );
    let tg_chat = link(
        "https://t.me/avencoreschat",
        "t.me/avencoreschat",
        &[COLOR_CYAN, COLOR_UNDERLINE],
    );
    let yt = link(
        "https://youtube.com/@avencores",
        "youtube.com/@avencores",
        &[COLOR_CYAN, COLOR_UNDERLINE],
    );
    let vk = link(
        "https://vk.ru/avencoresreuploads",
        "vk.ru/avencoresreuploads",
        &[COLOR_CYAN, COLOR_UNDERLINE],
    );
    let dz = link(
        "https://dzen.ru/avencores",
        "dzen.ru/avencores",
        &[COLOR_CYAN, COLOR_UNDERLINE],
    );
    let gitlab = link(
        REPOSITORY_URL,
        "gitlab.com/avencores/open-antigravity-patcher",
        &[COLOR_CYAN, COLOR_UNDERLINE],
    );
    println!("   • {}", lang.t(Text::Author));
    println!(
        "   • Telegram: {tg_main} ({}: {tg_chat})",
        t(lang, "Чат", "Chat")
    );
    println!("   • YouTube:  {yt}");
    println!("   • VK:       {vk}");
    println!("   • Dzen:     {dz}");
    println!("   • GitLab:   {gitlab}");
    println!();
    hint(&format!("{}:", lang.t(Text::SupportAuthor)));
    let card_data_url = format!(
        "data:text/plain;charset=utf-8,{}",
        CARD_NUMBER.replace(' ', "%20")
    );
    let card = link(
        &card_data_url,
        CARD_NUMBER,
        &[COLOR_BOLD, COLOR_WHITE, COLOR_UNDERLINE],
    );
    println!("   • {}: {card}", color("SBER", &[COLOR_GREEN]));
    println!();
    hint(&format!("{}:", t(lang, "Лицензия", "License")));
    let attr1 = link(
        ELIGIBILITY_PATCHER_URL,
        "eligibility-antigravity-patcher",
        &[COLOR_CYAN, COLOR_UNDERLINE],
    );
    let attr2 = link(
        AG_UNBLOCK_RS_URL,
        "ag-unblock-rs",
        &[COLOR_CYAN, COLOR_UNDERLINE],
    );
    println!(
        "   • {}{}{}{}{}",
        lang.t(Text::LicensePrefix),
        attr1,
        lang.t(Text::LicenseMid),
        attr2,
        lang.t(Text::LicenseSuffix)
    );
}
