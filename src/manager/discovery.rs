use std::collections::HashSet;
use std::env;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::Value;

use crate::ide::discovery::{absolutize, clean_path, expand_path};

fn mtime(path: &Path) -> SystemTime {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .unwrap_or(SystemTime::UNIX_EPOCH)
}

fn dedup_newest(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut existing: Vec<PathBuf> = paths.into_iter().filter(|p| p.exists()).collect();
    existing.sort_by(|a, b| mtime(b).cmp(&mtime(a)));
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for p in existing {
        let real = fs::canonicalize(&p).unwrap_or_else(|_| p.clone());
        let key = real.to_string_lossy().to_lowercase();
        if seen.insert(key) {
            out.push(p);
        }
    }
    out
}

fn find_children(parent: &Path, predicate: impl Fn(&str) -> bool) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(parent) {
        for entry in entries.flatten() {
            if let Ok(name) = entry.file_name().into_string() {
                if predicate(&name) {
                    out.push(entry.path());
                }
            }
        }
    }
    out
}

#[cfg(windows)]
fn registry_antigravity_locations() -> Vec<PathBuf> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    let mut out = Vec::new();
    let subkeys = [
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        r"SOFTWARE\Wow6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
    ];
    for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        let root = RegKey::predef(hive);
        for subkey in subkeys {
            let Ok(key) = root.open_subkey(subkey) else {
                continue;
            };
            for name in key.enum_keys().flatten() {
                let Ok(sub) = key.open_subkey(&name) else {
                    continue;
                };
                let disp = sub.get_value::<String, _>("DisplayName").unwrap_or_default();
                if !disp.to_lowercase().contains("antigravity") {
                    continue;
                }
                if let Ok(loc) = sub.get_value::<String, _>("InstallLocation") {
                    if !loc.trim().is_empty() {
                        out.push(PathBuf::from(loc));
                    }
                }
            }
        }
    }
    out
}

#[cfg(not(windows))]
fn registry_antigravity_locations() -> Vec<PathBuf> {
    Vec::new()
}

fn win_candidate_roots() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for var in [
        "LOCALAPPDATA",
        "PROGRAMFILES",
        "PROGRAMFILES(X86)",
        "ProgramData",
        "APPDATA",
    ] {
        if let Ok(p) = env::var(var) {
            if p.is_empty() {
                continue;
            }
            let base = PathBuf::from(&p);
            out.push(base.join("Programs"));
            out.push(base);
        }
    }
    if let Ok(up) = env::var("USERPROFILE") {
        if !up.is_empty() {
            out.push(PathBuf::from(up).join("scoop/apps"));
        }
    }
    if let Ok(scoop) = env::var("SCOOP") {
        if !scoop.is_empty() {
            out.push(PathBuf::from(scoop).join("apps"));
        }
    }
    out.extend(registry_antigravity_locations());
    out.into_iter().filter(|p| p.is_dir()).collect()
}

fn posix_candidate_roots() -> Vec<PathBuf> {
    let user_home = crate::utils::file::get_posix_invoking_user_home();
    let mut out: Vec<PathBuf> = vec![
        PathBuf::from("/opt"),
        PathBuf::from("/usr/share"),
        PathBuf::from("/usr/lib"),
        PathBuf::from("/usr/local/share"),
        PathBuf::from("/usr/local/lib"),
    ];
    if cfg!(target_os = "macos") {
        out.push(PathBuf::from("/Applications"));
        if !user_home.is_empty() {
            out.push(PathBuf::from(&user_home).join("Applications"));
        } else {
            out.push(crate::utils::file::home_dir().join("Applications"));
        }
    }
    if !user_home.is_empty() {
        out.push(PathBuf::from(&user_home).join(".local/share"));
    } else {
        out.push(crate::utils::file::home_dir().join(".local/share"));
    }
    out.into_iter().filter(|p| p.is_dir()).collect()
}

pub fn find_manager_binary() -> Option<PathBuf> {
    let exe = if cfg!(windows) {
        "language_server.exe"
    } else {
        "language_server"
    };
    let rel = Path::new("resources").join("bin").join(exe);
    if let Ok(w) = which::which("language_server") {
        return Some(w);
    }
    let mut cands = Vec::new();
    if cfg!(windows) {
        for root in win_candidate_roots() {
            cands.extend(search_antigravity_dirs(&root, &rel));
        }
    } else {
        for root in posix_candidate_roots() {
            cands.extend(search_antigravity_dirs(&root, &rel));
            if cfg!(target_os = "macos") {
                for app in find_children(&root, |n| {
                    let l = n.to_lowercase();
                    l.contains("antigravity") && l.ends_with(".app")
                }) {
                    for res in ["Resources", "resources"] {
                        let p = app.join("Contents").join(res).join("bin/language_server");
                        if p.is_file() {
                            cands.push(p);
                        }
                    }
                }
            }
        }
    }
    dedup_newest(cands).into_iter().next()
}

