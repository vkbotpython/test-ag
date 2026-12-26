use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use open_ag_patcher::agy::discovery::{find_agy_binary, resolve_agy_path};
use open_ag_patcher::agy::patcher as agy_patcher;
use open_ag_patcher::constants::{DOWNLOAD_URL, REPOSITORY_URL, VERSION};
use open_ag_patcher::flow_ext;
use open_ag_patcher::ide::discovery::{
    absolutize, clean_path, expand_path, find_install_root, find_main_js, resolve_target_path,
};
use open_ag_patcher::ide::patcher as ide_patcher;
use open_ag_patcher::interaction::{Interaction, LogKey, LogLevel};
use open_ag_patcher::manager::discovery::{find_manager_binary, resolve_manager_path};
use open_ag_patcher::manager::patcher as manager_patcher;
use open_ag_patcher::net;
use open_ag_patcher::utils::update::check_for_updates;
use open_ag_patcher::vscode::discovery::{
    describe_gemini_binary_path, find_extension_js, find_gemini_antigravity_binary,
    resolve_extension_path,
};
use open_ag_patcher::vscode::patcher as vscode_patcher;

use crate::cli_ui::{
    self, CliTargets, COLOR_CYAN, COLOR_GREEN, COLOR_RED, COLOR_YELLOW,
};
use crate::gui::i18n::{Lang, Text};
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

    #[cfg(feature = "gui")]
    pub fn gui_lang(&self) -> Option<Lang> {
        self.lang_override
    }

    #[cfg(feature = "gui")]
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
    interactive: bool,
}

impl Interaction for CliInteraction {
    fn log(&self, level: LogLevel, message: &str) {
        cli_ui::print_raw_log(level, message);
    }

    fn log_key(&self, level: LogLevel, key: LogKey, args: Vec<String>) {
        cli_ui::print_log_key(self.lang, level, key, &args);
    }

    fn confirm(&self, question: &str) -> bool {
        if self.interactive {
            cli_ui::confirmed(self.lang, question)
        } else {
            // CLI commands are intentionally non-interactive; explicit user intent
            // is expressed by running `apply` / `revert`.
            true
        }
    }

    fn confirm_with_captcha(&self, message: &str) -> bool {
        if self.interactive {
            cli_ui::captcha_prompt(self.lang, message)
        } else {
            true
        }
    }
}

fn set_cli_target(targets: &mut CliTargets, kind: TargetKind, path: PathBuf) {
    match kind {
        TargetKind::Ide => targets.ide = Some(path),
        TargetKind::Manager => targets.manager = Some(path),
        TargetKind::Agy => targets.agy = Some(path),
        TargetKind::VscodeJs => targets.vscode = Some(path),
        TargetKind::VscodeAgy => targets.vscode_agy = Some(path),
    }
}

fn explicit_inputs(parsed: &ParsedArgs) -> Vec<String> {
    if !parsed.paths.is_empty() {
        parsed
            .paths
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect()
    } else if let Some(arg) = &parsed.initial_arg {
        vec![arg.clone()]
    } else {
        Vec::new()
    }
}

fn discover_ui_targets(explicit: &[String], lang: Lang, include_saved: bool) -> (CliTargets, bool) {
    let saved = if include_saved {
        load_settings().paths
    } else {
        SavedPaths::default()
    };
    let mut targets = CliTargets::default();

    for raw in explicit {
        let path = normalize_cli_path(raw);
        if path.as_os_str().is_empty() || !path.exists() {
            cli_ui::err(&format!(
                "{}: {}",
                cli_ui::t(
                    lang,
                    "Указанный путь не существует или некорректен",
                    "Provided path does not exist or invalid"
                ),
                raw
            ));
            continue;
        }
        let found = targets_from_explicit_path(&path);
        if found.is_empty() {
            cli_ui::err(&format!(
                "{}: {}",
                cli_ui::t(
                    lang,
                    "Указанный путь не существует или некорректен",
                    "Provided path does not exist or invalid"
                ),
                raw
            ));
            continue;
        }
        for target in found {
            set_cli_target(&mut targets, target.kind, target.path);
        }
    }

    if include_saved {
        targets.ide = targets
            .ide
            .or_else(|| saved.main_js.clone().filter(|p| p.is_file()));
        targets.manager = targets
            .manager
            .or_else(|| saved.manager.clone().filter(|p| p.is_file()));
        targets.agy = targets
            .agy
            .or_else(|| saved.agy.clone().filter(|p| p.is_file()));
        targets.vscode = targets
            .vscode
            .or_else(|| saved.vscode.clone().filter(|p| p.is_file()));
        targets.vscode_agy = targets
            .vscode_agy
            .or_else(|| saved.vscode_agy.clone().filter(|p| p.is_file()));
    }

    let mut searched = false;

    if include_saved && !targets.primary_found() {
        if let Ok(cwd) = std::env::current_dir() {
            let local = cwd.join("main.js");
            if local.is_file() {
                targets.ide = Some(local);
            }
        }
    }

    if include_saved && !targets.primary_found() {
        searched = true;
        if let Some(root) = find_install_root() {
            targets.ide = find_main_js(&root);
        }
        targets.manager = find_manager_binary();
        targets.agy = find_agy_binary();
    }

    if include_saved {
        // VS Code extension and its downloaded binary are discovered even when
        // the main targets were provided explicitly.
        if targets.vscode.is_none() {
            targets.vscode = find_extension_js();
        }
        if targets.vscode_agy.is_none() {
            targets.vscode_agy = find_gemini_antigravity_binary();
        }
    }

    (targets, searched)
}

