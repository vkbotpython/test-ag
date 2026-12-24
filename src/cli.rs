use std::collections::HashSet;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use open_ag_patcher::agy::discovery::{find_agy_binary, resolve_agy_path};
use open_ag_patcher::agy::patcher as agy_patcher;
use open_ag_patcher::constants::VERSION;
use open_ag_patcher::flow_ext;
use open_ag_patcher::ide::discovery::{
    absolutize, check_ag_version, clean_path, expand_path, find_install_root, find_main_js,
};
use open_ag_patcher::ide::patcher as ide_patcher;
use open_ag_patcher::interaction::{Interaction, LogKey, LogLevel};
use open_ag_patcher::manager::discovery::{
    find_manager_binary, get_antigravity_version, resolve_manager_path,
};
use open_ag_patcher::manager::patcher as manager_patcher;
use open_ag_patcher::net;
use open_ag_patcher::utils::literal::get_status;
use open_ag_patcher::vscode::discovery::{
    find_extension_js, find_gemini_antigravity_binary, resolve_extension_path,
};
use open_ag_patcher::vscode::patcher as vscode_patcher;

use crate::gui::i18n::Lang;
use crate::gui::settings::{SavedPaths, load_settings, save_paths};

pub const SUPPORT_URL: &str = "https://t.me/avencoreschat";

#[derive(Clone, Debug)]
pub struct ParsedArgs {
    pub command: String,
    pub paths: Vec<PathBuf>,
    pub skip_node: bool,
    pub lang: Lang,
    pub lang_override: Option<Lang>,
    pub initial_arg: Option<String>,
    pub add_path: Option<String>,
    pub error: Option<String>,
}

impl ParsedArgs {
    pub fn is_gui(&self) -> bool {
        self.command == "gui"
    }

    pub fn gui_lang(&self) -> Option<Lang> {
        self.lang_override
    }

    pub fn gui_initial_arg(&self) -> Option<String> {
        self.initial_arg.clone().or_else(|| {
            self.paths
                .first()
                .map(|p| p.to_string_lossy().to_string())
        })
    }
}

fn t(lang: Lang, ru: &'static str, en: &'static str) -> &'static str {
    if lang == Lang::Ru { ru } else { en }
}

fn parse_lang_code(raw: &str) -> Option<Lang> {
    let lower = raw.trim().to_lowercase();
    if lower.is_empty() {
        return None;
    }
    let primary = lower
        .split(['-', '_', '.', '@'])
        .next()
        .unwrap_or_default();
    Lang::all()
        .iter()
        .copied()
        .find(|lang| lang.code() == primary)
}

fn env_lang_override() -> Option<Lang> {
    std::env::var("AG_UNBLOCK_LANG")
        .ok()
        .and_then(|v| parse_lang_code(&v))
}

fn normalize_cli_path(raw: &str) -> PathBuf {
    let cleaned = clean_path(raw);
    if cleaned.is_empty() {
        return PathBuf::new();
    }
    absolutize(&expand_path(&cleaned))
}

const COMMANDS: &[&str] = &[
    "gui",
    "menu",
    "status",
    "apply",
    "revert",
    "verify",
    "flow-ext",
    "add-path",
    "support",
    "help",
    "version",
];

