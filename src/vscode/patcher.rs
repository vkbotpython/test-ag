use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;

use crate::interaction::{Interaction, OpReport};
use crate::utils::file::{
    file_hash, file_size, fix_posix_permissions, format_bytes, remove_backup_after_restore,
};
use crate::utils::update::handle_patch_failure;
use crate::vscode::discovery::{describe_gemini_binary_path, find_extension_js, find_gemini_antigravity_binary};

pub const BAK_EXT: &str = ".vscodebak";

// PART 1 — маркер и оригинальная строка в extension.js
pub const PART1_ANCHOR: &str =
    "outputChannel.appendLine('[INSTALL] Checking Antigravity releases...');";

// Гибкий regex для PART 1: полный вызов appendLine с учётом кавычек и пробелов.
// [^'"]* гарантирует, что внутри строки нет кавычек, поэтому обратная ссылка не нужна.
const PART1_ANCHOR_RE: &str = r#"(outputChannel\s*\.\s*appendLine\s*\(\s*(['"])\[INSTALL\]\s*Checking Antigravity releases[^'"]*['"]\s*\)\s*;?)"#;

// Инъекция: если бинарь уже скачан (targetPathOverride или ~/.gemini/bin),
// пропускаем проверку версии и повторное скачивание.
pub const PART1_INJECT: &str = "{const __primary=options.targetPathOverride||getInstalledTargetPath();const __candidates=[__primary,(0,path_1.join)((0,path_1.dirname)(__primary),'antigravity'+((0,path_1.extname)(__primary)||''))];for(const __p of __candidates){if(__p&&await pathExists(__p)){outputChannel.appendLine('[INSTALL] Existing binary found at '+__p+'. Skipping version check and re-download.');return __p;}}}";

// PART 2 — строка проверки смены канала заменяется на константу false.
const PART2_RE: &str = r"const\s+isChannelChanged\s*=\s*manifestFetched\s*&&\s*lastInstalledUrl\s*!==\s*releaseBaseUrl\s*;";
const PART2_DONE_RE: &str = r"const\s+isChannelChanged\s*=\s*false\s*;";
pub const PART2_REPLACEMENT: &str = "const isChannelChanged = false;";

// Современные минифицированные сборки (extension.js 1.13.x+).
const MODERN_ANCHOR_RE: &str = r#"([A-Za-z_$][\w$]*)\s*\.\s*appendLine\s*\(\s*(['"])\[INSTALL\]\s*Checking Antigravity releases[^'"]*['"]\s*\)\s*;?"#;
const MODERN_PATHVAR_RE: &str =
    r"let\s+([A-Za-z_$][\w$]*)=([A-Za-z_$][\w$]*)!=null\?([A-Za-z_$][\w$]*):Ac\(\)";
const MODERN_FS_RE: &str = r#"var\s+([A-Za-z_$][\w$]*)=\(typeof require==="function"\?require:function\(\)\{return\{\}\}\)\("fs"\)"#;
const MODERN_CHANNEL_LOG: &str = "Release channel change detected";
const MODERN_CHANNEL_LET_RE: &str = r"let\s+([A-Za-z_$][\w$]*)\s*=\s*([^;]{1,100});";
pub const MODERN_MARKER: &str = "__AG_SKIP_REDOWNLOAD__";

fn modern_injection(log_var: &str, path_var: &str, fs_var: Option<&str>) -> String {
    let fs = match fs_var {
        Some(v) => format!("{v}.existsSync"),
        None => "require(\"fs\").existsSync".to_string(),
    };
    format!(
        "{{/*{MODERN_MARKER}*/const __p={path_var};if(__p){{try{{if({fs}(__p)){{{log_var}.appendLine(\"[INSTALL] Existing binary found at \"+__p+'. Skipping version check and re-download.');return{{installPath:__p,fellBackToExisting:!1}};}}}}catch{{}}}}}}"
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApplyStatus {
    Applied,
    Already,
    NotFound,
}

impl ApplyStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            ApplyStatus::Applied => "applied",
            ApplyStatus::Already => "already",
            ApplyStatus::NotFound => "not-found",
        }
    }
}