fn cli_targets_to_list(targets: &CliTargets) -> Vec<Target> {
    let mut out = Vec::new();
    if let Some(path) = &targets.ide {
        if path.is_file() {
            push_unique(
                &mut out,
                Target {
                    kind: TargetKind::Ide,
                    path: path.clone(),
                },
            );
        }
    }
    if let Some(path) = &targets.manager {
        if path.is_file() {
            push_unique(
                &mut out,
                Target {
                    kind: TargetKind::Manager,
                    path: path.clone(),
                },
            );
        }
    }
    if let Some(path) = &targets.agy {
        if path.is_file() {
            push_unique(
                &mut out,
                Target {
                    kind: TargetKind::Agy,
                    path: path.clone(),
                },
            );
        }
    }
    if let Some(path) = &targets.vscode {
        if path.is_file() {
            push_unique(
                &mut out,
                Target {
                    kind: TargetKind::VscodeJs,
                    path: path.clone(),
                },
            );
        }
    }
    if let Some(path) = &targets.vscode_agy {
        if path.is_file() {
            push_unique(
                &mut out,
                Target {
                    kind: TargetKind::VscodeAgy,
                    path: path.clone(),
                },
            );
        }
    }
    out
}

fn persist_cli_targets(targets: &CliTargets) {
    save_paths(&SavedPaths {
        main_js: targets.ide.clone(),
        manager: targets.manager.clone(),
        agy: targets.agy.clone(),
        vscode: targets.vscode.clone(),
        vscode_agy: targets.vscode_agy.clone(),
    });
}

fn resolve_ide_path(raw: &str) -> Option<PathBuf> {
    let resolved = resolve_target_path(raw)?;
    let path = if resolved.is_dir() {
        find_main_js(&resolved)?
    } else {
        resolved
    };
    if path.is_file() && path.ends_with("main.js") {
        Some(path)
    } else {
        None
    }
}

fn resolve_any_target(raw: &str) -> Option<(TargetKind, PathBuf)> {
    if let Some(path) = resolve_ide_path(raw) {
        return Some((TargetKind::Ide, path));
    }
    if let Some(path) = resolve_manager_path(raw) {
        if path.is_file() {
            return Some((TargetKind::Manager, path));
        }
    }
    if let Some(path) = resolve_agy_path(raw) {
        if path.is_file() {
            return Some((TargetKind::Agy, path));
        }
    }
    None
}