pub fn parse_args(raw: &[String]) -> ParsedArgs {
    let env_lang = env_lang_override();
    let mut lang_override = env_lang;
    let mut parsed = ParsedArgs {
        command: String::new(),
        paths: Vec::new(),
        skip_node: false,
        lang: env_lang.unwrap_or(Lang::En),
        lang_override: None,
        initial_arg: None,
        add_path: None,
        error: None,
    };

    let mut add_path_parts: Vec<String> = Vec::new();
    let mut initial_parts: Vec<String> = Vec::new();
    let mut positional_only = false;
    let mut i = 0usize;

    while i < raw.len() {
        let arg = &raw[i];
        if positional_only {
            handle_positional(
                &mut parsed,
                &mut initial_parts,
                &mut add_path_parts,
                arg,
            );
            i += 1;
            continue;
        }
        if arg == "--" {
            positional_only = true;
            i += 1;
            continue;
        }
        if arg == "--lang" {
            if i + 1 >= raw.len() {
                parsed.error = Some("missing value for --lang".into());
                break;
            }
            lang_override = parse_lang_code(&raw[i + 1])
                .or(lang_override)
                .or(Some(Lang::En));
            i += 2;
            continue;
        }
        if let Some(val) = arg.strip_prefix("--lang=") {
            lang_override = parse_lang_code(val).or(lang_override).or(Some(Lang::En));
            i += 1;
            continue;
        }
        if arg == "--path" {
            if i + 1 >= raw.len() {
                parsed.error = Some("missing value for --path".into());
                break;
            }
            let p = normalize_cli_path(&raw[i + 1]);
            if !p.as_os_str().is_empty() {
                parsed.paths.push(p);
            }
            i += 2;
            continue;
        }
        if let Some(val) = arg.strip_prefix("--path=") {
            let p = normalize_cli_path(val);
            if !p.as_os_str().is_empty() {
                parsed.paths.push(p);
            }
            i += 1;
            continue;
        }
        if arg == "--no-node" {
            parsed.skip_node = true;
            i += 1;
            continue;
        }
        if arg == "--gui" {
            set_command(&mut parsed, "gui");
            i += 1;
            continue;
        }
        if arg == "--cli" {
            set_command(&mut parsed, "menu");
            i += 1;
            continue;
        }
        if arg == "-h" || arg == "--help" {
            set_command(&mut parsed, "help");
            i += 1;
            continue;
        }
        if arg == "-V" || arg == "--version" {
            set_command(&mut parsed, "version");
            i += 1;
            continue;
        }
        if arg == "--rollback" || arg == "-r" {
            i += 1;
            continue;
        }
        if arg.starts_with('-') {
            parsed.error = Some(format!("unknown option: {arg}"));
            break;
        }
        handle_positional(&mut parsed, &mut initial_parts, &mut add_path_parts, arg);
        i += 1;
    }

    if parsed.error.is_none() {
        if parsed.command.is_empty() {
            if initial_parts.is_empty() {
                parsed.command = "gui".into();
            } else {
                parsed.command = "gui".into();
            }
        }
        if parsed.command == "add-path" {
            if add_path_parts.is_empty() {
                parsed.error = Some("add-path requires a path".into());
            } else {
                parsed.add_path = Some(add_path_parts.join(" "));
            }
        }
        if parsed.command == "gui" && !initial_parts.is_empty() {
            parsed.initial_arg = Some(initial_parts.join(" "));
        }
        if parsed.command == "gui" && parsed.initial_arg.is_none() && !parsed.paths.is_empty() {
            parsed.initial_arg = Some(parsed.paths[0].to_string_lossy().to_string());
        }
    } else if parsed.command.is_empty() {
        parsed.command = "gui".into();
    }

    parsed.lang = lang_override.unwrap_or(Lang::En);
    parsed.lang_override = lang_override;
    parsed
}

fn set_command(parsed: &mut ParsedArgs, cmd: &str) {
    if parsed.command.is_empty() {
        parsed.command = cmd.into();
    } else if parsed.command != cmd {
        parsed.error = Some(format!(
            "unexpected command '{}' (already set to '{}')",
            cmd, parsed.command
        ));
    }
}

fn handle_positional(
    parsed: &mut ParsedArgs,
    initial_parts: &mut Vec<String>,
    add_path_parts: &mut Vec<String>,
    arg: &str,
) {
    if parsed.command.is_empty() {
        let lower = arg.to_lowercase();
        if COMMANDS.iter().any(|c| *c == lower) {
            parsed.command = lower;
            return;
        }
        // Preserve the historical GUI invocation: `open-ag-patcher <path>`.
        let as_path = normalize_cli_path(arg);
        let looks_like_path = arg.contains('/')
            || arg.contains('\\')
            || arg.starts_with('.')
            || arg.starts_with('~')
            || arg.contains(':')
            || as_path.exists();
        if looks_like_path {
            parsed.command = "gui".into();
            initial_parts.push(arg.to_string());
        } else {
            parsed.error = Some(format!("unknown command: {arg}"));
        }
        return;
    }
    if parsed.command == "add-path" {
        add_path_parts.push(arg.to_string());
        return;
    }
    if parsed.command == "gui" {
        initial_parts.push(arg.to_string());
        return;
    }
    parsed.error = Some(format!("unexpected argument: {arg}"));
}

