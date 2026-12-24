use open_ag_patcher::log_text::{LogKey, format_template};

use super::Lang;
use super::logs;

fn exact_key(text: &str) -> Option<LogKey> {
    Some(match text {
        "PATCH COMPLETE" => LogKey::ReportPatchComplete,
        "RESTORE COMPLETE" => LogKey::ReportRestoreComplete,
        "PATCH SKIPPED" => LogKey::ReportPatchSkipped,
        "Target" => LogKey::ReportTarget,
        "Patches" => LogKey::ReportPatches,
        "Backup" => LogKey::ReportBackup,
        "Source" => LogKey::ReportSource,
        "Before" => LogKey::ReportBefore,
        "After" => LogKey::ReportAfter,
        "Done" => LogKey::ReportDone,
        "File" => LogKey::ReportFile,
        "Part 1" => LogKey::ReportPart1,
        "Part 2" => LogKey::ReportPart2,
        "Hash" => LogKey::ReportHash,
        "Matches" => LogKey::ReportMatches,
        "Patch" => LogKey::ReportPatch,
        "backup" => LogKey::ReportBackupSource,
        "applied" => LogKey::ReportPartApplied,
        "already patched" => LogKey::ReportPartAlready,
        "pattern not found" => LogKey::ReportPartNotFound,
        "n/a" => LogKey::ReportNotAvailable,
        "ineligible -> inexigible (client gate)" => LogKey::ReportClientGate,
        _ => return None,
    })
}

/// Переводит строку панели отчёта. Поддерживает точные подписи и
/// динамические значения вида `"1/2 applied"` / `"in-place (3 occurrence(s))"`.
pub fn localize(lang: Lang, text: &str) -> String {
    if lang == Lang::En {
        return text.to_string();
    }
    if let Some(key) = exact_key(text) {
        return format_template(logs::strings(lang).template(key), &[]);
    }
    if let Some((count, total)) = text
        .strip_suffix(" applied")
        .and_then(|s| s.split_once('/'))
    {
        if !count.is_empty()
            && !total.is_empty()
            && count.chars().all(|c| c.is_ascii_digit())
            && total.chars().all(|c| c.is_ascii_digit())
        {
            return format_template(
                logs::strings(lang).template(LogKey::ReportAppliedCount),
                &[count.to_string(), total.to_string()],
            );
        }
    }
    if let Some(rest) = text.strip_prefix("in-place (") {
        if let Some(count) = rest
            .strip_suffix(" occurrence(s))")
            .filter(|c| !c.is_empty() && c.chars().all(|ch| ch.is_ascii_digit()))
        {
            return format_template(
                logs::strings(lang).template(LogKey::ReportInPlace),
                &[count.to_string()],
            );
        }
    }
    text.to_string()
}
