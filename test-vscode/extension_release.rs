//! Совместимость патча `extension.js` расширения google.google-antigravity.

#[path = "../test-support/mod.rs"]
mod support;

use std::fs;
use std::io::Read;
use std::path::PathBuf;

use open_ag_patcher::vscode::patcher as vp;
use open_ag_patcher::vscode::patcher::ApplyStatus;

const PUBLISHER: &str = "google";
const EXTENSION: &str = "google-antigravity";

fn vsix_url(version: &str) -> String {
    format!(
        "https://marketplace.visualstudio.com/_apis/public/gallery/publishers/{PUBLISHER}/vsextensions/{EXTENSION}/{version}/vspackage"
    )
}

fn read_zip_entry(bytes: &[u8], suffix: &str) -> Result<Option<Vec<u8>>, String> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())?;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        if entry
            .name()
            .map_err(|e| e.to_string())?
            .ends_with(suffix)
        {
            let mut out = Vec::new();
            entry.read_to_end(&mut out).map_err(|e| e.to_string())?;
            return Ok(Some(out));
        }
    }
    Ok(None)
}

#[test]
fn old_format_patch_roundtrip() {
    let original = r#"async function __test(){outputChannel.appendLine('[INSTALL] Checking Antigravity releases...');const isChannelChanged = manifestFetched && lastInstalledUrl !== releaseBaseUrl;}"#;
    let (content, s1) = vp::apply_part1(original);
    assert_eq!(s1, ApplyStatus::Applied);
    assert!(content.contains(vp::PART1_INJECT));
    let (patched, s2) = vp::apply_part2(&content);
    assert_eq!(s2, ApplyStatus::Applied);
    assert!(patched.contains("const isChannelChanged = false;"));
    assert!(vp::is_already_patched(&patched));
    let (again, _) = vp::apply_part1(&patched);
    let (again, _) = vp::apply_part2(&again);
    assert_eq!(again, patched, "patch is not idempotent");
    if support::node_available() {
        support::check_js_syntax(&patched).expect("node --check failed");
    }
}

#[test]
fn modern_minified_format_patch_roundtrip() {
    let original = r#"var na=(typeof require==="function"?require:function(){return{}})("fs");m.appendLine("[INSTALL] Checking Antigravity releases...");let la=t!=null?t:Ac();let fg=db&&$c&&a&&!Rl&&!d;fg&&(m.appendLine(`[INSTALL] Release channel change detected`));"#;
    let (content, s1) = vp::apply_part1(original);
    assert_eq!(s1, ApplyStatus::Applied);
    assert!(content.contains("__AG_SKIP_REDOWNLOAD__"));
    assert!(content.contains("const __p=la;"));
    assert!(content.contains("na.existsSync"));
    let (patched, s2) = vp::apply_part2(&content);
    assert_eq!(s2, ApplyStatus::Applied);
    assert!(patched.contains("let fg=!1;fg&&("));
    assert!(vp::is_already_patched(&patched));
    let (again, _) = vp::apply_part1(&patched);
    let (again, _) = vp::apply_part2(&again);
    assert_eq!(again, patched, "patch is not idempotent");
    if support::node_available() {
        support::check_js_syntax(&patched).expect("node --check failed");
    }
}

#[test]
fn vscode_extension_release_compatibility() {
    let version = std::env::var("AG_VSCODE_VERSION").unwrap_or_else(|_| "latest".into());
    let workdir = match std::env::var("AG_VSCODE_CACHE") {
        Ok(cache) if !cache.is_empty() => {
            let p = PathBuf::from(cache);
            fs::create_dir_all(&p).unwrap();
            p
        }
        _ => support::temp_dir("vscode-ext-test"),
    };
    let vsix = workdir.join(format!("{EXTENSION}-{version}.vsix"));
    if version == "latest"
        || !vsix.is_file()
        || fs::metadata(&vsix).map(|m| m.len()).unwrap_or(0) < 1000
    {
        if let Err(e) = support::download_to_file(&vsix_url(&version), &vsix, None, 3) {
            support::skip(&format!("no network access to VS Code Marketplace: {e}"));
            return;
        }
    }
    let raw = fs::read(&vsix).unwrap();
    let bytes = if raw.starts_with(&[0x1f, 0x8b]) {
        let mut decoder = flate2::read::GzDecoder::new(std::io::Cursor::new(raw));
        let mut out = Vec::new();
        if let Err(e) = decoder.read_to_end(&mut out) {
            support::skip(&format!("could not read VSIX from {}", vsix.display()));
            let _ = e;
            return;
        }
        out
    } else {
        raw
    };
    let pkg = match read_zip_entry(&bytes, "extension/package.json") {
        Ok(Some(p)) => p,
        _ => {
            support::skip("could not read extension/package.json from VSIX");
            return;
        }
    };
    let pkg_json: serde_json::Value = serde_json::from_slice(&pkg).unwrap();
    let detected_version = pkg_json
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("?")
        .to_string();
    let js = match read_zip_entry(&bytes, "/extension.js") {
        Ok(Some(j)) => j,
        _ => {
            support::skip("VSIX has no extension.js");
            return;
        }
    };
    let original = String::from_utf8_lossy(&js).to_string();
    eprintln!(
        "VS Code extension version: {detected_version} ({} bytes)",
        fs::metadata(&vsix).map(|m| m.len()).unwrap_or(0)
    );

    let (content, s1) = vp::apply_part1(&original);
    let (patched, s2) = vp::apply_part2(&content);
    assert_ne!(s1, ApplyStatus::NotFound, "PART 1 pattern not found (unsupported extension version?)");
    assert_ne!(s2, ApplyStatus::NotFound, "PART 2 pattern not found (unsupported extension version?)");
    assert!(
        vp::is_already_patched(&patched),
        "patched extension.js not detected (s1={}, s2={})",
        s1.as_str(),
        s2.as_str()
    );
    let (again, _) = vp::apply_part1(&patched);
    let (again, _) = vp::apply_part2(&again);
    assert_eq!(again, patched, "patch is not idempotent");
    assert_ne!(original, patched, "patch produced no changes");

    if support::node_available() {
        if let Err(e) = support::check_js_syntax(&patched) {
            panic!("node --check failed: {e}");
        }
    }
}