fn modern_channel_assignment(content: &str) -> Option<(usize, usize, String, String)> {
    let idx = content.find(MODERN_CHANNEL_LOG)?;
    let prefix = &content[..idx];
    let re = Regex::new(MODERN_CHANNEL_LET_RE).ok()?;
    let candidates: Vec<_> = re.captures_iter(prefix).collect();
    let caps = candidates.last()?;
    let name = caps.get(1)?.as_str().to_string();
    let m_start = caps.get(0)?.start();
    let m_end = caps.get(0)?.end();
    let check = format!("{name}&&(");
    if !content[m_end..].starts_with(&check) {
        return None;
    }
    let expr = caps.get(2)?.as_str().to_string();
    let start = caps.get(2)?.start();
    let end = caps.get(2)?.end();
    let _ = m_start;
    Some((start, end, name, expr))
}

pub fn is_already_patched(content: &str) -> bool {
    let part1 = content.contains(PART1_INJECT) || content.contains(MODERN_MARKER);
    let mut part2 = content.contains("const isChannelChanged = false;");
    if !part2 {
        if let Some((_, _, _, expr)) = modern_channel_assignment(content) {
            let t = expr.trim();
            part2 = t == "!1" || t == "false";
        }
    }
    part1 && part2
}

/// Возвращает (новый_контент, статус).
pub fn apply_part1(content: &str) -> (String, ApplyStatus) {
    if content.contains(PART1_INJECT) || content.contains(MODERN_MARKER) {
        return (content.to_string(), ApplyStatus::Already);
    }
    if let Ok(re) = Regex::new(PART1_ANCHOR_RE) {
        if let Some(caps) = re.captures(content) {
            if let Some(m) = caps.get(1) {
                let insert_at = m.end();
                let mut out = String::with_capacity(content.len() + PART1_INJECT.len());
                out.push_str(&content[..insert_at]);
                out.push_str(PART1_INJECT);
                out.push_str(&content[insert_at..]);
                return (out, ApplyStatus::Applied);
            }
        }
    }
    if let Some(idx) = content.find(PART1_ANCHOR) {
        let insert_at = idx + PART1_ANCHOR.len();
        let mut out = String::with_capacity(content.len() + PART1_INJECT.len());
        out.push_str(&content[..insert_at]);
        out.push_str(PART1_INJECT);
        out.push_str(&content[insert_at..]);
        return (out, ApplyStatus::Applied);
    }
    // Минифицированный формат: берём имена переменных из самого файла.
    let anchor = Regex::new(MODERN_ANCHOR_RE).ok();
    let pathvar = Regex::new(MODERN_PATHVAR_RE).ok();
    let fs_re = Regex::new(MODERN_FS_RE).ok();
    if let (Some(anchor), Some(pathvar)) = (anchor, pathvar) {
        if let Some(m) = anchor.captures(content) {
            let pv = pathvar.captures_iter(content).find(|caps| {
                caps.get(2).zip(caps.get(3)).is_some_and(|(a, b)| a.as_str() == b.as_str())
            });
            if let Some(pv) = pv {
                let log_var = m.get(1).map(|x| x.as_str().to_string()).unwrap_or_default();
                let path_name = pv.get(1).map(|x| x.as_str().to_string()).unwrap_or_default();
                let fs_var = fs_re
                    .as_ref()
                    .and_then(|r| r.captures(content))
                    .and_then(|c| c.get(1).map(|x| x.as_str().to_string()));
                if let Some(anchor_match) = m.get(0) {
                    let insert_at = anchor_match.end();
                    let injection = modern_injection(&log_var, &path_name, fs_var.as_deref());
                    let mut out = String::with_capacity(content.len() + injection.len());
                    out.push_str(&content[..insert_at]);
                    out.push_str(&injection);
                    out.push_str(&content[insert_at..]);
                    return (out, ApplyStatus::Applied);
                }
            }
        }
    }
    (content.to_string(), ApplyStatus::NotFound)
}

