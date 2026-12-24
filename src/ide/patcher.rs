use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use regex::Regex;

use crate::constants::MIN_AG_VERSION;
use crate::ide::discovery::{VersionStatus, check_ag_version, parse_version_safe};
use crate::interaction::{Interaction, OpReport};
use crate::utils::admin::terminate_processes;
use crate::utils::captcha::confirm_with_captcha;
use crate::utils::file::{
    ensure_macos_writable, file_hash, file_size, find_app_bundle, fix_posix_permissions,
    format_bytes, remove_backup_after_restore, remove_macos_immutable_flags,
    remove_macos_quarantine, resign_macos_bundle,
};
use crate::utils::update::handle_patch_failure;

fn ide_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(\.resetIsTierGCPTos\(\),)(this\.[A-Za-z_$0-9]+\.isGoogleInternal)\)").unwrap()
    })
}

fn ide_revert_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(\.resetIsTierGCPTos\(\),)true/\*ag-unblock:(this\.[A-Za-z_$0-9]+\.isGoogleInternal)\*/\)",
        )
        .unwrap()
    })
}

pub const JS_PATCH_PREFIX: &str = ".resetIsTierGCPTos(),true/*ag-unblock:";
const JS_PATCH_LEGACY: &str = ".resetIsTierGCPTos(),true/*ag-unblock*/)";
const IDE_DONE: &str = "resetIsTierGCPTos(),true";

fn ide_cache_dirs() -> Vec<PathBuf> {
    let home = crate::utils::file::home_dir();
    let mut bases: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        if let Ok(profile) = std::env::var("USERPROFILE") {
            bases.push(
                PathBuf::from(profile)
                    .join("scoop/persist/antigravity-ide/data/user-data"),
            );
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            bases.push(PathBuf::from(appdata).join("Antigravity IDE"));
        }
    } else if cfg!(target_os = "macos") {
        bases.push(home.join("Library/Application Support/Antigravity IDE"));
    } else {
        let cfg_dir = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".config"));
        bases.push(cfg_dir.join("Antigravity IDE"));
    }
    let mut dirs = Vec::new();
    for base in bases {
        dirs.push(base.join("CachedData"));
        dirs.push(base.join("Code Cache/js"));
    }
    dirs
}

fn js_patched(content: &str) -> bool {
    content.contains(JS_PATCH_PREFIX) || content.contains(JS_PATCH_LEGACY)
}

#[derive(Clone, Debug)]
pub struct PatchResult {
    pub name: String,
    pub applied: bool,
    pub detail: String,
}

/// Применяет патч isGoogleInternal для IDE.
/// Оригинальное выражение сохраняется в комментарии ag-unblock.
pub fn apply_patches(content: &str, _ag_version: Option<&str>) -> (String, Vec<PatchResult>) {
    let already = is_already_patched(content);
    let mut count = 0usize;
    let new_content = ide_re()
        .replace_all(content, |caps: &regex::Captures| {
            count += 1;
            format!(
                "{}true/*ag-unblock:{}*/)",
                &caps[1],
                &caps[2]
            )
        })
        .into_owned();
    let applied = count > 0;
    let detail = if applied {
        format!("replaced {count} occurrences")
    } else if already {
        "already patched".to_string()
    } else {
        "pattern not found".to_string()
    };
    let results = vec![PatchResult {
        name: "isGoogleInternal -> true (auth)".to_string(),
        applied: applied || already,
        detail,
    }];
    (new_content, results)
}

pub fn is_already_patched(content: &str) -> bool {
    if ide_re().is_match(content) {
        return false;
    }
    js_patched(content) || content.contains(IDE_DONE)
}

pub fn count_gate_matches(content: &str) -> usize {
    ide_re().find_iter(content).count()
}

/// Откат патча ag-unblock на месте: возвращает (content, count).
pub fn revert_in_place(content: &str) -> (String, usize) {
    let mut count = 0usize;
    let out = ide_revert_re()
        .replace_all(content, |caps: &regex::Captures| {
            count += 1;
            format!("{}{})", &caps[1], &caps[2])
        })
        .into_owned();
    (out, count)
}

/// node --check для пропатченного JS.
/// None — node недоступен (проверка пропускается); False — синтаксис сломан.
fn syntax_ok(content: &str) -> Option<bool> {
    let node = which::which("node").ok()?;
    if let (Some(node_dir), Ok(cwd)) = (node.parent(), std::env::current_dir()) {
        let nd = fs::canonicalize(node_dir).unwrap_or_else(|_| node_dir.to_path_buf());
        let cd = fs::canonicalize(&cwd).unwrap_or(cwd);
        if nd == cd {
            return None;
        }
    }
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let path = std::env::temp_dir().join(format!(
        "main-check-{}-{timestamp}.js",
        std::process::id()
    ));
    fs::write(&path, content).ok()?;
    let output = Command::new(node).arg("--check").arg(&path).output();
    let _ = fs::remove_file(&path);
    output.ok().map(|o| o.status.success())
}