pub fn print_usage(lang: Lang) {
    println!(
        "{}",
        t(
            lang,
            "Использование: open-ag-patcher [gui | --gui | --cli | menu | status | apply [--no-node] | revert | verify | flow-ext | add-path <путь> | support] [--path <путь>] [--lang ru|en]",
            "Usage: open-ag-patcher [gui | --gui | --cli | menu | status | apply [--no-node] | revert | verify | flow-ext | add-path <path> | support] [--path <path>] [--lang ru|en]"
        )
    );
    println!();
    println!("{}", t(lang, "Команды:", "Commands:"));
    println!(
        "  gui, --gui      {}",
        t(lang, "открыть GUI (по умолчанию без аргументов)", "open the GUI (default with no arguments)")
    );
    println!(
        "  --cli, menu     {}",
        t(lang, "открыть интерактивное консольное меню", "open the interactive console menu")
    );
    println!(
        "  status          {}",
        t(lang, "показать найденные цели, статус патча и DNS", "show detected targets, patch status and DNS")
    );
    println!(
        "  apply           {}",
        t(lang, "применить патчи (--no-node пропускает проверку Node.js)", "apply patches (--no-node skips Node.js syntax check)")
    );
    println!(
        "  revert          {}",
        t(lang, "восстановить оригиналы из резервных копий", "restore original files from backups")
    );
    println!(
        "  verify          {}",
        t(lang, "проверить DNS, TLS, IPv4/IPv6, GeoIP и ответ API 401", "check DNS, TLS, IPv4/IPv6, GeoIP and API 401 probe")
    );
    println!(
        "  flow-ext        {}",
        t(lang, "распаковать расширение Google Flow и показать инструкцию", "extract the Google Flow extension and print the install guide")
    );
    println!(
        "  add-path <path> {}",
        t(lang, "сохранить пользовательский путь к цели", "save a custom target path")
    );
    println!(
        "  support         {}",
        t(lang, "открыть чат поддержки в браузере", "open the support chat in a browser")
    );
    println!(
        "  help, --help    {}",
        t(lang, "показать эту справку", "show this help")
    );
    println!(
        "  version         {}",
        t(lang, "показать версию", "show version")
    );
    println!();
    println!(
        "  --path <path>   {}",
        t(lang, "работать строго с указанным файлом/папкой (можно повторять)", "strictly scope work to the given file/folder (repeatable)")
    );
    println!(
        "  --lang ru|en    {}",
        t(lang, "язык интерфейса/вывода; также поддерживается AG_UNBLOCK_LANG", "interface/output language; AG_UNBLOCK_LANG is also supported")
    );
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TargetKind {
    Ide,
    Manager,
    Agy,
    VscodeJs,
    VscodeAgy,
}

#[derive(Clone, Debug)]
struct Target {
    kind: TargetKind,
    path: PathBuf,
}

fn kind_title(kind: TargetKind) -> &'static str {
    match kind {
        TargetKind::Ide => "Antigravity IDE",
        TargetKind::Manager => "Antigravity 2.0 (language_server)",
        TargetKind::Agy => "Antigravity CLI (agy)",
        TargetKind::VscodeJs => "Antigravity VS Code extension (extension.js)",
        TargetKind::VscodeAgy => "VS Code downloaded agy binary",
    }
}

fn backup_path_for(kind: TargetKind, path: &Path) -> PathBuf {
    let ext = match kind {
        TargetKind::Ide => ".bak",
        TargetKind::Manager | TargetKind::Agy | TargetKind::VscodeAgy => ".agybak",
        TargetKind::VscodeJs => ".vscodebak",
    };
    PathBuf::from(format!("{}{}", path.display(), ext))
}

