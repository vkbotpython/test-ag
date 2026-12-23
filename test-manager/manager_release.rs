//! Проверка бинарного патча `ineligible` -> `inexigible` в Antigravity App (`language_server`).

#[path = "../test-support/mod.rs"]
mod support;

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use open_ag_patcher::ide::discovery::VersionStatus;
use open_ag_patcher::manager::discovery as mdisc;
use open_ag_patcher::manager::patcher as mp;
use open_ag_patcher::utils::atomic::apply_patches_to_data;
use open_ag_patcher::utils::literal as lit;

const DOWNLOAD_PAGE: &str = "https://antigravity.google/download/";

fn find_links_by_attr(html: &str, platform_attr: &str, url_marker: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let re_tag = regex::Regex::new(r"<a\b[^>]*>").unwrap();
    let re_url = regex::Regex::new(r#"href="([^"]+)""#).unwrap();
    let re_plat = regex::Regex::new(&format!(r#"{platform_attr}="([^"]+)""#)).unwrap();
    for m in re_tag.find_iter(html) {
        let tag = m.as_str();
        let Some(url) = re_url.captures(tag).and_then(|c| c.get(1)) else {
            continue;
        };
        let Some(plat) = re_plat.captures(tag).and_then(|c| c.get(1)) else {
            continue;
        };
        if url.as_str().contains(url_marker) {
            out.push((plat.as_str().to_string(), url.as_str().to_string()));
        }
    }
    out
}

fn fetch_archive_url(platform: &str) -> Result<String, String> {
    let html = support::http_get_string(DOWNLOAD_PAGE, 60)?;
    let links = find_links_by_attr(&html, "data-hub-platform", "/antigravity-hub/");
    links
        .into_iter()
        .find(|(p, _)| p == platform)
        .map(|(_, u)| u)
        .ok_or_else(|| format!("platform {platform} not on download page"))
}

fn check_version(url: &str, expected: Option<&str>) -> Result<(), String> {
    let Some(expected) = expected.filter(|e| !e.is_empty()) else {
        return Ok(());
    };
    let re = regex::Regex::new(r"/antigravity-hub/([0-9][0-9.]*)-").unwrap();
    let found = re
        .captures(url)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str())
        .unwrap_or("unknown");
    if found != expected {
        return Err(format!(
            "download page offers App {found}, requested {expected}; set AG_MANAGER_URL to an explicit archive URL"
        ));
    }
    Ok(())
}

fn read_tar<R: Read>(
    reader: R,
) -> Result<(Vec<u8>, String, Option<Vec<u8>>, Option<String>), String> {
    let mut tar = tar::Archive::new(reader);
    let mut binaries: Vec<(String, Vec<u8>)> = Vec::new();
    let mut asars: Vec<(String, Vec<u8>)> = Vec::new();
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
        let base = name.rsplit('/').next().unwrap_or("").to_string();
        if base == "language_server" || base == "language_server.exe" {
            let mut data = Vec::new();
            entry.read_to_end(&mut data).map_err(|e| e.to_string())?;
            binaries.push((name, data));
        } else if base == "app.asar" || base == "app1.asar" {
            let mut data = Vec::new();
            entry.read_to_end(&mut data).map_err(|e| e.to_string())?;
            asars.push((name, data));
        }
    }
    if binaries.is_empty() {
        return Err("archive has no language_server binary".into());
    }
    let chosen = binaries
        .iter()
        .position(|(n, _)| n.contains("/bin/"))
        .unwrap_or(0);
    let (bin_name, bin_data) = binaries.swap_remove(chosen);
    let (asar_data, asar_name) = match asars.into_iter().next() {
        Some((n, d)) => (Some(d), Some(n)),
        None => (None, None),
    };
    Ok((bin_data, bin_name, asar_data, asar_name))
}

fn read_deb(bytes: &[u8]) -> Result<(Vec<u8>, String, Option<Vec<u8>>, Option<String>), String> {
    if !bytes.starts_with(b"!<arch>\n") {
        return Err("not a Debian ar archive".into());
    }
    let mut off = 8usize;
    let mut data_member: Option<(String, &[u8])> = None;
    while off + 60 <= bytes.len() {
        let hdr = &bytes[off..off + 60];
        off += 60;
        let name = std::str::from_utf8(&hdr[0..16])
            .map_err(|e| e.to_string())?
            .trim()
            .trim_end_matches('/')
            .to_string();
        if name.is_empty() {
            break;
        }
        let size_text = std::str::from_utf8(&hdr[48..58]).map_err(|e| e.to_string())?;
        let size: usize = size_text.trim().parse().map_err(|e| {
            format!("invalid ar member size for {name}: {e}")
        })?;
        if off + size > bytes.len() {
            return Err(format!("truncated ar member {name}"));
        }
        if name.starts_with("data.tar") {
            data_member = Some((name.clone(), &bytes[off..off + size]));
            break;
        }
        off += size + (size % 2);
    }
    let (name, data) =
        data_member.ok_or_else(|| "deb archive has no data.tar member".to_string())?;
    if name.ends_with(".xz") {
        let mut out = Vec::new();
        lzma_rs::xz_decompress(&mut std::io::Cursor::new(data), &mut out)
            .map_err(|e| format!("could not decompress {name}: {e}"))?;
        read_tar(std::io::Cursor::new(out))
    } else if name.ends_with(".gz") {
        let decoder = flate2::read::GzDecoder::new(data);
        read_tar(decoder)
    } else if name == "data.tar" {
        read_tar(data)
    } else {
        Err(format!("unsupported deb data archive: {name}"))
    }
}

fn read_archive(archive: &Path) -> Result<(Vec<u8>, String, Option<Vec<u8>>, Option<String>), String> {
    let is_binary = archive
        .file_name()
        .and_then(|n| n.to_str())
        .map(|n| n.to_lowercase().starts_with("language_server"))
        .unwrap_or(false);
    if is_binary {
        let data = fs::read(archive).map_err(|e| e.to_string())?;
        return Ok((
            data,
            archive.to_string_lossy().to_string(),
            None,
            None,
        ));
    }
    let is_deb = archive
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("deb"))
        .unwrap_or(false);
    if is_deb {
        let bytes = fs::read(archive).map_err(|e| e.to_string())?;
        return read_deb(&bytes);
    }
    let file = fs::File::open(archive).map_err(|e| e.to_string())?;
    let decoder = flate2::read::GzDecoder::new(file);
    read_tar(decoder)
}

