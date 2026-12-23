//! Совместимость JS-патча `main.js` с Antigravity IDE (Standalone).

#[path = "../test-support/mod.rs"]
mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use open_ag_patcher::ide::discovery as idisc;
use open_ag_patcher::ide::patcher as ip;

const DOWNLOAD_PAGE: &str = "https://antigravity.google/download/";

fn fetch_archive_url(platform: &str) -> Result<String, String> {
    let html = support::http_get_string(DOWNLOAD_PAGE, 60)?;
    let re_tag = regex::Regex::new(r"<a\b[^>]*>").unwrap();
    let re_url = regex::Regex::new(r#"href="([^"]+)""#).unwrap();
    let re_plat = regex::Regex::new(r#"data-ide-platform="([^"]+)""#).unwrap();
    for m in re_tag.find_iter(&html) {
        let tag = m.as_str();
        let Some(url) = re_url.captures(tag).and_then(|c| c.get(1)) else {
            continue;
        };
        let Some(plat) = re_plat.captures(tag).and_then(|c| c.get(1)) else {
            continue;
        };
        if plat.as_str() == platform && url.as_str().contains("/antigravity/stable/") {
            return Ok(url.as_str().to_string());
        }
    }
    Err(format!("platform {platform} not on download page"))
}

fn check_version(url: &str, expected: Option<&str>) -> Result<(), String> {
    let Some(expected) = expected.filter(|e| !e.is_empty()) else {
        return Ok(());
    };
    let re = regex::Regex::new(r"/stable/([0-9][0-9.]*)-").unwrap();
    let found = re
        .captures(url)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str())
        .unwrap_or("unknown");
    if found != expected {
        return Err(format!(
            "download page offers IDE {found}, requested {expected}; set AG_IDE_URL to an explicit archive URL"
        ));
    }
    Ok(())
}

fn read_main_js(archive: &Path) -> Result<(String, String), String> {
    let lower = archive.to_string_lossy().to_lowercase();
    if lower.ends_with(".js") || lower.ends_with(".mjs") {
        let content = fs::read_to_string(archive).map_err(|e| e.to_string())?;
        return Ok((content, archive.to_string_lossy().to_string()));
    }
    let file = fs::File::open(archive).map_err(|e| e.to_string())?;
    let decoder = flate2::read::GzDecoder::new(file);
    let mut tar = tar::Archive::new(decoder);
    let mut members: Vec<(String, Vec<u8>)> = Vec::new();
    for entry in tar.entries().map_err(|e| e.to_string())? {
        let mut entry = entry.map_err(|e| e.to_string())?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let name = entry
            .path()
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .replace('\\', "/");
        let base = name.rsplit('/').next().unwrap_or("");
        if base == "main.js" {
            use std::io::Read;
            let mut data = Vec::new();
            entry.read_to_end(&mut data).map_err(|e| e.to_string())?;
            members.push((name, data));
        }
    }
    if members.is_empty() {
        return Err("archive has no main.js".into());
    }
    let preferred = ["resources/app/out/main.js", "resources/app/main.js", "out/main.js"];
    let mut chosen = 0usize;
    'outer: for suffix in preferred {
        for (i, (name, _)) in members.iter().enumerate() {
            if name.ends_with(suffix) {
                chosen = i;
                break 'outer;
            }
        }
    }
    let (name, data) = members.swap_remove(chosen);
    let content = String::from_utf8_lossy(&data).to_string();
    Ok((content, name))
}

#[test]
fn synthetic_gate() {
    let sample = r#"class X{async confirmUserForService(t){if(this._authActor.send({type:"SIGN_IN"}),this._cloudCodeMainService.resetIsTierGCPTos(),this._productService.isGoogleInternal){try{await this._cloudCodeMainService.loadCodeAssist(t)}catch(e){}}}}"#;
    assert_eq!(ip::count_gate_matches(sample), 1);
    let (patched, results) = ip::apply_patches(sample, None);
    assert!(results[0].applied);
    assert!(patched.contains(ip::JS_PATCH_PREFIX));
    assert!(ip::is_already_patched(&patched));
    let (again, _) = ip::apply_patches(&patched, None);
    assert_eq!(again, patched, "patch is not idempotent");
    let (reverted, n) = ip::revert_in_place(&patched);
    assert_eq!(n, 1);
    assert_eq!(reverted, sample);
}