fn push_unique(out: &mut Vec<Target>, target: Target) {
    if target
        .path
        .as_os_str()
        .is_empty()
    {
        return;
    }
    let same = out.iter().any(|existing| {
        existing.kind == target.kind && existing.path == target.path
    });
    if !same {
        out.push(target);
    }
}

fn targets_from_explicit_path(path: &Path) -> Vec<Target> {
    let mut out = Vec::new();
    if path.is_file() {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_lowercase();
        let kind = if name == "main.js" {
            Some(TargetKind::Ide)
        } else if name.starts_with("language_server") {
            Some(TargetKind::Manager)
        } else if name == "extension.js" {
            Some(TargetKind::VscodeJs)
        } else if name == "agy" || name == "agy.exe" {
            Some(TargetKind::Agy)
        } else if name == "antigravity" || name == "antigravity.exe" {
            let path_lower = path.to_string_lossy().to_lowercase();
            if path_lower.contains(".gemini") {
                Some(TargetKind::VscodeAgy)
            } else {
                Some(TargetKind::Agy)
            }
        } else {
            None
        };
        if let Some(kind) = kind {
            push_unique(
                &mut out,
                Target {
                    kind,
                    path: path.to_path_buf(),
                },
            );
        }
        return out;
    }
    if path.is_dir() {
        if let Some(main_js) = find_main_js(path) {
            push_unique(
                &mut out,
                Target {
                    kind: TargetKind::Ide,
                    path: main_js,
                },
            );
        }
        let raw = path.to_string_lossy().to_string();
        if let Some(manager) = resolve_manager_path(&raw) {
            if manager.is_file() {
                push_unique(
                    &mut out,
                    Target {
                        kind: TargetKind::Manager,
                        path: manager,
                    },
                );
            }
        }
        if let Some(extension) = resolve_extension_path(&raw) {
            if extension.is_file() {
                push_unique(
                    &mut out,
                    Target {
                        kind: TargetKind::VscodeJs,
                        path: extension,
                    },
                );
            }
        }
        if let Some(agy) = resolve_agy_path(&raw) {
            if agy.is_file() {
                push_unique(
                    &mut out,
                    Target {
                        kind: TargetKind::Agy,
                        path: agy,
                    },
                );
            }
        }
    }
    out
}

fn discover_targets(extra_paths: &[PathBuf]) -> Vec<Target> {
    if !extra_paths.is_empty() {
        let mut out = Vec::new();
        for path in extra_paths {
            for target in targets_from_explicit_path(path) {
                push_unique(&mut out, target);
            }
        }
        return out;
    }

    let saved = load_settings().paths;
    let mut out = Vec::new();

    let ide = saved
        .main_js
        .filter(|p| p.is_file())
        .or_else(|| {
            std::env::current_dir()
                .ok()
                .map(|d| d.join("main.js"))
                .filter(|p| p.is_file())
        })
        .or_else(|| find_install_root().and_then(|root| find_main_js(&root)));
    if let Some(path) = ide {
        push_unique(
            &mut out,
            Target {
                kind: TargetKind::Ide,
                path,
            },
        );
    }

    let manager = saved
        .manager
        .filter(|p| p.is_file())
        .or_else(find_manager_binary);
    if let Some(path) = manager {
        push_unique(
            &mut out,
            Target {
                kind: TargetKind::Manager,
                path,
            },
        );
    }

    let agy = saved.agy.filter(|p| p.is_file()).or_else(find_agy_binary);
    if let Some(path) = agy {
        push_unique(
            &mut out,
            Target {
                kind: TargetKind::Agy,
                path,
            },
        );
    }

    let vscode = saved
        .vscode
        .filter(|p| p.is_file())
        .or_else(find_extension_js);
    if let Some(path) = vscode {
        push_unique(
            &mut out,
            Target {
                kind: TargetKind::VscodeJs,
                path,
            },
        );
    }

    let vscode_agy = saved
        .vscode_agy
        .filter(|p| p.is_file())
        .or_else(find_gemini_antigravity_binary);
    if let Some(path) = vscode_agy {
        push_unique(
            &mut out,
            Target {
                kind: TargetKind::VscodeAgy,
                path,
            },
        );
    }

    out
}