fn cmd_status(extra_paths: &[PathBuf], lang: Lang) {
    let explicit: Vec<String> = extra_paths
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect();
    let (targets, searched) =
        discover_ui_targets(&explicit, lang, extra_paths.is_empty());
    cli_ui::print_banner();
    cli_ui::print_target_info(lang, &targets, searched);
    println!();
    cli_ui::print_menu_section(t(lang, "DNS", "DNS"));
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

fn apply_target_list(targets: &[Target], skip_node: bool, lang: Lang, interactive: bool) {
    if targets.is_empty() {
        println!(
            "{}",
            t(lang, "Цели Antigravity не найдены.", "No Antigravity targets found.")
        );
        return;
    }
    let ui = CliInteraction { lang, interactive };
    let mut seen: HashSet<PathBuf> = HashSet::new();
    for target in targets {
        let key = fs::canonicalize(&target.path).unwrap_or_else(|_| target.path.clone());
        if !seen.insert(key) {
            continue;
        }
        println!("--- {} ---", kind_title(target.kind));
        let report = match target.kind {
            TargetKind::Ide => {
                ide_patcher::do_patch_with_options(&target.path, &ui, skip_node)
            }
            TargetKind::Manager => manager_patcher::do_patch_manager(&target.path, &ui),
            TargetKind::Agy | TargetKind::VscodeAgy => {
                agy_patcher::do_patch_agy(&target.path, &ui)
            }
            TargetKind::VscodeJs => vscode_patcher::do_patch_vscode(&target.path, &ui),
        };
        if let Some(report) = report {
            cli_ui::print_report_panel(lang, &report);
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

fn restore_target_list(targets: &[Target], lang: Lang, interactive: bool) {
    if targets.is_empty() {
        println!(
            "{}",
            t(lang, "Цели Antigravity не найдены.", "No Antigravity targets found.")
        );
        return;
    }
    let ui = CliInteraction { lang, interactive };
    let mut seen: HashSet<PathBuf> = HashSet::new();
    for target in targets {
        let key = fs::canonicalize(&target.path).unwrap_or_else(|_| target.path.clone());
        if !seen.insert(key) {
            continue;
        }
        println!("--- {} ---", kind_title(target.kind));
        let report = match target.kind {
            TargetKind::Ide => ide_patcher::do_restore(&target.path, &ui),
            TargetKind::Manager => manager_patcher::do_restore_manager(&target.path, &ui),
            TargetKind::Agy | TargetKind::VscodeAgy => {
                agy_patcher::do_restore_agy(&target.path, &ui)
            }
            TargetKind::VscodeJs => vscode_patcher::do_restore_vscode(&target.path, &ui),
        };
        if let Some(report) = report {
            cli_ui::print_report_panel(lang, &report);
        }
    }
    println!("{}", t(lang, "Откат завершён.", "Revert complete."));
}

fn cmd_apply(extra_paths: &[PathBuf], skip_node: bool, lang: Lang) {
    let targets = discover_targets(extra_paths);
    apply_target_list(&targets, skip_node, lang, false);
}

fn cmd_revert(extra_paths: &[PathBuf], lang: Lang) {
    let targets = discover_targets(extra_paths);
    restore_target_list(&targets, lang, false);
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
    cli_ui::setup_console();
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

fn redraw_main_screen(lang: Lang, targets: &CliTargets, searched: bool) {
    cli_ui::clear_screen();
    cli_ui::print_banner();
    cli_ui::print_target_info(lang, targets, searched);
    println!();
    cli_ui::print_update_status_notice(lang);
}

fn pause(lang: Lang) {
    print!(
        "{}",
        cli_ui::color(
            &format!(
                "  {}",
                cli_ui::t(
                    lang,
                    "Нажмите Enter, чтобы вернуться в меню...",
                    "Press Enter to return to menu..."
                )
            ),
            &[cli_ui::COLOR_DIM]
        )
    );
    cli_ui::flush();
    let _ = cli_ui::read_line();
    println!();
}

fn print_main_menu(lang: Lang) {
    cli_ui::print_menu_section(cli_ui::t(lang, "ПАТЧ", "PATCH"));
    cli_ui::print_menu_row(
        "1",
        cli_ui::t(lang, "Патч Antigravity IDE", "Antigravity IDE patch"),
        cli_ui::t(
            lang,
            "обход региональной блокировки (isGoogleInternal)",
            "bypass region lock (isGoogleInternal)",
        ),
        COLOR_GREEN,
    );
    cli_ui::print_menu_row(
        "2",
        cli_ui::t(lang, "Патч Antigravity 2.0", "Antigravity 2.0 patch"),
        cli_ui::t(
            lang,
            "патч бинарника language_server",
            "patch language_server binary",
        ),
        COLOR_GREEN,
    );
    cli_ui::print_menu_row(
        "3",
        cli_ui::t(
            lang,
            "Патч Antigravity CLI (agy)",
            "Antigravity CLI (agy) patch",
        ),
        cli_ui::t(lang, "разблокировать agy", "unlock agy tool"),
        COLOR_GREEN,
    );
    cli_ui::print_menu_row(
        "4",
        cli_ui::t(
            lang,
            "Патч Antigravity VS Code",
            "Antigravity VS Code Patch",
        ),
        cli_ui::t(
            lang,
            "патч extension.js + бинарника agy",
            "patch google.google-antigravity extension.js + agy binary",
        ),
        COLOR_GREEN,
    );

    cli_ui::print_menu_section(cli_ui::t(lang, "ВОССТАНОВЛЕНИЕ", "RESTORE"));
    cli_ui::print_menu_row(
        "5",
        cli_ui::t(lang, "Antigravity IDE", "Antigravity IDE"),
        cli_ui::t(lang, "из резервной копии", "from backup"),
        COLOR_YELLOW,
    );
    cli_ui::print_menu_row(
        "6",
        cli_ui::t(lang, "Antigravity 2.0", "Antigravity 2.0"),
        cli_ui::t(lang, "из резервной копии", "from backup"),
        COLOR_YELLOW,
    );
    cli_ui::print_menu_row(
        "7",
        cli_ui::t(lang, "Antigravity CLI", "Antigravity CLI"),
        cli_ui::t(lang, "из резервной копии", "from backup"),
        COLOR_YELLOW,
    );
    cli_ui::print_menu_row(
        "8",
        cli_ui::t(
            lang,
            "Расширение Antigravity VS Code",
            "Antigravity VS Code extension",
        ),
        cli_ui::t(lang, "из резервной копии", "from backup"),
        COLOR_YELLOW,
    );

    cli_ui::print_menu_section(cli_ui::t(lang, "ИНСТРУМЕНТЫ", "TOOLS"));
    cli_ui::print_menu_row(
        "9",
        cli_ui::t(lang, "Проверить обновления", "Check for updates"),
        cli_ui::t(lang, "проверить релизы SourceForge", "check SourceForge releases"),
        COLOR_CYAN,
    );
    cli_ui::print_menu_row(
        "10",
        cli_ui::t(lang, "Открыть репозиторий GitLab", "Open GitLab repository"),
        cli_ui::t(lang, "исходники и обновления", "source & updates"),
        COLOR_CYAN,
    );
    cli_ui::print_menu_row(
        "11",
        cli_ui::t(lang, "Выбрать пользовательский путь", "Select custom path"),
        cli_ui::t(lang, "переопределить автопоиск", "override auto-detected target"),
        COLOR_CYAN,
    );
    cli_ui::print_menu_row(
        "12",
        cli_ui::t(lang, "О программе", "About program"),
        cli_ui::t(lang, "информация и ссылки автора", "information & author links"),
        COLOR_CYAN,
    );
    cli_ui::print_menu_row(
        "13",
        cli_ui::t(lang, "Проверить сеть", "Verify network"),
        cli_ui::t(
            lang,
            "DNS / TLS / IPv4-IPv6 / GeoIP / API 401",
            "DNS / TLS / IPv4-IPv6 / GeoIP / API 401",
        ),
        COLOR_CYAN,
    );
    cli_ui::print_menu_row(
        "14",
        cli_ui::t(lang, "Расширение Google Flow", "Google Flow extension"),
        cli_ui::t(
            lang,
            "распаковать браузерное расширение",
            "extract browser extension",
        ),
        COLOR_CYAN,
    );
    cli_ui::print_menu_row(
        "15",
        cli_ui::t(lang, "Применить все патчи", "Apply all patches"),
        cli_ui::t(lang, "ко всем найденным целям", "to every detected target"),
        COLOR_GREEN,
    );
    cli_ui::print_menu_row(
        "16",
        cli_ui::t(
            lang,
            "Применить все без проверки Node.js",
            "Apply all (skip Node.js)",
        ),
        cli_ui::t(
            lang,
            "пропустить проверку синтаксиса main.js",
            "apply without node --check",
        ),
        COLOR_GREEN,
    );
    cli_ui::print_menu_row(
        "17",
        cli_ui::t(lang, "Восстановить все цели", "Restore all targets"),
        cli_ui::t(lang, "откатить изменения из бэкапов", "revert changes from backups"),
        COLOR_YELLOW,
    );
    cli_ui::print_menu_row(
        "18",
        cli_ui::t(lang, "Чат поддержки", "Support chat"),
        cli_ui::t(lang, "открыть Telegram-чат", "open Telegram chat"),
        COLOR_CYAN,
    );
    cli_ui::print_menu_row(
        "19",
        cli_ui::t(
            lang,
            "Язык / Language: RU -> EN",
            "Language / Язык: EN -> RU",
        ),
        cli_ui::t(lang, "переключить язык интерфейса", "switch interface language"),
        COLOR_CYAN,
    );

    println!();
    cli_ui::print_menu_row(
        "0",
        cli_ui::t(lang, "Выход", "Exit"),
        cli_ui::t(lang, "закрыть патчер", "quit the patcher"),
        COLOR_RED,
    );
    cli_ui::print_menu_footer(cli_ui::t(
        lang,
        "Совет: патчи обратимы — используйте ВОССТАНОВЛЕНИЕ в любой момент.",
        "Tip: patches are reversible — use RESTORE any time.",
    ));
}

fn offer_download_and_block(
    lang: Lang,
    software_name: &str,
    kind: TargetKind,
) -> Option<PathBuf> {
    let not_set = if lang == Lang::Ru {
        format!("Путь {software_name} не задан или программа не установлена.")
    } else {
        format!("{software_name} path is not set or software is not installed.")
    };
    cli_ui::err(&not_set);
    cli_ui::err(cli_ui::t(
        lang,
        "Применение патча заблокировано.",
        "Patching attempt blocked.",
    ));
    cli_ui::hint(&format!(
        "{}: {}",
        cli_ui::t(lang, "Ссылка для скачивания", "Download URL"),
        cli_ui::color(DOWNLOAD_URL, &[COLOR_CYAN])
    ));
    println!();
    cli_ui::print_menu_row(
        "1",
        cli_ui::t(
            lang,
            "Открыть страницу загрузки в браузере",
            "Open download page in browser",
        ),
        DOWNLOAD_URL,
        COLOR_GREEN,
    );
    let specify_label = if lang == Lang::Ru {
        format!("Указать путь к установленному {software_name}")
    } else {
        format!("Specify path to installed {software_name}")
    };
    cli_ui::print_menu_row(
        "2",
        &specify_label,
        cli_ui::t(lang, "выбор пути вручную", "manual path selection"),
        COLOR_CYAN,
    );
    cli_ui::print_menu_row(
        "0",
        cli_ui::t(lang, "Вернуться в главное меню", "Return to main menu"),
        "",
        COLOR_RED,
    );
    println!();

    let action = cli_ui::prompt("  Select option > ").unwrap_or_default();
    match action.trim() {
        "1" => {
            let _ = open::that(DOWNLOAD_URL);
            cli_ui::ok(&format!(
                "{}: {}",
                cli_ui::t(lang, "Открытие", "Opening"),
                cli_ui::color(DOWNLOAD_URL, &[COLOR_CYAN])
            ));
            None
        }
        "2" => {
            println!();
            let hint_text = if lang == Lang::Ru {
                format!("Введите путь к {software_name}.")
            } else {
                format!("Enter the path to {software_name}.")
            };
            cli_ui::hint(&hint_text);
            cli_ui::print_path_examples(lang);
            let prompt_label = format!("\n  {software_name} Path > ");
            let raw = cli_ui::prompt(&prompt_label).unwrap_or_default();
            let raw = raw.trim();
            if raw.is_empty() {
                return None;
            }
            let resolved = match kind {
                TargetKind::Ide => resolve_ide_path(raw),
                TargetKind::Manager => resolve_manager_path(raw).filter(|p| p.is_file()),
                TargetKind::Agy => resolve_agy_path(raw).filter(|p| p.is_file()),
                _ => None,
            };
            match resolved {
                Some(path) => {
                    let message = if lang == Lang::Ru {
                        format!("Путь {software_name} обновлён!")
                    } else {
                        format!("{software_name} path updated!")
                    };
                    cli_ui::ok(&message);
                    Some(path)
                }
                None => {
                    let message = match kind {
                        TargetKind::Ide => {
                            if lang == Lang::Ru {
                                format!("Не удалось определить корректный путь для {software_name} (main.js не найден).")
                            } else {
                                format!("Could not resolve a valid {software_name} target (main.js not found).")
                            }
                        }
                        TargetKind::Manager => {
                            if lang == Lang::Ru {
                                format!("Не удалось определить корректный путь для {software_name} (language_server не найден).")
                            } else {
                                format!("Could not resolve a valid {software_name} target (language_server not found).")
                            }
                        }
                        _ => {
                            if lang == Lang::Ru {
                                format!("Не удалось определить корректный путь для {software_name}.")
                            } else {
                                format!("Could not resolve a valid {software_name} target.")
                            }
                        }
                    };
                    cli_ui::err(&message);
                    None
                }
            }
        }
        _ => {
            cli_ui::cancel(cli_ui::t(lang, "Отменено.", "Cancelled."));
            None
        }
    }
}

fn handle_startup_no_installs(lang: Lang, targets: &mut CliTargets) -> bool {
    cli_ui::warn(cli_ui::t(
        lang,
        "Установки не найдены автоматически.",
        "No installations found automatically.",
    ));
    cli_ui::hint(&format!(
        "{}: {}",
        cli_ui::t(lang, "Ссылка для скачивания", "Download URL"),
        cli_ui::color(DOWNLOAD_URL, &[COLOR_CYAN])
    ));
    println!();
    cli_ui::print_menu_row(
        "1",
        cli_ui::t(
            lang,
            "Открыть страницу загрузки в браузере",
            "Open download page in browser",
        ),
        DOWNLOAD_URL,
        COLOR_GREEN,
    );
    cli_ui::print_menu_row(
        "2",
        cli_ui::t(
            lang,
            "Указать путь к установленной программе",
            "Specify path to installed software",
        ),
        cli_ui::t(lang, "выбор пути вручную", "manual path selection"),
        COLOR_CYAN,
    );
    cli_ui::print_menu_row(
        "0",
        cli_ui::t(
            lang,
            "Пропустить (перейти в главное меню)",
            "Skip for now (go to main menu)",
        ),
        "",
        COLOR_YELLOW,
    );
    println!();

    let act = cli_ui::prompt("  Select option > ").unwrap_or_default();
    match act.trim() {
        "1" => {
            let _ = open::that(DOWNLOAD_URL);
            cli_ui::ok(&format!(
                "{}: {}",
                cli_ui::t(lang, "Открытие", "Opening"),
                cli_ui::color(DOWNLOAD_URL, &[COLOR_CYAN])
            ));
            println!();
            false
        }
        "2" => {
            println!();
            cli_ui::hint(cli_ui::t(
                lang,
                "Укажите путь к Antigravity IDE, Antigravity 2.0 или agy.",
                "Please specify the path to Antigravity IDE, Antigravity 2.0, or agy.",
            ));
            cli_ui::print_path_examples(lang);
            let prompt_label = format!(
                "\n  {} > ",
                cli_ui::t(lang, "Путь", "Path")
            );
            let raw = cli_ui::prompt(&prompt_label).unwrap_or_default();
            let raw = raw.trim();
            if raw.is_empty() {
                return false;
            }
            if let Some((kind, path)) = resolve_any_target(raw) {
                set_cli_target(targets, kind, path);
                cli_ui::ok(cli_ui::t(lang, "Путь обновлён!", "Path updated!"));
                true
            } else {
                cli_ui::err(cli_ui::t(
                    lang,
                    "Некорректный путь.",
                    "Invalid path provided.",
                ));
                false
            }
        }
        _ => false,
    }
}

fn custom_path_menu(targets: &mut CliTargets, lang: Lang, searched: &mut bool) {
    loop {
        redraw_main_screen(lang, targets, *searched);
        cli_ui::print_menu_section(cli_ui::t(
            lang,
            "ВЫБОР ПОЛЬЗОВАТЕЛЬСКОГО ПУТИ",
            "SELECT CUSTOM PATH",
        ));
        cli_ui::print_menu_row(
            "1",
            cli_ui::t(
                lang,
                "Путь Antigravity IDE",
                "Antigravity IDE path",
            ),
            cli_ui::t(lang, "папка или main.js", "folder or main.js"),
            COLOR_GREEN,
        );
        cli_ui::print_menu_row(
            "2",
            cli_ui::t(
                lang,
                "Путь Antigravity 2.0",
                "Antigravity 2.0 path",
            ),
            cli_ui::t(
                lang,
                "папка или бинарник language_server",
                "folder or language_server binary",
            ),
            COLOR_GREEN,
        );
        cli_ui::print_menu_row(
            "3",
            cli_ui::t(
                lang,
                "Путь Antigravity CLI",
                "Antigravity CLI path",
            ),
            cli_ui::t(lang, "agy.exe или папка", "agy.exe or folder"),
            COLOR_GREEN,
        );
        cli_ui::print_menu_row(
            "4",
            cli_ui::t(
                lang,
                "Путь расширения VS Code (JS)",
                "VS Code extension path (JS)",
            ),
            cli_ui::t(
                lang,
                "extension.js или папка extensions",
                "extension.js or extensions folder",
            ),
            COLOR_GREEN,
        );
        cli_ui::print_menu_row(
            "5",
            cli_ui::t(
                lang,
                "Путь бинарника VS Code (agy)",
                "VS Code binary path (agy)",
            ),
            cli_ui::t(
                lang,
                "agy/antigravity в ~/.gemini/bin",
                "agy/antigravity binary in ~/.gemini/bin",
            ),
            COLOR_GREEN,
        );
        println!();
        cli_ui::print_menu_row(
            "0",
            cli_ui::t(lang, "Назад", "Back"),
            cli_ui::t(lang, "вернуться в главное меню", "return to main menu"),
            COLOR_RED,
        );
        cli_ui::print_menu_footer(cli_ui::t(
            lang,
            "Автопоиск для остальных целей сохраняется.",
            "Leaves auto-detection results intact for other targets.",
        ));

        let sub_choice = cli_ui::prompt("  Select option > ").unwrap_or_default();
        let sub_choice = sub_choice.trim();
        if sub_choice == "0" {
            break;
        }
        let (kind, prompt_label, hint_text, show_examples) = match sub_choice {
            "1" => (
                TargetKind::Ide,
                format!("  {} > ", cli_ui::t(lang, "Путь IDE", "IDE Path")),
                cli_ui::t(
                    lang,
                    "Укажите папку или путь к main.js для Antigravity IDE.",
                    "Enter the path to Antigravity IDE folder or main.js file.",
                ),
                true,
            ),
            "2" => (
                TargetKind::Manager,
                format!(
                    "  {} > ",
                    cli_ui::t(lang, "Путь Antigravity 2.0", "Antigravity 2.0 Path")
                ),
                cli_ui::t(
                    lang,
                    "Укажите папку приложения или путь к бинарнику language_server.",
                    "Enter the path to Antigravity 2.0 app folder or language_server binary.",
                ),
                true,
            ),
            "3" => (
                TargetKind::Agy,
                format!("  {} > ", cli_ui::t(lang, "Путь AGY", "AGY Path")),
                cli_ui::t(
                    lang,
                    "Укажите путь к бинарнику agy (agy.exe) или его папке.",
                    "Enter the path to the agy binary (agy.exe) or its folder.",
                ),
                true,
            ),
            "4" => (
                TargetKind::VscodeJs,
                format!(
                    "  {} > ",
                    cli_ui::t(
                        lang,
                        "Путь к VS Code Extension (JS)",
                        "VS Code Extension Path (JS)"
                    )
                ),
                cli_ui::t(
                    lang,
                    "Укажите extension.js, папку расширения или корень .vscode/extensions.",
                    "Enter extension.js, the google.google-antigravity-* extension folder, or the .vscode/extensions root folder.",
                ),
                false,
            ),
            "5" => (
                TargetKind::VscodeAgy,
                format!(
                    "  {} > ",
                    cli_ui::t(
                        lang,
                        "Путь к бинарнику VS Code (agy)",
                        "VS Code Binary Path (agy)"
                    )
                ),
                cli_ui::t(
                    lang,
                    "Укажите путь к бинарнику agy/antigravity из ~/.gemini/bin или любой agy.",
                    "Enter the path to the agy/antigravity binary downloaded by the extension or any agy file.",
                ),
                false,
            ),
            _ => {
                cli_ui::err(cli_ui::t(lang, "Неверный пункт", "Invalid choice"));
                continue;
            }
        };
        println!();
        cli_ui::hint(hint_text);
        if show_examples {
            cli_ui::print_path_examples(lang);
        }
        let raw = cli_ui::prompt(&prompt_label).unwrap_or_default();
        let raw = raw.trim();
        if !raw.is_empty() {
            let resolved = match kind {
                TargetKind::Ide => resolve_ide_path(raw),
                TargetKind::Manager => resolve_manager_path(raw).filter(|p| p.is_file()),
                TargetKind::Agy => resolve_agy_path(raw).filter(|p| p.is_file()),
                TargetKind::VscodeJs => {
                    resolve_extension_path(raw).filter(|p| p.is_file())
                }
                TargetKind::VscodeAgy => resolve_agy_path(raw).filter(|p| p.is_file()),
            };
            match resolved {
                Some(path) => {
                    let updated = match kind {
                        TargetKind::Ide => lang.fmt(Text::IdePathUpdated, path.display()),
                        TargetKind::Manager => {
                            lang.fmt(Text::ManagerPathUpdated, path.display())
                        }
                        TargetKind::Agy => lang.fmt(Text::AgyPathUpdated, path.display()),
                        TargetKind::VscodeJs => {
                            lang.fmt(Text::VscodePathUpdated, path.display())
                        }
                        TargetKind::VscodeAgy => {
                            lang.fmt(Text::VscodeAgyPathUpdated, path.display())
                        }
                    };
                    set_cli_target(targets, kind, path);
                    *searched = false;
                    persist_cli_targets(targets);
                    cli_ui::ok(&updated);
                }
                None => {
                    let label = match kind {
                        TargetKind::Ide => "Antigravity IDE",
                        TargetKind::Manager => "Antigravity 2.0",
                        TargetKind::Agy => "Antigravity CLI",
                        TargetKind::VscodeJs => "VS Code extension",
                        TargetKind::VscodeAgy => "VS Code agy binary",
                    };
                    cli_ui::err(&lang.fmt(Text::ResolveFailed, label));
                }
            }
        }
        println!();
        pause(lang);
    }
}

fn patch_vscode_flow_cli(targets: &mut CliTargets, ui: &CliInteraction, lang: Lang) {
    if targets
        .vscode
        .as_ref()
        .map(|p| !p.is_file())
        .unwrap_or(true)
    {
        if let Some(found) = find_extension_js() {
            targets.vscode = Some(found);
        }
    }
    if targets
        .vscode_agy
        .as_ref()
        .map(|p| !p.is_file())
        .unwrap_or(true)
    {
        if let Some(found) = find_gemini_antigravity_binary() {
            targets.vscode_agy = Some(found);
        }
    }
    let missing_extension = !targets
        .vscode
        .as_ref()
        .map(|p| p.is_file())
        .unwrap_or(false);
    let missing_agy = !targets
        .vscode_agy
        .as_ref()
        .map(|p| p.is_file())
        .unwrap_or(false);
    if missing_extension || missing_agy {
        ui.err_key(LogKey::PatchBlockedMissingFiles, vec![]);
        if missing_extension {
            ui.err_key(LogKey::MissingExtensionItem, vec![]);
        }
        if missing_agy {
            ui.err_key(
                LogKey::MissingAgyBinaryItem,
                vec![describe_gemini_binary_path()],
            );
        }
        ui.hint_key(LogKey::InstallExtensionFirstHint, vec![]);
        ui.hint_key(LogKey::ExtensionsViewSearchHint, vec![]);
        ui.hint_key(LogKey::RunOnceDownloadsBinaryHint, vec![]);
        return;
    }
    if let Some(vscode) = targets.vscode.clone() {
        if let Some(report) = vscode_patcher::do_patch_vscode(&vscode, ui) {
            cli_ui::print_report_panel(lang, &report);
        }
    }
    if let Some(agy) = targets.vscode_agy.clone() {
        ui.info_key(
            LogKey::FoundDownloadedBinary,
            vec![agy.display().to_string()],
        );
        if let Some(report) = agy_patcher::do_patch_agy(&agy, ui) {
            cli_ui::print_report_panel(lang, &report);
        }
    }
}

pub fn run_menu(parsed: &ParsedArgs) -> ExitCode {
    cli_ui::setup_console();
    let mut lang = parsed.lang;
    let explicit = explicit_inputs(parsed);
    let (mut targets, mut searched) = discover_ui_targets(&explicit, lang, true);

    if !targets.primary_found() {
        if handle_startup_no_installs(lang, &mut targets) {
            searched = false;
            persist_cli_targets(&targets);
        }
    }

    let ui = CliInteraction {
        lang,
        interactive: true,
    };
    let _ = check_for_updates(&ui, true, 5);

    redraw_main_screen(lang, &targets, searched);

    loop {
        print_main_menu(lang);
        let Some(input) = cli_ui::prompt("\n  Select option > ") else {
            break;
        };
        println!();
        let choice = input.trim();
        if matches!(choice, "0" | "q" | "exit") {
            break;
        }
        if choice.is_empty() {
            redraw_main_screen(lang, &targets, searched);
            continue;
        }
        let number: Option<u32> = choice.parse().ok();
        if !matches!(number, Some(1..=19)) {
            cli_ui::err(cli_ui::t(
                lang,
                "Неверный пункт. Введите число от 0 до 19.",
                "Invalid choice. Enter a number from 0 to 19.",
            ));
            println!();
            pause(lang);
            redraw_main_screen(lang, &targets, searched);
            continue;
        }

        cli_ui::clear_screen();
        cli_ui::print_banner();
        let mut do_pause = true;

        match number.unwrap() {
            1 => {
                if let Some(path) = targets.ide.clone().filter(|p| p.is_file()) {
                    let ui = CliInteraction {
                        lang,
                        interactive: true,
                    };
                    if let Some(report) =
                        ide_patcher::do_patch_with_options(&path, &ui, false)
                    {
                        cli_ui::print_report_panel(lang, &report);
                    }
                } else if let Some(new_path) =
                    offer_download_and_block(lang, "Antigravity IDE", TargetKind::Ide)
                {
                    targets.ide = Some(new_path.clone());
                    searched = false;
                    persist_cli_targets(&targets);
                    let ui = CliInteraction {
                        lang,
                        interactive: true,
                    };
                    if let Some(report) =
                        ide_patcher::do_patch_with_options(&new_path, &ui, false)
                    {
                        cli_ui::print_report_panel(lang, &report);
                    }
                }
            }
            2 => {
                if let Some(path) = targets.manager.clone().filter(|p| p.is_file()) {
                    let ui = CliInteraction {
                        lang,
                        interactive: true,
                    };
                    if let Some(report) = manager_patcher::do_patch_manager(&path, &ui) {
                        cli_ui::print_report_panel(lang, &report);
                    }
                } else if let Some(new_path) =
                    offer_download_and_block(lang, "Antigravity 2.0", TargetKind::Manager)
                {
                    targets.manager = Some(new_path.clone());
                    searched = false;
                    persist_cli_targets(&targets);
                    let ui = CliInteraction {
                        lang,
                        interactive: true,
                    };
                    if let Some(report) = manager_patcher::do_patch_manager(&new_path, &ui) {
                        cli_ui::print_report_panel(lang, &report);
                    }
                }
            }
            3 => {
                if let Some(path) = targets.agy.clone().filter(|p| p.is_file()) {
                    let ui = CliInteraction {
                        lang,
                        interactive: true,
                    };
                    if let Some(report) = agy_patcher::do_patch_agy(&path, &ui) {
                        cli_ui::print_report_panel(lang, &report);
                    }
                } else if let Some(new_path) =
                    offer_download_and_block(lang, "Antigravity CLI", TargetKind::Agy)
                {
                    targets.agy = Some(new_path.clone());
                    searched = false;
                    persist_cli_targets(&targets);
                    let ui = CliInteraction {
                        lang,
                        interactive: true,
                    };
                    if let Some(report) = agy_patcher::do_patch_agy(&new_path, &ui) {
                        cli_ui::print_report_panel(lang, &report);
                    }
                }
            }
            4 => {
                let ui = CliInteraction {
                    lang,
                    interactive: true,
                };
                patch_vscode_flow_cli(&mut targets, &ui, lang);
            }
            5 => {
                if let Some(path) = targets.ide.clone() {
                    let ui = CliInteraction {
                        lang,
                        interactive: true,
                    };
                    if let Some(report) = ide_patcher::do_restore(&path, &ui) {
                        cli_ui::print_report_panel(lang, &report);
                    }
                } else {
                    cli_ui::err(lang.t(Text::IdePathUnsetVerbose));
                }
            }
            6 => {
                if let Some(path) = targets.manager.clone() {
                    let ui = CliInteraction {
                        lang,
                        interactive: true,
                    };
                    if let Some(report) = manager_patcher::do_restore_manager(&path, &ui) {
                        cli_ui::print_report_panel(lang, &report);
                    }
                } else {
                    cli_ui::err(lang.t(Text::ManagerPathUnsetVerbose));
                }
            }
            7 => {
                if let Some(path) = targets.agy.clone() {
                    let ui = CliInteraction {
                        lang,
                        interactive: true,
                    };
                    if let Some(report) = agy_patcher::do_restore_agy(&path, &ui) {
                        cli_ui::print_report_panel(lang, &report);
                    }
                } else {
                    cli_ui::err(lang.t(Text::AgyPathUnsetVerbose));
                }
            }
            8 => {
                if let Some(path) = targets.vscode.clone() {
                    let ui = CliInteraction {
                        lang,
                        interactive: true,
                    };
                    if let Some(report) = vscode_patcher::do_restore_vscode(&path, &ui) {
                        cli_ui::print_report_panel(lang, &report);
                    }
                } else {
                    cli_ui::err(lang.t(Text::VscodePathUnset));
                }
            }
            9 => {
                let ui = CliInteraction {
                    lang,
                    interactive: true,
                };
                let _ = check_for_updates(&ui, false, 5);
            }
            10 => {
                cli_ui::print_target_info(lang, &targets, searched);
                println!();
                let question = cli_ui::t(
                    lang,
                    "Открыть репозиторий GitLab в браузере?",
                    "Open GitLab repository in browser?",
                );
                if cli_ui::confirmed(lang, question) {
                    let _ = open::that(REPOSITORY_URL);
                    cli_ui::ok(&format!(
                        "{}: {}",
                        cli_ui::t(lang, "Открытие", "Opening"),
                        cli_ui::color(REPOSITORY_URL, &[COLOR_CYAN])
                    ));
                } else {
                    cli_ui::cancel(cli_ui::t(lang, "Отменено.", "Cancelled."));
                }
            }
            11 => {
                custom_path_menu(&mut targets, lang, &mut searched);
                do_pause = false;
            }
            12 => {
                cli_ui::show_about(lang);
            }
            13 => {
                let _ = cmd_verify(lang);
            }
            14 => {
                let _ = cmd_flow_ext(lang);
            }
            15 => {
                let list = cli_targets_to_list(&targets);
                apply_target_list(&list, false, lang, true);
            }
            16 => {
                let list = cli_targets_to_list(&targets);
                apply_target_list(&list, true, lang, true);
            }
            17 => {
                let list = cli_targets_to_list(&targets);
                restore_target_list(&list, lang, true);
            }
            18 => {
                let _ = cmd_support(lang);
            }
            19 => {
                lang = if lang == Lang::Ru { Lang::En } else { Lang::Ru };
                do_pause = false;
            }
            _ => {}
        }

        if do_pause {
            println!();
            pause(lang);
        }
        redraw_main_screen(lang, &targets, searched);
    }
    ExitCode::SUCCESS
}

// ─── Тесты разбора аргументов (CLI-роутинг без GUI-окна) ──────────────────────
//
// Покрывают маршрутизацию команд, в том числе `gui`-команду, которую в
// CLI-only сборке (или headless-сессии) обрабатывает консольный фолбэк.

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn no_args_defaults_to_gui() {
        let parsed = parse_args(&args(&[]));
        assert!(parsed.error.is_none());
        assert_eq!(parsed.command, "gui");
        assert!(parsed.is_gui());
    }

    #[test]
    fn gui_flag_routes_to_gui_command() {
        let parsed = parse_args(&args(&["--gui"]));
        assert!(parsed.error.is_none());
        assert!(parsed.is_gui());
    }

    #[test]
    fn cli_flag_routes_to_menu_command() {
        let parsed = parse_args(&args(&["--cli"]));
        assert!(parsed.error.is_none());
        assert!(!parsed.is_gui());
        assert_eq!(parsed.command, "menu");
    }

    #[test]
    fn positional_path_keeps_gui_with_initial_arg() {
        // Исторический вызов `open-ag-patcher <path>` — GUI с путём в аргументе.
        let parsed = parse_args(&args(&["/tmp/some/path"]));
        assert!(parsed.error.is_none());
        assert!(parsed.is_gui());
        assert_eq!(parsed.initial_arg.as_deref(), Some("/tmp/some/path"));
    }

    #[test]
    fn gui_command_joins_initial_parts() {
        let parsed = parse_args(&args(&["gui", "/tmp/a", "/tmp/b"]));
        assert!(parsed.error.is_none());
        assert!(parsed.is_gui());
        assert_eq!(parsed.initial_arg.as_deref(), Some("/tmp/a /tmp/b"));
    }

    #[test]
    fn unknown_option_sets_error() {
        let parsed = parse_args(&args(&["--nope"]));
        assert!(parsed.error.is_some());
    }

    #[test]
    fn unknown_command_sets_error_and_falls_back_to_gui() {
        let parsed = parse_args(&args(&["frobnicate"]));
        assert!(parsed.error.is_some());
        // При ошибке команда по умолчанию — gui; разбор дальше не доходит,
        // GUI не запускается, а run_parsed печатает ошибку и usage.
        assert!(parsed.is_gui());
    }

    #[test]
    fn conflicting_commands_set_error() {
        let parsed = parse_args(&args(&["--cli", "--gui"]));
        assert!(parsed.error.is_some());
    }

    #[test]
    fn lang_override_applies() {
        let parsed = parse_args(&args(&["--lang", "ru"]));
        assert!(parsed.error.is_none());
        assert_eq!(parsed.lang, Lang::Ru);

        let parsed = parse_args(&args(&["--lang=en"]));
        assert!(parsed.error.is_none());
        assert_eq!(parsed.lang, Lang::En);
    }

    #[test]
    fn add_path_requires_path() {
        let parsed = parse_args(&args(&["add-path"]));
        assert!(parsed.error.is_some());

        let parsed = parse_args(&args(&["add-path", "/tmp/target"]));
        assert!(parsed.error.is_none());
        assert_eq!(parsed.command, "add-path");
        assert_eq!(parsed.add_path.as_deref(), Some("/tmp/target"));
    }

    #[test]
    fn apply_with_no_node_flag() {
        let parsed = parse_args(&args(&["apply", "--no-node"]));
        assert!(parsed.error.is_none());
        assert_eq!(parsed.command, "apply");
        assert!(parsed.skip_node);
    }
}