/// Возвращает (новый_контент, статус).
pub fn apply_part2(content: &str) -> (String, ApplyStatus) {
    let re = Regex::new(PART2_RE).unwrap();
    let done_re = Regex::new(PART2_DONE_RE).unwrap();
    if done_re.is_match(content) {
        let (new_content, n) = replace_regex_all(&re, content, PART2_REPLACEMENT);
        if n > 0 {
            return (new_content, ApplyStatus::Applied);
        }
        return (content.to_string(), ApplyStatus::Already);
    }
    let (new_content, n) = replace_regex_all(&re, content, PART2_REPLACEMENT);
    if n > 0 {
        return (new_content, ApplyStatus::Applied);
    }
    let Some((start, end, _name, expr)) = modern_channel_assignment(content) else {
        return (content.to_string(), ApplyStatus::NotFound);
    };
    let t = expr.trim();
    if t == "!1" || t == "false" {
        return (content.to_string(), ApplyStatus::Already);
    }
    let mut out = String::with_capacity(content.len());
    out.push_str(&content[..start]);
    out.push_str("!1");
    out.push_str(&content[end..]);
    (out, ApplyStatus::Applied)
}

fn replace_regex_all(re: &Regex, content: &str, replacement: &str) -> (String, usize) {
    let mut out = String::with_capacity(content.len());
    let mut last = 0usize;
    let mut count = 0usize;
    for m in re.find_iter(content) {
        out.push_str(&content[last..m.start()]);
        out.push_str(replacement);
        last = m.end();
        count += 1;
    }
    out.push_str(&content[last..]);
    (out, count)
}

fn make_backup(path: &Path, ui: &dyn Interaction) -> Result<(), String> {
    let bak = PathBuf::from(format!("{}{}", path.display(), BAK_EXT));
    if bak.exists() {
        let same = match (fs::read(path), fs::read(&bak)) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        };
        if same {
            return Ok(());
        }
        ui.info(&format!(
            "Backup is stale (extension updated) — refreshing {}",
            bak.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default()
        ));
    } else {
        ui.info(&format!(
            "Creating backup -> {}",
            bak.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default()
        ));
    }
    fs::copy(path, &bak).map_err(|e| e.to_string())?;
    fix_posix_permissions(&bak);
    ui.ok(&format!(
        "Backup: {} ({})",
        bak.file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default(),
        format_bytes(file_size(&bak))
    ));
    Ok(())
}

fn hash_short(hash: &str) -> String {
    if hash.len() >= 64 {
        format!("{}...{}", &hash[..8], &hash[56..])
    } else {
        hash.to_string()
    }
}