struct CliInteraction {
    lang: Lang,
}

impl Interaction for CliInteraction {
    fn log(&self, _level: LogLevel, message: &str) {
        println!("{message}");
        let _ = io::stdout().flush();
    }

    fn log_key(&self, level: LogLevel, key: LogKey, args: Vec<String>) {
        println!("{}", self.lang.log_line(level, key, &args));
        let _ = io::stdout().flush();
    }

    fn confirm(&self, _question: &str) -> bool {
        // CLI commands are intentionally non-interactive; explicit user intent
        // is expressed by running `apply` / `revert`.
        true
    }

    fn confirm_with_captcha(&self, _message: &str) -> bool {
        true
    }
}

fn cmd_status(extra_paths: &[PathBuf], lang: Lang) {
    let targets = discover_targets(extra_paths);
    println!(
        "=== {} (v{VERSION}) ===",
        t(lang, "Статус Open AG Patcher", "Open AG Patcher status")
    );
    if targets.is_empty() {
        println!(
            "  {}",
            t(lang, "Цели Antigravity не найдены.", "No Antigravity targets found.")
        );
    }
    for target in &targets {
        println!("  {}: {}", kind_title(target.kind), target.path.display());
        let patched = match target.kind {
            TargetKind::Ide => match fs::read_to_string(&target.path) {
                Ok(content) => Some(ide_patcher::is_already_patched(&content)),
                Err(e) => {
                    println!(
                        "    {}: {e}",
                        t(lang, "ошибка чтения", "read error")
                    );
                    None
                }
            },
            TargetKind::VscodeJs => match fs::read_to_string(&target.path) {
                Ok(content) => Some(vscode_patcher::is_already_patched(&content)),
                Err(e) => {
                    println!(
                        "    {}: {e}",
                        t(lang, "ошибка чтения", "read error")
                    );
                    None
                }
            },
            TargetKind::Manager | TargetKind::Agy | TargetKind::VscodeAgy => {
                let (status, _) = get_status(&target.path);
                match status {
                    "patched" => Some(true),
                    "unpatched" => Some(false),
                    _ => None,
                }
            }
        };
        match patched {
            Some(true) => println!(
                "    {}: {}",
                t(lang, "Статус", "Status"),
                t(lang, "ПРОПАТЧЕНО", "PATCHED")
            ),
            Some(false) => println!(
                "    {}: {}",
                t(lang, "Статус", "Status"),
                t(lang, "НЕ ПРОПАТЧЕНО", "NOT PATCHED")
            ),
            None => println!(
                "    {}: {}",
                t(lang, "Статус", "Status"),
                t(lang, "НЕИЗВЕСТНО", "UNKNOWN")
            ),
        }
        if target.kind == TargetKind::Ide {
            let (_, version) = check_ag_version(&target.path);
            if let Some(v) = version {
                println!("    {}: {v}", t(lang, "Версия", "Version"));
            }
        } else if target.kind == TargetKind::Manager {
            if let Some(v) = get_antigravity_version(&target.path) {
                println!("    {}: {v}", t(lang, "Версия", "Version"));
            }
        }
        let backup = backup_path_for(target.kind, &target.path);
        println!(
            "    {}: {} ({})",
            t(lang, "Резервная копия", "Backup"),
            backup.display(),
            if backup.exists() {
                t(lang, "есть", "present")
            } else {
                t(lang, "нет", "missing")
            }
        );
    }

    println!();
    println!("=== {} ===", t(lang, "DNS", "DNS"));
    for host in net::GATE_HOSTS
        .iter()
        .chain(std::iter::once(&net::AUTH_HOST))
    {
        let ips = net::resolve_v4(host);
        if ips.is_empty() {
            println!(
                "  {host}: {}",
                t(lang, "НЕ РАЗРЕШЁН", "UNRESOLVED")
            );
        } else {
            let joined = ips
                .iter()
                .map(|ip| ip.to_string())
                .collect::<Vec<_>>()
                .join(", ");
            println!("  {host}: {joined}");
        }
    }
}