fn warn_about_unsafe_backup(
    main_js_path: &Path,
    ui: &dyn Interaction,
) -> (bool, bool) {
    let backup_path = PathBuf::from(format!("{}.bak", main_js_path.display()));
    if !backup_path.exists() {
        return (true, false);
    }
    let backup_size = file_size(&backup_path);
    let current_size = file_size(main_js_path);
    let mut warnings: Vec<String> = Vec::new();
    if backup_size <= 2048 {
        match fs::read_to_string(&backup_path) {
            Ok(backup_content) => {
                if backup_content.trim().len() <= 512 {
                    warnings.push(format!(
                        "backup size is only {} and it looks almost empty",
                        format_bytes(backup_size)
                    ));
                }
            }
            Err(e) => {
                ui.warn(&format!("Backup check error: {e}"));
                return (false, false);
            }
        }
    } else if backup_size < 4096
        || (current_size > 0 && backup_size < current_size / 10)
    {
        warnings.push(format!(
            "backup is much smaller than expected ({} vs {})",
            format_bytes(backup_size),
            format_bytes(current_size)
        ));
    }
    if warnings.is_empty() {
        return (true, false);
    }
    for w in &warnings {
        ui.warn(&format!("Backup warning: {w}"));
    }
    ui.warn("Restoring this backup may break Antigravity IDE.");
    ui.warn(&format!(
        "Backup kept: {}",
        backup_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default()
    ));
    (true, true)
}

fn hash_short(hash: &str) -> String {
    if hash.len() >= 64 {
        format!("{}...{}", &hash[..8], &hash[56..])
    } else {
        hash.to_string()
    }
}

fn now_time() -> String {
    chrono::Local::now().format("%H:%M:%S").to_string()
}

fn sleep_secs(secs: f64) {
    std::thread::sleep(Duration::from_secs_f64(secs));
}