#[test]
fn legacy_format_detected() {
    let legacy = "resetIsTierGCPTos(),true";
    assert!(ip::is_already_patched(legacy));
    assert_eq!(ip::revert_in_place(legacy).1, 0);
}

#[test]
fn discovery_finds_main_js() {
    let root = support::temp_dir("ide-layout");
    let target = root.join("resources/app/out/main.js");
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(&target, "// main.js").unwrap();
    assert_eq!(idisc::find_main_js(&root), Some(target.clone()));
    assert_eq!(idisc::resolve_target_path(&root.to_string_lossy()), Some(target));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn architectures_have_distinct_cache_paths() {
    let base = "https://example.com/antigravity/stable/2.10.0-build/";
    let x64 = support::cache_path(
        Path::new("cache"),
        &format!("{base}linux-x64/Antigravity%20IDE.tar.gz"),
        r"/stable/([^/]+)/",
        "ide.archive",
    );
    let arm64 = support::cache_path(
        Path::new("cache"),
        &format!("{base}linux-arm/Antigravity%20IDE.tar.gz"),
        r"/stable/([^/]+)/",
        "ide.archive",
    );
    assert_ne!(x64, arm64);
}

#[test]
fn ide_release_compatibility() {
    let workdir = match std::env::var("AG_IDE_CACHE") {
        Ok(cache) if !cache.is_empty() => {
            let p = PathBuf::from(cache);
            fs::create_dir_all(&p).unwrap();
            p
        }
        _ => support::temp_dir("ide-release-test"),
    };
    let archive = if let Ok(local) = std::env::var("AG_IDE_ARCHIVE") {
        let p = PathBuf::from(local);
        if !p.is_file() {
            eprintln!("AG_IDE_ARCHIVE does not exist: {}", p.display());
            return;
        }
        p
    } else {
        let platform = std::env::var("AG_IDE_PLATFORM").unwrap_or_else(|_| "linux-x64".into());
        let expected = std::env::var("AG_IDE_VERSION").ok();
        let url = match std::env::var("AG_IDE_URL") {
            Ok(u) if !u.is_empty() => u,
            _ => match fetch_archive_url(&platform) {
                Ok(u) => u,
                Err(e) => {
                    support::skip(&format!("no access to Antigravity download page: {e}"));
                    return;
                }
            },
        };
        if let Err(e) = check_version(&url, expected.as_deref()) {
            support::skip(&e);
            return;
        }
        let cached = PathBuf::from(support::cache_path(
            &workdir,
            &url,
            r"/stable/([^/]+)/",
            "ide.archive",
        ));
        if !cached.is_file() || fs::metadata(&cached).map(|m| m.len()).unwrap_or(0) < 1000 {
            if let Err(e) = support::download_to_file(&url, &cached, None, 3) {
                support::skip(&format!("could not download IDE archive: {e}"));
                return;
            }
        }
        eprintln!("IDE archive: {url} ({platform})");
        cached
    };
    let (original, main_js) = match read_main_js(&archive) {
        Ok(v) => v,
        Err(e) => {
            support::skip(&format!("could not read main.js from archive: {e}"));
            return;
        }
    };
    eprintln!("IDE main.js: {main_js}");

    assert!(
        ip::count_gate_matches(&original) >= 1,
        "IDE_RE not found in fresh main.js (unsupported version?)"
    );
    assert!(!ip::is_already_patched(&original), "fresh main.js is already patched");

    let (patched, results) = ip::apply_patches(&original, None);
    assert!(results[0].applied, "patch was not applied: {results:?}");
    assert_ne!(patched, original, "patch produced no changes");
    assert_eq!(ip::count_gate_matches(&patched), 0, "unpatched gate survived");
    assert!(patched.contains(ip::JS_PATCH_PREFIX));
    assert!(ip::is_already_patched(&patched), "patched main.js not detected");
    let (again, again_results) = ip::apply_patches(&patched, None);
    assert_eq!(again, patched, "patch is not idempotent");
    assert!(again_results[0].applied);
    let expected = ip::count_gate_matches(&original);
    let (reverted, n) = ip::revert_in_place(&patched);
    assert_eq!(n, expected, "revert did not restore all gates");
    assert_eq!(reverted, original, "in-place revert is not byte-exact");

    if support::node_available() {
        if let Err(e) = support::check_js_syntax(&patched) {
            panic!("node --check failed: {e}");
        }
    }
    let _ = Command::new("true");
}