fn cmd_apply(extra_paths: &[PathBuf], skip_node: bool, lang: Lang) {
    let targets = discover_targets(extra_paths);
    if targets.is_empty() {
        println!(
            "{}",
            t(lang, "Цели Antigravity не найдены.", "No Antigravity targets found.")
        );
        return;
    }
    let ui = CliInteraction { lang };
    let mut seen: HashSet<PathBuf> = HashSet::new();
    for target in targets {
        let key = fs::canonicalize(&target.path).unwrap_or_else(|_| target.path.clone());
        if !seen.insert(key) {
            continue;
        }
        println!("--- {} ---", kind_title(target.kind));
        match target.kind {
            TargetKind::Ide => {
                let _ = ide_patcher::do_patch_with_options(&target.path, &ui, skip_node);
            }
            TargetKind::Manager => {
                let _ = manager_patcher::do_patch_manager(&target.path, &ui);
            }
            TargetKind::Agy | TargetKind::VscodeAgy => {
                let _ = agy_patcher::do_patch_agy(&target.path, &ui);
            }
            TargetKind::VscodeJs => {
                let _ = vscode_patcher::do_patch_vscode(&target.path, &ui);
            }
        }
    }
    println!(
        "{}",
        t(
            lang,
            "Готово. Перезапустите Antigravity / Antigravity IDE / agy.",
            "Done. Restart Antigravity / Antigravity IDE / agy."
        )
    );
}

fn cmd_revert(extra_paths: &[PathBuf], lang: Lang) {
    let targets = discover_targets(extra_paths);
    if targets.is_empty() {
        println!(
            "{}",
            t(lang, "Цели Antigravity не найдены.", "No Antigravity targets found.")
        );
        return;
    }
    let ui = CliInteraction { lang };
    let mut seen: HashSet<PathBuf> = HashSet::new();
    for target in targets {
        let key = fs::canonicalize(&target.path).unwrap_or_else(|_| target.path.clone());
        if !seen.insert(key) {
            continue;
        }
        println!("--- {} ---", kind_title(target.kind));
        match target.kind {
            TargetKind::Ide => {
                let _ = ide_patcher::do_restore(&target.path, &ui);
            }
            TargetKind::Manager => {
                let _ = manager_patcher::do_restore_manager(&target.path, &ui);
            }
            TargetKind::Agy | TargetKind::VscodeAgy => {
                let _ = agy_patcher::do_restore_agy(&target.path, &ui);
            }
            TargetKind::VscodeJs => {
                let _ = vscode_patcher::do_restore_vscode(&target.path, &ui);
            }
        }
    }
    println!("{}", t(lang, "Откат завершён.", "Revert complete."));
}