pub fn do_patch(main_js_path: &Path, ui: &dyn Interaction) -> Option<OpReport> {
    if !main_js_path.is_file() {
        return None;
    }

    let (ver_status, ver_str) = check_ag_version(main_js_path);
    let parsed_version = ver_str.as_deref().and_then(parse_version_safe);

    match ver_status {
        VersionStatus::TooOld => {
            let v = ver_str.clone().unwrap_or_default();
            ui.err(&format!("Unsupported version: {v}"));
            ui.err(&format!("Minimum required: {MIN_AG_VERSION}"));
            ui.hint("Please update Antigravity IDE and try again.");
            if !ui.confirm("Proceed anyway?") {
                return None;
            }
        }
        VersionStatus::NotFound => {
            ui.warn("Could not detect Antigravity IDE version (registry key not found).");
            if !ui.confirm("Proceed without version check?") {
                return None;
            }
        }
        VersionStatus::ParseError => {
            let v = ver_str.clone().unwrap_or_default();
            ui.warn(&format!("Could not parse version string: {v}"));
            if !ui.confirm("Proceed anyway?") {
                return None;
            }
        }
        VersionStatus::Ok => {}
    }

    let content = match fs::read_to_string(main_js_path) {
        Ok(c) => c,
        Err(e) => {
            ui.err(&format!("Read error: {e}"));
            return None;
        }
    };

    let current_is_patched = is_already_patched(&content);
    if current_is_patched {
        ui.hint("File appears already patched.");
        if !confirm_with_captcha(ui, "Apply main.js patches anyway?") {
            return None;
        }
    }

    let backup_path = PathBuf::from(format!("{}.bak", main_js_path.display()));
    if !backup_path.exists() && !current_is_patched {
        ui.info("Creating backup...");
        if cfg!(target_os = "macos") {
            let app_path = find_app_bundle(main_js_path);
            if !app_path.as_os_str().is_empty() {
                remove_macos_immutable_flags(&app_path);
                remove_macos_quarantine(&app_path);
            }
        }
        match fs::copy(main_js_path, &backup_path) {
            Ok(_) => {
                fix_posix_permissions(&backup_path);
                ui.ok(&format!(
                    "Backup: {} ({})",
                    backup_path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default(),
                    format_bytes(file_size(&backup_path))
                ));
            }
            Err(e) => {
                if cfg!(target_os = "macos") {
                    ui.warn("Permission denied, retrying after removing flags...");
                    let app_path = find_app_bundle(main_js_path);
                    if !app_path.as_os_str().is_empty() {
                        remove_macos_immutable_flags(&app_path);
                        remove_macos_quarantine(&app_path);
                    }
                    match fs::copy(main_js_path, &backup_path) {
                        Ok(_) => {
                            fix_posix_permissions(&backup_path);
                            ui.ok(&format!(
                                "Backup: {} ({})",
                                backup_path
                                    .file_name()
                                    .map(|n| n.to_string_lossy().to_string())
                                    .unwrap_or_default(),
                                format_bytes(file_size(&backup_path))
                            ));
                        }
                        Err(e2) => {
                            ui.err(&format!("Backup error: {e2}"));
                            return None;
                        }
                    }
                } else {
                    ui.err(&format!("Backup error: {e}"));
                    return None;
                }
            }
        }
    } else if backup_path.exists() {
        ui.hint("Backup already exists — skipping");
    } else if current_is_patched {
        ui.warn("main.js is already patched — no backup needed");
    }

    let hash_before = file_hash(main_js_path).unwrap_or_default();
    ui.info("Applying patches...");
    let (new_content, results) = apply_patches(&content, parsed_version);
    let mut applied = 0usize;
    for r in &results {
        if r.applied {
            applied += 1;
        }
        ui.step(&r.name, Some(r.applied), &r.detail);
    }

    if new_content == content && current_is_patched {
        ui.ok("File is already patched — no changes needed.");
        return None;
    }
    if applied == 0 {
        ui.err("No patches applied.");
        handle_patch_failure(ui);
        return None;
    }

    let syntax = syntax_ok(&new_content);
    if syntax == Some(false) {
        ui.err("node --check failed — refusing to write a broken main.js.");
        handle_patch_failure(ui);
        return None;
    }
    if syntax.is_none() {
        ui.hint("node is not available — syntax check skipped.");
    }

    let mut write_success = false;
    for attempt in 0..2 {
        match fs::write(main_js_path, &new_content) {
            Ok(_) => {
                fix_posix_permissions(main_js_path);
                write_success = true;
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                if attempt == 0 {
                    if cfg!(target_os = "macos") {
                        ui.warn("Permission denied, retrying after removing flags...");
                        let app_path = find_app_bundle(main_js_path);
                        if !app_path.as_os_str().is_empty() {
                            remove_macos_immutable_flags(&app_path);
                            remove_macos_quarantine(&app_path);
                        }
                        sleep_secs(0.5);
                        continue;
                    }
                    ui.warn(&format!("Permission denied (file locked): {e}"));
                    if ui.confirm(
                        "Would you like to automatically close running Antigravity processes and retry?",
                    ) {
                        terminate_processes(&[
                            "Antigravity",
                            "Antigravity IDE",
                            "antigravity",
                            "antigravity-ide",
                        ]);
                        sleep_secs(1.5);
                        continue;
                    }
                }
                ui.err(&format!("Write error (Permission denied): {e}"));
                handle_patch_failure(ui);
                return None;
            }
            Err(e) => {
                ui.err(&format!("Write error: {e}"));
                handle_patch_failure(ui);
                return None;
            }
        }
    }
    if !write_success {
        handle_patch_failure(ui);
        return None;
    }

    ui.info("Clearing IDE compile caches...");
    for c in ide_cache_dirs() {
        if c.is_dir() {
            let _ = fs::remove_dir_all(&c);
        }
    }

    let hash_after = file_hash(main_js_path).unwrap_or_default();
    resign_macos_bundle(main_js_path, ui);

    let mut rows = vec![
        (
            "Target".to_string(),
            main_js_path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
        ),
        ("Patches".to_string(), format!("{applied}/{} applied", results.len())),
    ];
    if backup_path.exists() {
        rows.push((
            "Backup".to_string(),
            format!(
                "{} ({})",
                backup_path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default(),
                format_bytes(file_size(&backup_path))
            ),
        ));
    }
    if !hash_before.is_empty() && !hash_after.is_empty() {
        rows.push(("Before".to_string(), hash_short(&hash_before)));
        rows.push(("After".to_string(), hash_short(&hash_after)));
    }
    rows.push(("Done".to_string(), now_time()));
    ui.hint("Restart Antigravity IDE and sign in.");
    Some(OpReport {
        title: "PATCH COMPLETE".into(),
        rows,
        success: true,
    })
}