fn write_temp(workdir: &Path, prefix: &str, data: &[u8]) -> PathBuf {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let path = workdir.join(format!("{prefix}{}-{stamp}", std::process::id()));
    fs::write(&path, data).unwrap();
    path
}

fn build_fake_asar(offset_json: &str) -> Vec<u8> {
    let pkg = br#"{"version":"2.43.0"}"#;
    let json = format!(
        r#"{{"files":{{"package.json":{{"size":{},"offset":{}}}}}}}"#,
        pkg.len(),
        offset_json
    )
    .into_bytes();
    let header_size = json.len() + 8;
    let mut out = Vec::new();
    out.extend(4u32.to_le_bytes());
    out.extend((header_size as u32).to_le_bytes());
    out.extend(((json.len() + 4) as u32).to_le_bytes());
    out.extend((json.len() as u32).to_le_bytes());
    out.extend(&json);
    out.extend(pkg);
    out
}

#[test]
fn asar_version_with_string_and_numeric_offset() {
    let root = support::temp_dir("asar-version");
    for (i, offset_json) in ["\"0\"", "0"].iter().enumerate() {
        let path = root.join(format!("app-{i}.asar"));
        fs::write(&path, build_fake_asar(offset_json)).unwrap();
        assert_eq!(
            mdisc::read_package_json_from_asar(&path).as_deref(),
            Some("2.43.0")
        );
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn count_offsets_and_replace() {
    let original = b"xxineligibleyyineligiblezz";
    assert_eq!(lit::count_subslice(original, lit::OLD), 2);
    assert_eq!(lit::offsets_of(original, lit::OLD), vec![2, 14]);
    let mut data = original.to_vec();
    assert_eq!(lit::replace_subslice(&mut data, lit::OLD, lit::NEW).unwrap(), 2);
    assert_eq!(data, b"xxinexigibleyyinexigiblezz");
    assert_eq!(data.len(), original.len());
}

#[test]
fn status_detection() {
    assert_eq!(lit::status_of_data(b"ineligible"), "unpatched");
    assert_eq!(lit::status_of_data(b"inexigible"), "patched");
    assert_eq!(lit::status_of_data(b"no literal"), "unknown");
    assert_eq!(lit::status_of_data(b"ineligibleinexigible"), "unpatched");
}

#[test]
fn revert_is_byte_exact() {
    let original = b"prefix ineligible suffix";
    let mut patched = original.to_vec();
    lit::replace_subslice(&mut patched, lit::OLD, lit::NEW).unwrap();
    lit::replace_subslice(&mut patched, lit::NEW, lit::OLD).unwrap();
    assert_eq!(patched, original);
}

#[test]
fn gate_validated_write() {
    let original = b"..ineligible..";
    let mut out = original.to_vec();
    apply_patches_to_data(&mut out, &[(2, &lit::GATE)]).unwrap();
    assert_eq!(out, b"..inexigible..");
    assert_eq!(out.len(), original.len());
    let mut bad = original.to_vec();
    assert!(apply_patches_to_data(&mut bad, &[(4, &lit::GATE)]).is_err());
}

#[test]
fn architecture_independence() {
    for blob in [
        [&b"\x48\x85\xc0"[..], lit::OLD, b"\x90"].concat(),
        [&b"\x03\x20\x40\x39"[..], lit::OLD, b"\x1f\x20\x03\xd6"].concat(),
    ] {
        let mut data = blob.clone();
        lit::replace_subslice(&mut data, lit::OLD, lit::NEW).unwrap();
        assert_eq!(lit::status_of_data(&data), "patched");
        assert_eq!(data.len(), blob.len());
    }
}

#[test]
fn architectures_have_distinct_cache_paths() {
    let base = "https://example.com/antigravity-hub/2.40.0-build/";
    let x64 = support::cache_path(
        Path::new("cache"),
        &format!("{base}linux-x64/Antigravity.tar.gz"),
        r"/antigravity-hub/([^/]+)/",
        "app.archive",
    );
    let arm64 = support::cache_path(
        Path::new("cache"),
        &format!("{base}linux-arm/Antigravity.tar.gz"),
        r"/antigravity-hub/([^/]+)/",
        "app.archive",
    );
    assert_ne!(x64, arm64);
}

#[test]
fn manager_release_compatibility() {
    let workdir = match std::env::var("AG_MANAGER_CACHE") {
        Ok(cache) if !cache.is_empty() => {
            let p = PathBuf::from(cache);
            fs::create_dir_all(&p).unwrap();
            p
        }
        _ => support::temp_dir("manager-release-test"),
    };
    let archive = if let Ok(local) = std::env::var("AG_MANAGER_ARCHIVE") {
        let p = PathBuf::from(local);
        if !p.is_file() {
            eprintln!("AG_MANAGER_ARCHIVE does not exist: {}", p.display());
            return;
        }
        p
    } else {
        let platform = std::env::var("AG_MANAGER_PLATFORM").unwrap_or_else(|_| "linux-x64".into());
        let expected = std::env::var("AG_MANAGER_VERSION").ok();
        let url = match std::env::var("AG_MANAGER_URL") {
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
            r"/antigravity-hub/([^/]+)/",
            "app.archive",
        ));
        if !cached.is_file() || fs::metadata(&cached).map(|m| m.len()).unwrap_or(0) < 1000 {
            if let Err(e) = support::download_to_file(&url, &cached, None, 3) {
                support::skip(&format!("could not download App archive: {e}"));
                return;
            }
        }
        eprintln!("App archive: {url} ({platform})");
        cached
    };
    let (original, binary_name, asar_data, _asar_name) = match read_archive(&archive) {
        Ok(v) => v,
        Err(e) => {
            support::skip(&format!("could not read language_server from archive: {e}"));
            return;
        }
    };
    let bin_path = write_temp(&workdir, "language_server-", &original);
    eprintln!("Manager binary: {binary_name} ({} bytes)", original.len());

    let (status, gate) = mp::get_status(&bin_path);
    assert_eq!(status, "unpatched", "fresh language_server is not recognized as unpatched");
    assert!(gate.is_some(), "no gate returned");
    assert!(
        lit::count_subslice(&original, lit::OLD) >= 1,
        "ineligible literal not found in fresh language_server"
    );

    let offsets = lit::offsets_of(&original, lit::OLD);
    assert!(!offsets.is_empty(), "no literals found in fresh language_server");
    let mut data = original.clone();
    let patches: Vec<(usize, &lit::LiteralGate)> = offsets.iter().map(|o| (*o, &lit::GATE)).collect();
    apply_patches_to_data(&mut data, &patches).unwrap();
    assert_eq!(data.len(), original.len(), "patch changed file size");
    let patched_path = write_temp(&workdir, "language_server-patched-", &data);
    assert_eq!(mp::get_status(&patched_path).0, "patched");
    assert!(lit::offsets_of(&data, lit::OLD).is_empty(), "unpatched literals survived");
    let mut again = data.clone();
    apply_patches_to_data(&mut again, &[]).unwrap();
    assert_eq!(again, data, "patch is not idempotent");
    assert_ne!(data, original, "patch produced no changes");

    let mut reverted = data.clone();
    lit::replace_subslice(&mut reverted, lit::NEW, lit::OLD).unwrap();
    assert_eq!(reverted, original);

    if let Some(asar) = asar_data {
        let asar_path = write_temp(&workdir, "app-", &asar);
        let version = mdisc::read_package_json_from_asar(&asar_path);
        assert!(version.is_some(), "no version in app.asar");
        let (status, detected) = mp::check_antigravity_version(&asar_path);
        assert_eq!(detected, version);
        assert_ne!(status, VersionStatus::TooOld, "fresh App is older than MIN_ANTIGRAVITY_VERSION");

        let root = support::temp_dir("manager-layout");
        let bindir = root.join("resources/bin");
        fs::create_dir_all(&bindir).unwrap();
        fs::copy(&bin_path, bindir.join("language_server")).unwrap();
        fs::copy(&asar_path, root.join("resources/app.asar")).unwrap();
        assert_eq!(
            mdisc::find_asar_relative_to_manager(&bindir.join("language_server")),
            Some(root.join("resources/app.asar"))
        );
        let _ = fs::remove_dir_all(&root);
    }
    let _ = fs::remove_file(&bin_path);
    let _ = fs::remove_file(&patched_path);
    let _ = fs::remove_file(&write_temp(&workdir, "unused-", b""));
}
