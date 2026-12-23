//! Совместимость бинарного патча `ineligible` -> `inexigible` с релизами Antigravity CLI.

#[path = "../test-support/mod.rs"]
mod support;

use std::fs;
use std::path::{Path, PathBuf};

use open_ag_patcher::agy::patcher as agy;
use open_ag_patcher::utils::atomic::apply_patches_to_data;
use open_ag_patcher::utils::literal as lit;

const REPO: &str = "google-antigravity/antigravity-cli";
const BINARY_NAMES: &[&str] = &["agy", "agy.exe", "antigravity", "antigravity.exe"];
const ARCHIVE_SUFFIXES: &[&str] = &[".tar.gz", ".tgz", ".zip"];

#[test]
fn count_offsets_and_replace() {
    let original = b"foo ineligible bar ineligibleTiers baz";
    assert_eq!(lit::count_subslice(original, lit::OLD), 2);
    assert_eq!(lit::count_subslice(original, lit::NEW), 0);
    assert_eq!(lit::offsets_of(original, lit::OLD), vec![4, 19]);
    let mut data = original.to_vec();
    let n = lit::replace_subslice(&mut data, lit::OLD, lit::NEW).unwrap();
    assert_eq!(n, 2);
    assert_eq!(data, b"foo inexigible bar inexigibleTiers baz");
    assert_eq!(data.len(), original.len());
    assert_eq!(lit::count_subslice(&data, lit::OLD), 0);
}

#[test]
fn revert_is_byte_exact() {
    let original = b"ineligibleineligibleineligible";
    let mut patched = original.to_vec();
    lit::replace_subslice(&mut patched, lit::OLD, lit::NEW).unwrap();
    lit::replace_subslice(&mut patched, lit::NEW, lit::OLD).unwrap();
    assert_eq!(patched, original);
}

#[test]
fn status_detection() {
    assert_eq!(lit::status_of_data(b"ineligible"), "unpatched");
    assert_eq!(lit::status_of_data(b"inexigible"), "patched");
    assert_eq!(lit::status_of_data(b"nothing here"), "unknown");
    assert_eq!(lit::status_of_data(b"ineligibleinexigible"), "unpatched");
}

#[test]
fn gate_validated_write() {
    let original = b"xxxineligibleyyy";
    let mut out = original.to_vec();
    apply_patches_to_data(&mut out, &[(3, &lit::GATE)]).unwrap();
    assert_eq!(out, b"xxxinexigibleyyy");
    assert_eq!(out.len(), original.len());
    let mut bad = original.to_vec();
    assert!(apply_patches_to_data(&mut bad, &[(5, &lit::GATE)]).is_err());
}

fn find_cli_binaries(root: &Path) -> Vec<PathBuf> {
    support::find_files_recursive(root, BINARY_NAMES)
}

