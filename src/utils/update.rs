use std::sync::{Mutex, OnceLock};

use regex::Regex;

use crate::compare_versions;
use crate::constants::{
    GOIDA_VPN_URL, ISSUES_URL, RELEASES_URL, SOURCEFORGE_FILES_URL, SOURCEFORGE_RSS_URL, VERSION,
};
use crate::interaction::{Interaction, LogKey};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateResult {
    NetworkError,
    UpdateAvailable { tag: String, url: String },
    UpToDate,
}

fn last_result_cell() -> &'static Mutex<Option<UpdateResult>> {
    static CELL: OnceLock<Mutex<Option<UpdateResult>>> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(None))
}

pub fn get_last_update_result() -> Option<UpdateResult> {
    last_result_cell().lock().unwrap().clone()
}

pub fn set_last_update_result(result: UpdateResult) {
    *last_result_cell().lock().unwrap() = Some(result);
}

pub fn parse_version_parts(v: &str) -> Vec<u64> {
    let v = v.trim().trim_start_matches(['v', 'V']);
    let mut parts = Vec::new();
    for p in v.split('.') {
        let digits: String = p.chars().take_while(|c| c.is_ascii_digit()).collect();
        match digits.parse() {
            Ok(n) => parts.push(n),
            Err(_) => break,
        }
    }
    parts
}

pub fn parse_latest_sourceforge_version(rss: &str) -> Option<String> {
    let re = Regex::new(r#"(?i)(?:/files/|CDATA\[/)(v\d[^/"<\s\]]*)"#).ok()?;
    re.captures_iter(rss)
        .filter_map(|cap| cap.get(1).map(|m| m.as_str().to_string()))
        .filter(|tag| !parse_version_parts(tag).is_empty())
        .max_by(|a, b| compare_versions(a, b))
}

#[allow(deprecated)]
fn fetch_latest_release(timeout: u64) -> (Option<String>, Option<String>) {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(timeout)))
        .build()
        .into();
    let mut resp = match agent
        .get(SOURCEFORGE_RSS_URL)
        .header(
            "Accept",
            "application/rss+xml, application/xml;q=0.9, */*;q=0.8",
        )
        .header("User-Agent", &format!("OpenAGPatcher/{VERSION}"))
        .call()
    {
        Ok(resp) => resp,
        Err(_) => return (None, None),
    };
    let body = match resp.body_mut().read_to_string() {
        Ok(b) => b,
        Err(_) => return (None, None),
    };
    let Some(tag) = parse_latest_sourceforge_version(&body) else {
        return (None, None);
    };
    let url = format!("{SOURCEFORGE_FILES_URL}{tag}/");
    (Some(tag), Some(url))
}

pub fn print_network_error_warning(ui: &dyn Interaction) {
    ui.warn_key(LogKey::UpdateNetworkError, vec![]);
    ui.hint_key(LogKey::UpdateNetworkRecommendation, vec![]);
    ui.hint_key(LogKey::FreeVpnConfigs, vec![GOIDA_VPN_URL.to_string()]);
}

/// Проверяет обновления. Возвращает true, если доступна новая версия.
pub fn check_for_updates(ui: &dyn Interaction, silent: bool, timeout: u64) -> bool {
    let (tag, url) = fetch_latest_release(timeout);
    let Some(tag) = tag else {
        set_last_update_result(UpdateResult::NetworkError);
        if !silent {
            print_network_error_warning(ui);
        }
        return false;
    };
    let url = url.unwrap_or_default();
    let current = parse_version_parts(VERSION);
    let latest = parse_version_parts(&tag);
    if latest > current {
        set_last_update_result(UpdateResult::UpdateAvailable {
            tag: tag.clone(),
            url: url.clone(),
        });
        if !silent {
            ui.info_key(
                LogKey::NewVersionAvailable,
                vec![tag.clone(), VERSION.to_string()],
            );
            ui.hint_key(LogKey::DownloadLink, vec![url.clone()]);
        }
        return true;
    }
    set_last_update_result(UpdateResult::UpToDate);
    if !silent {
        ui.ok_key(LogKey::AlreadyUpToDate, vec![VERSION.to_string()]);
    }
    false
}

pub fn open_url(url: &str, ui: &dyn Interaction) {
    let _ = open::that(url);
    ui.ok_key(LogKey::OpeningLink, vec![url.to_string()]);
}

pub fn open_releases_page(ui: &dyn Interaction) {
    open_url(RELEASES_URL, ui);
}

pub fn open_issues_page(ui: &dyn Interaction) {
    open_url(ISSUES_URL, ui);
}

pub fn handle_patch_failure(ui: &dyn Interaction) {
    ui.info_key(LogKey::CheckingPatcherUpdates, vec![]);
    let has_update = check_for_updates(ui, true, 5);
    if has_update {
        if let Some(UpdateResult::UpdateAvailable { tag, url }) = get_last_update_result() {
            ui.info_key(
                LogKey::PatcherUpdateAvailable,
                vec![tag, VERSION.to_string()],
            );
            ui.hint_key(LogKey::DownloadLink, vec![url.clone()]);
            if ui.confirm("A patcher update is available. Would you like to open the releases page to install it?") {
                let target = if url.is_empty() { RELEASES_URL } else { &url };
                open_url(target, ui);
            }
            return;
        }
    }
    if get_last_update_result() == Some(UpdateResult::UpToDate) {
        ui.ok_key(LogKey::LatestVersionInUse, vec![VERSION.to_string()]);
    }
    ui.hint_key(LogKey::IssueTracker, vec![ISSUES_URL.to_string()]);
    if ui.confirm("Would you like to open GitLab to create an issue?") {
        open_issues_page(ui);
    }
}

#[allow(dead_code)]
pub fn versions_equal(a: &str, b: &str) -> bool {
    compare_versions(a, b) == std::cmp::Ordering::Equal
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_latest_sourceforge_version_from_rss() {
        let rss = r#"
            <item><title><![CDATA[/V1.3.9/Open_AG_Patcher_Windows_x64.exe]]></title>
            <link>https://sourceforge.net/projects/open-antigravity-patcher/files/V1.3.9/Open_AG_Patcher_Windows_x64.exe/download</link></item>
            <item><title><![CDATA[/V1.4.0/Open_AG_Patcher_Windows_x64.exe]]></title>
            <link>https://sourceforge.net/projects/open-antigravity-patcher/files/V1.4.0/Open_AG_Patcher_Windows_x64.exe/download</link></item>
            <item><title><![CDATA[/V1.3.10/Open_AG_Patcher_Linux_x64]]></title></item>
        "#;
        assert_eq!(
            parse_latest_sourceforge_version(rss).as_deref(),
            Some("V1.4.0")
        );
    }
}