pub fn do_restore(main_js_path: &Path, ui: &dyn Interaction) -> Option<OpReport> {
    let current_content = match fs::read_to_string(main_js_path) {
        Ok(c) => c,
        Err(e) => {
            ui.err(&format!("Read error: {e}"));
            return None;
        }
    };
    if !is_already_patched(&current_content) {
        ui.hint("main.js is already clean — revert not needed (downgrade protection).");
        return None;
    }
    let backup_path = PathBuf::from(format!("{}.bak", main_js_path.display()));
    let (data, source): (String, String) = if !backup_path.exists() {
        let (reverted, n) = revert_in_place(&current_content);
        if n == 0 {
            ui.err(&format!(
                "Backup file not found and in-place revert not possible: {}",
                backup_path.display()
            ));
            ui.hint("Legacy patch format — only the original .bak can restore this file.");
            return None;
        }
        (reverted, format!("in-place ({n} occurrence(s))"))
    } else {
        let (backup_ok, backup_has_warnings) = warn_about_unsafe_backup(main_js_path, ui);
        if !backup_ok {
            return None;
        }
        let data = match fs::read_to_string(&backup_path) {
            Ok(d) => d,
            Err(e) => {
                ui.err(&format!("Could not read backup: {e}"));
                return None;
            }
        };
        if file_size(&backup_path) <= 2048 {
            ui.err("Backup looks too small — may be corrupted!");
            if !ui.confirm("Restore anyway?") {
                ui.hint("Restore cancelled.");
                return None;
            }
        }
        if is_already_patched(&data) {
            ui.warn("Backup itself appears to be patched!");
            if !ui.confirm("Restore this patched backup?") {
                ui.hint("Restore cancelled.");
                return None;
            }
        }
        let question = if backup_has_warnings {
            "Restore this backup anyway?"
        } else {
            "Restore backup?"
        };
        if !ui.confirm(question) {
            ui.hint("Restore cancelled.");
            return None;
        }
        (data, "backup".to_string())
    };

    let hash_before = file_hash(main_js_path).unwrap_or_default();
    let tmp_path = PathBuf::from(format!("{}.tmp", main_js_path.display()));
    let write_result = (|| -> std::io::Result<()> {
        if cfg!(target_os = "macos") {
            let app_path = find_app_bundle(main_js_path);
            if !app_path.as_os_str().is_empty() {
                remove_macos_immutable_flags(&app_path);
                remove_macos_quarantine(&app_path);
            }
        }
        fs::write(&tmp_path, &data)?;
        fs::rename(&tmp_path, main_js_path)?;
        fix_posix_permissions(main_js_path);
        Ok(())
    })();
    if let Err(e) = write_result {
        if cfg!(target_os = "macos") {
            ui.warn("Restore failed, retrying after removing flags...");
            let app_path = find_app_bundle(main_js_path);
            if !app_path.as_os_str().is_empty() {
                remove_macos_immutable_flags(&app_path);
                remove_macos_quarantine(&app_path);
            }
            let retry = (|| -> std::io::Result<()> {
                if !tmp_path.exists() {
                    fs::write(&tmp_path, &data)?;
                }
                fs::rename(&tmp_path, main_js_path)?;
                fix_posix_permissions(main_js_path);
                Ok(())
            })();
            if let Err(e2) = retry {
                ui.err(&format!("Restore error: {e2}"));
                let _ = fs::remove_file(&tmp_path);
                return None;
            }
        } else {
            ui.err(&format!("Restore error: {e}"));
            let _ = fs::remove_file(&tmp_path);
            return None;
        }
    }

    // Оригинал восстановлен — резервная копия больше не нужна.
    remove_backup_after_restore(&backup_path, ui);

    for c in ide_cache_dirs() {
        if c.is_dir() {
            let _ = fs::remove_dir_all(&c);
        }
    }
    let hash_after = file_hash(main_js_path).unwrap_or_default();
    resign_macos_bundle(main_js_path, ui);

    let mut rows = vec![
        (
            "Target".to_string(),
            main_js_path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
        ),
        ("Source".to_string(), source),
    ];
    if !hash_before.is_empty() && !hash_after.is_empty() && hash_before != hash_after {
        rows.push(("Before".to_string(), hash_short(&hash_before)));
        rows.push(("After".to_string(), hash_short(&hash_after)));
    }
    rows.push(("Done".to_string(), now_time()));
    Some(OpReport {
        title: "RESTORE COMPLETE".into(),
        rows,
        success: true,
    })
}

#[allow(dead_code)]
pub fn ensure_macos_writable_for(path: &Path) {
    ensure_macos_writable(path);
}

#[allow(dead_code)]
fn _unused(_: Instant) {}