#[test]
fn cli_release_compatibility() {
    let tag = std::env::var("AGY_RELEASE_TAG").ok();
    let api_base = format!("https://api.github.com/repos/{REPO}/releases");
    let api_url = match tag {
        Some(t) if !t.is_empty() => format!("{api_base}/tags/{t}"),
        _ => format!("{api_base}/latest"),
    };
    let mut headers = vec![("Accept", "application/vnd.github+json")];
    let token = std::env::var("GITHUB_TOKEN").ok();
    let auth = token.as_deref().map(|t| format!("Bearer {t}"));
    if let Some(a) = auth.as_deref() {
        headers.push(("Authorization", a));
    }
    let release = match support::http_json(&api_url, 60, &headers) {
        Ok(v) => v,
        Err(e) => {
            support::skip(&format!("no network access to GitHub API: {e}"));
            return;
        }
    };
    let release_tag = release
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or("?")
        .to_string();
    let assets: Vec<serde_json::Value> = release
        .get("assets")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|a| {
            let name = a.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let state = a.get("state").and_then(|v| v.as_str()).unwrap_or("");
            ARCHIVE_SUFFIXES.iter().any(|s| name.ends_with(s)) && state == "uploaded"
        })
        .collect();
    if assets.is_empty() {
        support::skip(&format!("release {release_tag} has no CLI archives"));
        return;
    }

    let workdir = match std::env::var("AGY_TEST_CACHE") {
        Ok(cache) if !cache.is_empty() => {
            let p = PathBuf::from(cache);
            fs::create_dir_all(&p).unwrap();
            p
        }
        _ => support::temp_dir("agy-release-test"),
    };
    eprintln!("Release: {release_tag} ({} archives)", assets.len());

    let mut cases: Vec<(String, PathBuf)> = Vec::new();
    let mut problems: Vec<String> = Vec::new();
    for asset in &assets {
        let name = asset
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let url = asset
            .get("browser_download_url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let size = asset.get("size").and_then(|v| v.as_u64());
        let digest = asset.get("digest").and_then(|v| v.as_str()).unwrap_or("");
        let archive = workdir.join(format!("{release_tag}__{name}"));

        let cached_ok = archive.is_file()
            && size
                .map(|s| fs::metadata(&archive).map(|m| m.len() == s).unwrap_or(false))
                .unwrap_or(false);
        if cached_ok {
            eprintln!("  cached {name}");
        } else {
            eprintln!(
                "  downloading {name} ({:.1} MB)...",
                size.unwrap_or(0) as f64 / 1024.0 / 1024.0
            );
            if let Err(e) = support::download_to_file(&url, &archive, size, 3) {
                support::skip(&format!("network error while downloading: {e}"));
                return;
            }
        }
        if let Some(expected) = digest.strip_prefix("sha256:") {
            let actual = support::sha256_file(&archive).unwrap_or_default();
            assert_eq!(
                actual, expected,
                "sha256 mismatch for {name} (see https://github.com/{REPO}/releases)"
            );
        }
        let dest = workdir.join(format!("{release_tag}__{name} extracted"));
        if !dest.is_dir() {
            fs::create_dir_all(&dest).unwrap();
            if name.ends_with(".zip") {
                if let Err(e) = support::safe_extract_zip(&archive, &dest) {
                    support::skip(&format!("could not extract {name}: {e}"));
                    return;
                }
            } else if let Err(e) = support::safe_extract_tar_gz(&archive, &dest) {
                support::skip(&format!("could not extract {name}: {e}"));
                return;
            }
        }
        let binaries = find_cli_binaries(&dest);
        if binaries.is_empty() {
            problems.push(name.clone());
        }
        for path in binaries {
            eprintln!(
                "  found {name} -> {} ({:.1} MB)",
                path.file_name().unwrap_or_default().to_string_lossy(),
                fs::metadata(&path).map(|m| m.len()).unwrap_or(0) as f64 / 1024.0 / 1024.0
            );
            cases.push((name.clone(), path));
        }
    }

    assert!(
        !cases.is_empty(),
        "no CLI binaries {BINARY_NAMES:?} found in release {release_tag}"
    );
    assert!(
        problems.is_empty(),
        "archives without CLI binary: {problems:?}"
    );

    for (asset, path) in &cases {
        assert_eq!(
            agy::get_status(path).0,
            "unpatched",
            "fresh binary from {asset} is not unpatched; release {release_tag} unsupported?"
        );
        let original = fs::read(path).unwrap();
        assert!(
            lit::count_subslice(&original, lit::OLD) >= 1,
            "ineligible literal not found in {asset} (release {release_tag} unsupported?)"
        );
        assert_eq!(
            lit::count_subslice(&original, lit::NEW),
            0,
            "fresh binary from {asset} already contains inexigible"
        );
        let offsets = lit::offsets_of(&original, lit::OLD);
        assert!(!offsets.is_empty(), "no literals for {asset}");
        let mut patched = original.clone();
        let patches: Vec<(usize, &lit::LiteralGate)> =
            offsets.iter().map(|off| (*off, &lit::GATE)).collect();
        apply_patches_to_data(&mut patched, &patches).unwrap();
        assert_eq!(patched.len(), original.len(), "patch changed file size for {asset}");
        let copy = workdir.join(format!("agy-copy-{}", asset.replace(['/', '\\'], "_")));
        fs::write(&copy, &patched).unwrap();
        assert_eq!(
            agy::get_status(&copy).0,
            "patched",
            "patched binary not detected for {asset}"
        );
        lit::replace_subslice(&mut patched, lit::NEW, lit::OLD).unwrap();
        fs::write(&copy, &patched).unwrap();
        assert_eq!(fs::read(&copy).unwrap(), original);
        assert_eq!(
            agy::get_status(&copy).0,
            "unpatched",
            "restored binary not detected as unpatched for {asset}"
        );
        let _ = fs::remove_file(&copy);
    }
}