fn cmd_verify(lang: Lang) -> ExitCode {
    net::set_ru(lang == Lang::Ru);
    let (ok, output) = net::run_verify_output();
    print!("{output}");
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

fn cmd_flow_ext(lang: Lang) -> ExitCode {
    match flow_ext::extract_flow_extension() {
        Ok(dir) => {
            println!(
                "{}: {}",
                t(
                    lang,
                    "Расширение Google Flow распаковано в",
                    "Google Flow extension extracted to"
                ),
                dir.display()
            );
            println!();
            println!(
                "{}",
                t(
                    lang,
                    "Как установить (Chrome / Edge / Brave / Opera / Vivaldi):",
                    "How to install (Chrome / Edge / Brave / Opera / Vivaldi):"
                )
            );
            println!(
                "1. {}",
                t(
                    lang,
                    "Включите VPN (рекомендуется US или EU).",
                    "Turn on your VPN (US or EU recommended)."
                )
            );
            println!(
                "2. {}",
                t(
                    lang,
                    "Откройте chrome://extensions в браузере.",
                    "Open chrome://extensions in your browser."
                )
            );
            println!(
                "3. {}",
                t(
                    lang,
                    "Включите «Режим разработчика» (переключатель справа сверху).",
                    "Enable Developer mode (top-right toggle)."
                )
            );
            println!(
                "4. {}",
                t(
                    lang,
                    "Нажмите «Загрузить распакованное расширение» и выберите папку выше.",
                    "Click \"Load unpacked\" and select the folder above."
                )
            );
            println!(
                "5. {}",
                t(
                    lang,
                    "Откройте или обновите https://flow.google.com (Ctrl+Shift+R).",
                    "Open or refresh https://flow.google.com (Ctrl+Shift+R)."
                )
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!(
                "{}: {e}",
                t(
                    lang,
                    "Ошибка распаковки расширения Google Flow",
                    "Failed to extract Google Flow extension"
                )
            );
            ExitCode::from(1)
        }
    }
}

fn cmd_add_path(raw: Option<&str>, lang: Lang) -> ExitCode {
    let Some(raw) = raw else {
        eprintln!("add-path requires a path");
        return ExitCode::from(2);
    };
    let path = normalize_cli_path(raw);
    if path.as_os_str().is_empty() || !path.exists() {
        eprintln!(
            "{}: {}",
            t(lang, "путь не найден", "path not found"),
            path.display()
        );
        return ExitCode::from(1);
    }
    let targets = targets_from_explicit_path(&path);
    if targets.is_empty() {
        eprintln!(
            "{}: {}",
            t(lang, "в пути не найдено поддерживаемых целей", "no supported targets found at path"),
            path.display()
        );
        return ExitCode::from(1);
    }
    let mut saved: SavedPaths = load_settings().paths;
    for target in &targets {
        match target.kind {
            TargetKind::Ide => saved.main_js = Some(target.path.clone()),
            TargetKind::Manager => saved.manager = Some(target.path.clone()),
            TargetKind::Agy => saved.agy = Some(target.path.clone()),
            TargetKind::VscodeJs => saved.vscode = Some(target.path.clone()),
            TargetKind::VscodeAgy => saved.vscode_agy = Some(target.path.clone()),
        }
    }
    save_paths(&saved);
    println!(
        "{}: {} ({}: {})",
        t(lang, "Добавлено", "Added"),
        path.display(),
        t(lang, "найдено целей", "targets found"),
        targets.len()
    );
    ExitCode::SUCCESS
}

fn cmd_support(lang: Lang) -> ExitCode {
    println!(
        "{}: {SUPPORT_URL}",
        t(lang, "Открытие", "Opening")
    );
    if let Err(e) = open::that(SUPPORT_URL) {
        eprintln!(
            "{} ({e}). {}",
            t(
                lang,
                "Не удалось открыть браузер автоматически",
                "Failed to open browser automatically"
            ),
            t(
                lang,
                "Скопируйте ссылку выше вручную.",
                "Copy the link above manually."
            )
        );
    }
    ExitCode::SUCCESS
}

pub fn run_parsed(parsed: &ParsedArgs) -> ExitCode {
    if let Some(err) = &parsed.error {
        eprintln!("{err}");
        print_usage(parsed.lang);
        return ExitCode::from(2);
    }
    match parsed.command.as_str() {
        "help" => {
            print_usage(parsed.lang);
            ExitCode::SUCCESS
        }
        "version" => {
            println!("open-ag-patcher v{VERSION}");
            ExitCode::SUCCESS
        }
        "status" => {
            cmd_status(&parsed.paths, parsed.lang);
            ExitCode::SUCCESS
        }
        "apply" => {
            cmd_apply(&parsed.paths, parsed.skip_node, parsed.lang);
            ExitCode::SUCCESS
        }
        "revert" => {
            cmd_revert(&parsed.paths, parsed.lang);
            ExitCode::SUCCESS
        }
        "verify" => cmd_verify(parsed.lang),
        "flow-ext" => cmd_flow_ext(parsed.lang),
        "add-path" => cmd_add_path(parsed.add_path.as_deref(), parsed.lang),
        "support" => cmd_support(parsed.lang),
        "menu" => run_menu(parsed),
        "gui" => run_menu(parsed),
        _ => {
            print_usage(parsed.lang);
            ExitCode::from(2)
        }
    }
}

pub fn run_menu(parsed: &ParsedArgs) -> ExitCode {
    let stdin = io::stdin();
    let mut lang = parsed.lang;
    let mut line = String::new();
    loop {
        println!("\n=== Open AG Patcher v{VERSION} ===");
        println!(
            "{}: {SUPPORT_URL}",
            t(lang, "Чат поддержки", "Support chat")
        );
        println!(
            "  1. {}",
            t(lang, "Статус (файлы и DNS)", "Status (files & DNS)")
        );
        println!(
            "  2. {}",
            t(lang, "Применить патч (apply)", "Apply patch (apply)")
        );
        println!(
            "  3. {}",
            t(
                lang,
                "Применить патч без проверки Node.js (apply --no-node)",
                "Apply patch without Node.js check (apply --no-node)"
            )
        );
        println!(
            "  4. {}",
            t(lang, "Откатить патч (revert)", "Revert patch (revert)")
        );
        println!(
            "  5. {}",
            t(
                lang,
                "Проверить сеть и сертификаты (verify)",
                "Verify network & certificates (verify)"
            )
        );
        println!(
            "  6. {}",
            t(lang, "Открыть чат поддержки (Telegram)", "Open support chat (Telegram)")
        );
        println!(
            "  7. {}",
            t(
                lang,
                "Добавить пользовательский путь",
                "Add custom folder/file path"
            )
        );
        println!(
            "  8. {}",
            t(lang, "Язык / Language: RU -> EN", "Language / Язык: EN -> RU")
        );
        println!(
            "  9. {}",
            t(
                lang,
                "Google Flow (распаковать браузерное расширение)",
                "Google Flow (extract browser extension)"
            )
        );
        println!("  0. {}", t(lang, "Выход", "Exit"));
        print!("\n{} [0-9]: ", t(lang, "Выберите действие", "Select an action"));
        let _ = io::stdout().flush();

        line.clear();
        match stdin.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(_) => break,
        }
        println!();
        match line.trim() {
            "1" => cmd_status(&parsed.paths, lang),
            "2" => cmd_apply(&parsed.paths, false, lang),
            "3" => cmd_apply(&parsed.paths, true, lang),
            "4" => cmd_revert(&parsed.paths, lang),
            "5" => {
                let _ = cmd_verify(lang);
            }
            "6" => {
                let _ = cmd_support(lang);
            }
            "7" => {
                print!(
                    "{}: ",
                    t(
                        lang,
                        "Введите папку или файл установки или путь",
                        "Enter install folder or file path"
                    )
                );
                let _ = io::stdout().flush();
                let mut raw = String::new();
                if stdin.read_line(&mut raw).is_ok() && !raw.trim().is_empty() {
                    let _ = cmd_add_path(Some(raw.trim()), lang);
                }
            }
            "8" => {
                lang = if lang == Lang::Ru { Lang::En } else { Lang::Ru };
                continue;
            }
            "9" => {
                let _ = cmd_flow_ext(lang);
            }
            "0" | "q" | "exit" => break,
            _ => {
                println!(
                    "{}",
                    t(
                        lang,
                        "Неизвестный пункт. Введите цифру от 0 до 9.",
                        "Unknown option. Enter a digit from 0 to 9."
                    )
                );
                continue;
            }
        }

        print!(
            "\n{}",
            t(
                lang,
                "Нажмите Enter, чтобы вернуться в меню...",
                "Press Enter to return to menu..."
            )
        );
        let _ = io::stdout().flush();
        line.clear();
        if matches!(stdin.read_line(&mut line), Ok(0) | Err(_)) {
            break;
        }
    }
    ExitCode::SUCCESS
}
