use std::sync::{Mutex, OnceLock};

use serde_json::Value;

use crate::compare_versions;
use crate::constants::{API_URL, GOIDA_VPN_URL, ISSUES_URL, RELEASES_URL, VERSION};
use crate::interaction::Interaction;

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

fn fetch_latest_release(timeout: u64) -> (Option<String>, Option<String>) {
    let agent = match ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(timeout))
        .build()
        .get(API_URL)
        .set("Accept", "application/vnd.github.v3+json")
        .set("User-Agent", &format!("OpenAGPatcher/{VERSION}"))
        .call()
    {
        Ok(resp) => resp,
        Err(_) => return (None, None),
    };
    let body = match agent.into_string() {
        Ok(b) => b,
        Err(_) => return (None, None),
    };
    let data: Value = match serde_json::from_str(&body) {
        Ok(v) => v,
        Err(_) => return (None, None),
    };
    let tag = data
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let html_url = data
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    (Some(tag), Some(html_url))
}

pub fn print_network_error_warning(ui: &dyn Interaction) {
    ui.warn("Could not check for updates (network error).");
    ui.hint("Recommendation: Turn on VPN to connect to GitHub and check for updates.");
    ui.hint(&format!(
        "Free VPN configs: {GOIDA_VPN_URL} (auto-updated V2Ray/VLESS/Hysteria configs by AvenCores)"
    ));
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
            ui.info(&format!(
                "New version available: {tag} (current: {VERSION})"
            ));
            ui.hint(&format!("Download: {url}"));
        }
        return true;
    }
    set_last_update_result(UpdateResult::UpToDate);
    if !silent {
        ui.ok(&format!("Already up to date (v{VERSION})"));
    }
    false
}

pub fn open_url(url: &str, ui: &dyn Interaction) {
    let _ = open::that(url);
    ui.ok(&format!("Opening: {url}"));
}

pub fn open_releases_page(ui: &dyn Interaction) {
    open_url(RELEASES_URL, ui);
}

pub fn open_issues_page(ui: &dyn Interaction) {
    open_url(ISSUES_URL, ui);
}

pub fn handle_patch_failure(ui: &dyn Interaction) {
    ui.info("Checking for patcher updates...");
    let has_update = check_for_updates(ui, true, 5);
    if has_update {
        if let Some(UpdateResult::UpdateAvailable { tag, url }) = get_last_update_result() {
            ui.info(&format!(
                "An update for Open Antigravity Patcher is available: {tag} (current: {VERSION})"
            ));
            ui.hint(&format!("Download: {url}"));
            if ui.confirm("A patcher update is available. Would you like to open the releases page to install it?") {
                let target = if url.is_empty() { RELEASES_URL } else { &url };
                open_url(target, ui);
            }
            return;
        }
    }
    if get_last_update_result() == Some(UpdateResult::UpToDate) {
        ui.ok(&format!(
            "You are using the latest version of Open Antigravity Patcher (v{VERSION})."
        ));
    }
    ui.hint(&format!("Issue tracker: {ISSUES_URL}"));
    if ui.confirm("Would you like to open GitHub to create an issue?") {
        open_issues_page(ui);
    }
}

#[allow(dead_code)]
pub fn versions_equal(a: &str, b: &str) -> bool {
    compare_versions(a, b) == std::cmp::Ordering::Equal
}