pub fn do_patch_vscode(extension_js_path: &Path, ui: &dyn Interaction) -> Option<OpReport> {
    if !extension_js_path.is_file() {
        ui.err("Antigravity VS Code extension.js not found.");
        ui.hint("Install the 'Google Antigravity' extension in VS Code and run it once.");
        return None;
    }
    let path = extension_js_path;
    ui.info(&format!("Target: {}", path.display()));
    ui.hint(&format!("Size: {}", format_bytes(file_size(path))));

    let content = match fs::read_to_string(path) {
        Ok(c) => c,
        Err(e) => {
            ui.err(&format!("Read error: {e}"));
            handle_patch_failure(ui);
            return None;
        }
    };
    let already = is_already_patched(&content);
    let (mut new_content, s1) = apply_part1(&content);
    let (new_content2, s2) = apply_part2(&new_content);
    new_content = new_content2;
    let statuses = [s1.clone(), s2.clone()];

    if statuses.iter().all(|s| *s == ApplyStatus::NotFound) {
        ui.err("Patch patterns not found in extension.js (unsupported extension version?).");
        handle_patch_failure(ui);
        return None;
    }

    let mut final_s1 = s1;
    let mut final_s2 = s2;
    if statuses
        .iter()
        .all(|s| matches!(s, ApplyStatus::Already | ApplyStatus::NotFound))
        && already
    {
        ui.hint("extension.js already patched (both parts).");
        if !ui.confirm("Apply patch anyway?") {
            return None;
        }
        let bak = PathBuf::from(format!("{}{}", path.display(), BAK_EXT));
        if bak.is_file() {
            match fs::read_to_string(&bak) {
                Ok(b) => new_content = b,
                Err(e) => ui.warn(&format!("Could not read backup for re-patch: {e}")),
            }
        }
        let (c1, st1) = apply_part1(&new_content);
        let (c2, st2) = apply_part2(&c1);
        new_content = c2;
        final_s1 = st1;
        final_s2 = st2;
    }

    let changed = new_content != content;
    if changed {
        if let Err(e) = make_backup(path, ui) {
            ui.err(&format!("Backup error: {e}"));
            ui.hint("Close VS Code windows and retry. If installed as root, re-run with sudo.");
            handle_patch_failure(ui);
            return None;
        }
        match fs::write(path, &new_content) {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                ui.err(&format!("Write error (file locked?): {e}"));
                ui.hint("Close VS Code windows and retry.");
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

    let final_statuses = [final_s1.clone(), final_s2.clone()];
    let applied_parts = final_statuses
        .iter()
        .filter(|s| matches!(s, ApplyStatus::Applied | ApplyStatus::Already))
        .count();
    ui.step(
        "Patch Antigravity VS Code extension",
        Some(changed || already),
        &format!("{applied_parts}/2 part(s)"),
    );

    let part_desc = |s: &ApplyStatus| match s {
        ApplyStatus::Applied => "applied",
        ApplyStatus::Already => "already patched",
        ApplyStatus::NotFound => "pattern not found",
    };
    let mut rows = vec![
        (
            "Target".to_string(),
            path.parent()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
        ),
        (
            "File".to_string(),
            path.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
        ),
        ("Part 1".to_string(), part_desc(&final_s1).to_string()),
        ("Part 2".to_string(), part_desc(&final_s2).to_string()),
    ];
    let hash_before = file_hash(path).unwrap_or_default();
    rows.push((
        "Hash".to_string(),
        if hash_before.is_empty() {
            "n/a".to_string()
        } else {
            hash_short(&hash_before)
        },
    ));
    if changed {
        ui.hint("Reload VS Code window (Developer: Reload Window) for the change to take effect.");
    }
    let _ = final_statuses;
    Some(OpReport {
        title: if changed || already {
            "PATCH COMPLETE".into()
        } else {
            "PATCH SKIPPED".into()
        },
        rows,
        success: changed || already,
    })
}

pub fn do_restore_vscode(extension_js_path: &Path, ui: &dyn Interaction) -> Option<OpReport> {
    if !extension_js_path.is_file() {
        ui.err("Antigravity VS Code extension.js not found.");
        return None;
    }
    let path = extension_js_path;
    let bak = PathBuf::from(format!("{}{}", path.display(), BAK_EXT));
    if !bak.exists() {
        ui.warn(&format!(
            "No backup for {} (nothing to restore).",
            path.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default()
        ));
        return None;
    }
    let content = match fs::read_to_string(path) {
        Ok(c) => c,
        Err(e) => {
            ui.err(&format!("Read error: {e}"));
            return None;
        }
    };
    if !is_already_patched(&content) {
        ui.warn("extension.js is not patched — skipping restore (backup may be a different build).");
        if !ui.confirm("Restore from backup anyway?") {
            ui.hint("Restore cancelled.");
            return None;
        }
    }
    if !ui.confirm("Restore Antigravity VS Code extension.js from backup?") {
        ui.hint("Restore cancelled.");
        return None;
    }
    let hash_before = file_hash(path).unwrap_or_default();
    match fs::copy(&bak, path) {
        Ok(_) => fix_posix_permissions(path),
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            ui.err(&format!("Restore error (file locked?): {e}"));
            ui.hint("Close VS Code windows and retry.");
            return None;
        }
        Err(e) => {
            ui.err(&format!("Restore error: {e}"));
            return None;
        }
    }
    remove_backup_after_restore(&bak, ui);
    let hash_after = file_hash(path).unwrap_or_default();
    let mut rows = vec![(
        "Target".to_string(),
        path.file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default(),
    )];
    if !hash_before.is_empty() && !hash_after.is_empty() && hash_before != hash_after {
        rows.push(("Before".to_string(), hash_short(&hash_before)));
        rows.push(("After".to_string(), hash_short(&hash_after)));
    }
    ui.hint("Reload VS Code window (Developer: Reload Window) for the change to take effect.");

    if let Some(gemini_bin) = find_gemini_antigravity_binary() {
        let agy_bak = PathBuf::from(format!("{}.agybak", gemini_bin.display()));
        if agy_bak.exists() {
            ui.info(&format!("Found patched binary backup: {}", gemini_bin.display()));
            let _ = crate::agy::patcher::do_restore_agy(&gemini_bin, ui);
        } else {
            ui.hint(&format!(
                "Binary {} in ~/.gemini/bin has no backup — nothing to restore.",
                gemini_bin
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default()
            ));
        }
    }
    Some(OpReport {
        title: "RESTORE COMPLETE".into(),
        rows,
        success: true,
    })
}

/// Патчит extension.js и бинарь ~/.gemini/bin через agy-патчер.
/// Патч блокируется, пока не найдены ОБА файла.
pub fn do_patch_vscode_flow(
    vscode_path: &mut Option<PathBuf>,
    vscode_agy_path: &mut Option<PathBuf>,
    ui: &dyn Interaction,
) -> bool {
    if vscode_path.as_ref().map(|p| !p.is_file()).unwrap_or(true) {
        if let Some(found) = find_extension_js() {
            *vscode_path = Some(found);
        }
    }
    if vscode_agy_path
        .as_ref()
        .map(|p| !p.is_file())
        .unwrap_or(true)
    {
        if let Some(found) = find_gemini_antigravity_binary() {
            *vscode_agy_path = Some(found);
        }
    }
    let mut missing = Vec::new();
    if !vscode_path.as_ref().map(|p| p.is_file()).unwrap_or(false) {
        missing.push("extension.js (VS Code extension 'google.google-antigravity')");
    }
    if !vscode_agy_path
        .as_ref()
        .map(|p| p.is_file())
        .unwrap_or(false)
    {
        missing.push("agy binary");
    }
    if !missing.is_empty() {
        ui.err("Antigravity VS Code Patch blocked — required files not found:");
        for m in &missing {
            if *m == "agy binary" {
                ui.err(&format!("  - agy binary ({})", describe_gemini_binary_path()));
            } else {
                ui.err(&format!("  - {m}"));
            }
        }
        ui.hint("Install the 'Google Antigravity' extension in VS Code first");
        ui.hint("(Extensions view -> search 'Antigravity' -> Install),");
        ui.hint("run it once — it downloads the binary to ~/.gemini/bin automatically.");
        return false;
    }
    if let Some(vscode) = vscode_path.as_ref() {
        let _ = do_patch_vscode(vscode, ui);
    }
    if let Some(agy) = vscode_agy_path.as_ref() {
        ui.info(&format!("Found downloaded binary: {}", agy.display()));
        let _ = crate::agy::patcher::do_patch_agy(agy, ui);
    }
    true
}