fn search_antigravity_dirs(root: &Path, rel: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for d in find_children(root, |n| n.to_lowercase().contains("antigravity")) {
        let p1 = d.join(rel);
        if p1.is_file() {
            out.push(p1);
        }
        for sub in find_children(&d, |_| true) {
            let p2 = sub.join(rel);
            if p2.is_file() {
                out.push(p2);
            }
        }
    }
    let direct = root.join(rel);
    if direct.is_file() {
        out.push(direct);
    }
    out
}

pub fn resolve_manager_path(raw_path: &str) -> Option<PathBuf> {
    if raw_path.is_empty() {
        return None;
    }
    let cleaned = clean_path(raw_path);
    if cleaned.is_empty() {
        return None;
    }
    let resolved = absolutize(&expand_path(&cleaned));
    if resolved.is_file() {
        return Some(resolved);
    }
    if resolved.is_dir() {
        let exe = if cfg!(windows) {
            "language_server.exe"
        } else {
            "language_server"
        };
        let p1 = resolved.join("resources").join("bin").join(exe);
        if p1.is_file() {
            return Some(p1);
        }
        if cfg!(target_os = "macos") {
            for sub in [
                "Contents/Resources/bin/language_server",
                "Contents/resources/bin/language_server",
            ] {
                let p = resolved.join(sub);
                if p.is_file() {
                    return Some(p);
                }
            }
        }
        let p3 = resolved.join(exe);
        if p3.is_file() {
            return Some(p3);
        }
    }
    None
}

fn read_asar_header(file: &mut fs::File) -> Option<(Value, u64)> {
    file.seek(SeekFrom::Start(0)).ok()?;
    let mut header_buf = [0u8; 16];
    file.read_exact(&mut header_buf).ok()?;
    let header_size = u32::from_le_bytes(header_buf[4..8].try_into().ok()?) as u64;
    let json_size = u32::from_le_bytes(header_buf[12..16].try_into().ok()?) as u64;
    let mut json_bytes = vec![0u8; json_size as usize];
    file.read_exact(&mut json_bytes).ok()?;
    let header: Value = serde_json::from_slice(&json_bytes).ok()?;
    Some((header, 8 + header_size))
}

fn json_u64(value: &Value) -> Option<u64> {
    value
        .as_u64()
        .or_else(|| value.as_str().and_then(|s| s.trim().parse::<u64>().ok()))
}

pub fn read_package_json_from_asar(asar_path: &Path) -> Option<String> {
    if !asar_path.exists() {
        return None;
    }
    let mut file = fs::File::open(asar_path).ok()?;
    let (header, payload_offset) = read_asar_header(&mut file)?;
    let pkg = header.get("files")?.get("package.json")?;
    let offset = json_u64(pkg.get("offset")?)?;
    let size = json_u64(pkg.get("size")?)?;
    file.seek(SeekFrom::Start(payload_offset + offset)).ok()?;
    let mut data = vec![0u8; size as usize];
    file.read_exact(&mut data).ok()?;
    let pkg_data: Value = serde_json::from_slice(&data).ok()?;
    pkg_data
        .get("version")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

pub fn find_asar_relative_to_manager(manager_path: &Path) -> Option<PathBuf> {
    let mut parent = manager_path.parent()?.to_path_buf();
    for _ in 0..4 {
        for sub in [
            "resources/app.asar",
            "resources/app1.asar",
            "app.asar",
            "app1.asar",
            "Contents/Resources/app.asar",
            "Contents/Resources/app1.asar",
            "Contents/resources/app.asar",
            "Contents/resources/app1.asar",
        ] {
            let p = parent.join(sub);
            if p.exists() {
                return Some(p);
            }
        }
        match parent.parent() {
            Some(p) if p != parent => parent = p.to_path_buf(),
            _ => break,
        }
    }
    None
}

pub fn get_antigravity_version(manager_path: &Path) -> Option<String> {
    let asar_path = find_asar_relative_to_manager(manager_path)?;
    read_package_json_from_asar(&asar_path)
}
