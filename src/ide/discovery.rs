use std::cmp::Ordering;
use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use crate::compare_versions;
#[cfg(windows)]
use crate::constants::AG_REGISTRY_SUBKEY;
use crate::constants::MIN_AG_VERSION;
use crate::utils::file::{get_posix_invoking_user_home, home_dir};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VersionStatus {
    Ok,
    TooOld,
    NotFound,
    ParseError,
}

pub fn clean_path(raw_path: &str) -> String {
    raw_path
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .trim()
        .to_string()
}

pub fn expand_path(raw: &str) -> PathBuf {
    let mut s = raw.to_string();
    // Windows %VAR%
    if cfg!(windows) {
        let mut out = String::new();
        let mut chars = s.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '%' {
                let mut name = String::new();
                let mut closed = false;
                while let Some(&nc) = chars.peek() {
                    chars.next();
                    if nc == '%' {
                        closed = true;
                        break;
                    }
                    name.push(nc);
                }
                if closed && !name.is_empty() {
                    if let Ok(val) = env::var(&name) {
                        out.push_str(&val);
                        continue;
                    }
                    out.push('%');
                    out.push_str(&name);
                    out.push('%');
                } else {
                    out.push('%');
                    out.push_str(&name);
                }
            } else {
                out.push(c);
            }
        }
        s = out;
    }
    // POSIX $VAR / ${VAR}
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '$' {
            if chars.peek() == Some(&'{') {
                chars.next();
                let mut name = String::new();
                while let Some(&nc) = chars.peek() {
                    chars.next();
                    if nc == '}' {
                        break;
                    }
                    name.push(nc);
                }
                if let Ok(val) = env::var(&name) {
                    out.push_str(&val);
                } else {
                    out.push_str("${");
                    out.push_str(&name);
                    out.push('}');
                }
            } else {
                let mut name = String::new();
                while let Some(&nc) = chars.peek() {
                    if nc.is_ascii_alphanumeric() || nc == '_' {
                        chars.next();
                        name.push(nc);
                    } else {
                        break;
                    }
                }
                if !name.is_empty() {
                    if let Ok(val) = env::var(&name) {
                        out.push_str(&val);
                    } else {
                        out.push('$');
                        out.push_str(&name);
                    }
                } else {
                    out.push('$');
                }
            }
        } else {
            out.push(c);
        }
    }
    s = out;
    if s == "~" {
        return home_dir();
    }
    if let Some(rest) = s.strip_prefix("~/").or_else(|| s.strip_prefix("~\\")) {
        return home_dir().join(rest);
    }
    let p = PathBuf::from(&s);
    if p.is_absolute() {
        p
    } else {
        env::current_dir().unwrap_or_else(|_| PathBuf::from(".")).join(p)
    }
}

pub fn absolutize(path: &Path) -> PathBuf {
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    };
    let mut out = PathBuf::new();
    for comp in abs.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn main_js_subs() -> [&'static str; 4] {
    [
        "resources/app/out/main.js",
        "resources/app/main.js",
        "out/main.js",
        "main.js",
    ]
}

fn has_any_main_js(dir: &Path) -> bool {
    main_js_subs().iter().any(|sub| dir.join(sub).exists())
}

pub fn find_portable_candidates(search_type: &str) -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    let mut home = if cfg!(windows) {
        PathBuf::new()
    } else {
        PathBuf::from(get_posix_invoking_user_home())
    };
    if home.as_os_str().is_empty() {
        home = home_dir();
    }
    if home.is_dir() {
        for sub in [
            "Downloads", "Загрузки", "downloads", "загрузки", "Desktop", "Рабочий стол",
            "desktop", "рабочий стол", "Documents", "Документы", "documents", "документы",
        ] {
            let p = home.join(sub);
            if p.is_dir() {
                roots.push(p);
            }
        }
    }
    if !cfg!(windows) {
        let sudo_user = env::var("SUDO_USER").ok();
        for folder_type in ["DOWNLOAD", "DESKTOP", "DOCUMENTS"] {
            let mut cmd = if let Some(ref user) = sudo_user {
                let mut c = Command::new("sudo");
                c.args(["-u", user, "xdg-user-dir", folder_type]);
                c
            } else {
                let mut c = Command::new("xdg-user-dir");
                c.arg(folder_type);
                c
            };
            if let Ok(res) = cmd.output() {
                if res.status.success() {
                    let path = String::from_utf8_lossy(&res.stdout).trim().to_string();
                    if !path.is_empty() {
                        let p = PathBuf::from(path);
                        if p.is_dir() {
                            roots.push(p);
                        }
                    }
                }
            }
        }
    }
    if let Ok(cwd) = env::current_dir() {
        if cwd.is_dir() {
            roots.push(cwd);
        }
    }
    if cfg!(windows) {
        for letter in b'A'..=b'Z' {
            if letter == b'C' {
                continue;
            }
            let drive = format!("{}:\\", letter as char);
            let p = PathBuf::from(&drive);
            if p.exists() {
                roots.push(p);
            }
        }
    }
    if home.is_dir() {
        roots.push(home);
    }

    let mut seen = HashSet::new();
    let mut unique_roots = Vec::new();
    for r in roots {
        let r_abs = absolutize(&r);
        if seen.insert(r_abs.clone()) {
            unique_roots.push(r_abs);
        }
    }

    let prune = [
        ".git",
        "node_modules",
        "AppData",
        "Application Data",
        "Library",
        "System Volume Information",
        "$RECYCLE.BIN",
        "Windows",
        "Program Files",
        "Program Files (x86)",
        "usr",
        "var",
        "sys",
        "proc",
        "dev",
        "dist",
        "build",
        "__pycache__",
        ".idea",
        ".vscode",
    ];
    let prune_lower: HashSet<String> = prune.iter().map(|s| s.to_lowercase()).collect();
    let mut candidates: Vec<PathBuf> = Vec::new();
    let mut visited_dirs = 0usize;
    let max_dirs = 1500usize;

    for root in &unique_roots {
        if !root.is_dir() {
            continue;
        }
        let mut stack: Vec<(PathBuf, usize)> = vec![(root.clone(), 0)];
        while let Some((dirpath, depth)) = stack.pop() {
            visited_dirs += 1;
            if visited_dirs > max_dirs {
                return candidates;
            }
            if depth >= 3 {
                continue;
            }
            let entries = match fs::read_dir(&dirpath) {
                Ok(e) => e,
                Err(_) => continue,
            };
            let mut children = Vec::new();
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with('.') || prune_lower.contains(&name.to_lowercase()) {
                    continue;
                }
                if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                    children.push(entry.path());
                }
            }
            let lower = dirpath.to_string_lossy().to_lowercase();
            let is_match = lower.contains("antigravity") || &dirpath == root;
            if is_match && !candidates.contains(&dirpath) {
                if search_type == "ide" {
                    if has_any_main_js(&dirpath) {
                        candidates.push(dirpath.clone());
                    }
                } else if search_type == "antigravity"
                    && (dirpath.join("resources/app.asar").exists()
                        || dirpath.join("resources/app1.asar").exists())
                {
                    candidates.push(dirpath.clone());
                }
            }
            for child in children {
                stack.push((child, depth + 1));
            }
        }
    }
    candidates
}

#[cfg(windows)]
fn registry_install_locations() -> Vec<String> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    let mut out = Vec::new();
    for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        if let Ok(key) = RegKey::predef(hive).open_subkey(AG_REGISTRY_SUBKEY) {
            if let Ok(loc) = key.get_value::<String, _>("InstallLocation") {
                if !loc.trim().is_empty() {
                    out.push(loc.trim().to_string());
                }
            }
        }
    }
    out
}

#[cfg(not(windows))]
fn registry_install_locations() -> Vec<String> {
    Vec::new()
}

pub fn find_install_root() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if cfg!(target_os = "macos") {
        let home = home_dir();
        for app in [
            PathBuf::from("/Applications/Antigravity IDE.app"),
            home.join("Applications/Antigravity IDE.app"),
            PathBuf::from("/Applications/antigravity ide.app"),
            home.join("Applications/antigravity ide.app"),
        ] {
            candidates.push(app.join("Contents/Resources/app"));
        }
    } else if cfg!(unix) {
        candidates.extend([
            PathBuf::from("/usr/share/antigravity-ide"),
            PathBuf::from("/opt/Antigravity IDE"),
            PathBuf::from("/opt/antigravity-ide"),
            PathBuf::from("/opt/antigravity ide"),
            PathBuf::from("/opt/Antigravity IDE/resources/app/out"),
        ]);
    }
    if cfg!(windows) {
        if let Some(local) = env::var_os("LOCALAPPDATA") {
            candidates.push(PathBuf::from(local).join("Programs/Antigravity IDE"));
        }
        if let Some(pf) = env::var_os("PROGRAMFILES") {
            candidates.push(PathBuf::from(pf).join("Antigravity IDE"));
        }
        if let Some(pfx86) = env::var_os("PROGRAMFILES(X86)") {
            candidates.push(PathBuf::from(pfx86).join("Antigravity IDE"));
        }
        for loc in registry_install_locations() {
            candidates.push(PathBuf::from(loc));
        }
    }
    for path in candidates {
        if has_any_main_js(&path) {
            return Some(path);
        }
    }
    let portable = find_portable_candidates("ide");
    portable.into_iter().next()
}

pub fn find_main_js(root: &Path) -> Option<PathBuf> {
    let mut root = root.to_path_buf();
    let root_str = root.to_string_lossy().to_lowercase();
    if cfg!(target_os = "macos") && root_str.ends_with(".app") && root.is_dir() {
        root = root.join("Contents/Resources/app");
    }
    for sub in main_js_subs() {
        let p = root.join(sub);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

#[cfg(target_os = "macos")]
fn version_from_info_plist(main_js_path: &Path) -> Option<String> {
    let mut p = main_js_path.parent()?.to_path_buf();
    let mut app_path: Option<PathBuf> = None;
    loop {
        if p.to_string_lossy().ends_with(".app") {
            app_path = Some(p.clone());
            break;
        }
        match p.parent() {
            Some(parent) if parent != p => p = parent.to_path_buf(),
            _ => break,
        }
    }
    let app_path = app_path?;
    let plist = app_path.join("Contents/Info.plist");
    let content = fs::read_to_string(&plist).ok()?;
    let mut short = None;
    let mut bundle = None;
    let mut last_key = String::new();
    for line in content.lines() {
        let t = line.trim();
        if t == "<key>CFBundleShortVersionString</key>" {
            last_key = "short".into();
            continue;
        }
        if t == "<key>CFBundleVersion</key>" {
            last_key = "bundle".into();
            continue;
        }
        if t.starts_with("<string>") && t.ends_with("</string>") {
            let val = t
                .trim_start_matches("<string>")
                .trim_end_matches("</string>")
                .trim()
                .to_string();
            if last_key == "short" && short.is_none() {
                short = Some(val);
            } else if last_key == "bundle" && bundle.is_none() {
                bundle = Some(val);
            }
            last_key.clear();
        }
    }
    short.filter(|s| !s.is_empty()).or(bundle)
}

#[cfg(target_os = "macos")]
fn get_ag_version(main_js_path: &Path) -> (Option<String>, bool) {
    if let Some(ver) = version_from_info_plist(main_js_path) {
        return (Some(ver), false);
    }
    if let Some(dir) = main_js_path.parent() {
        for pkg in [dir.join("../package.json"), dir.join("package.json")] {
            if let Ok(content) = fs::read_to_string(&pkg) {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&content) {
                    if let Some(ver) = v.get("version").and_then(|x| x.as_str()) {
                        if !ver.trim().is_empty() {
                            return (Some(ver.trim().to_string()), false);
                        }
                    }
                }
            }
        }
    }
    (None, false)
}

#[cfg(all(unix, not(target_os = "macos")))]
fn get_ag_version(main_js_path: &Path) -> (Option<String>, bool) {
    let pkg_names = ["antigravity-ide", "antigravity-ide-bin", "antigravity-ide-custom"];
    for pkg in pkg_names {
        if let Ok(res) = Command::new("dpkg-query")
            .args(["-W", "-f=${Version}", pkg])
            .output()
        {
            if res.status.success() {
                let ver = String::from_utf8_lossy(&res.stdout).trim().to_string();
                if !ver.is_empty() {
                    return (Some(ver), true);
                }
            }
        }
    }
    for pkg in pkg_names {
        if let Ok(res) = Command::new("rpm")
            .args(["-q", "--queryformat", "%{VERSION}", pkg])
            .output()
        {
            if res.status.success() {
                let ver = String::from_utf8_lossy(&res.stdout).trim().to_string();
                if !ver.is_empty() {
                    return (Some(ver), true);
                }
            }
        }
    }
    if let Some(dir) = main_js_path.parent() {
        for pkg in [dir.join("../package.json"), dir.join("package.json")] {
            if let Ok(content) = fs::read_to_string(&pkg) {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&content) {
                    if let Some(ver) = v.get("version").and_then(|x| x.as_str()) {
                        if !ver.trim().is_empty() {
                            return (Some(ver.trim().to_string()), false);
                        }
                    }
                }
            }
        }
    }
    (None, false)
}

#[cfg(windows)]
fn get_ag_version(_main_js_path: &Path) -> (Option<String>, bool) {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        if let Ok(key) = RegKey::predef(hive).open_subkey(AG_REGISTRY_SUBKEY) {
            if let Ok(ver) = key.get_value::<String, _>("DisplayVersion") {
                if !ver.trim().is_empty() {
                    return (Some(ver.trim().to_string()), true);
                }
            }
        }
    }
    (None, false)
}

#[cfg(not(any(unix, windows)))]
fn get_ag_version(_main_js_path: &Path) -> (Option<String>, bool) {
    (None, false)
}

pub fn check_ag_version(main_js_path: &Path) -> (VersionStatus, Option<String>) {
    let (ver_str, is_pkg_mgr) = get_ag_version(main_js_path);
    let Some(ver_str) = ver_str else {
        return (VersionStatus::NotFound, None);
    };
    if !crate::is_valid_version(&ver_str) {
        return (VersionStatus::ParseError, Some(ver_str));
    }
    let min_ver_str = if !cfg!(windows) && !is_pkg_mgr {
        "1.107.0"
    } else {
        MIN_AG_VERSION
    };
    let status = if compare_versions(&ver_str, min_ver_str) != Ordering::Less {
        VersionStatus::Ok
    } else {
        VersionStatus::TooOld
    };
    (status, Some(ver_str))
}

pub fn parse_version_safe(ver_str: &str) -> Option<&str> {
    if ver_str.is_empty() || !crate::is_valid_version(ver_str) {
        None
    } else {
        Some(ver_str)
    }
}

pub fn resolve_target_path(raw_path: &str) -> Option<PathBuf> {
    if raw_path.is_empty() {
        return None;
    }
    let cleaned = clean_path(raw_path);
    if cleaned.is_empty() {
        return None;
    }
    let resolved = absolutize(&expand_path(&cleaned));
    if resolved.is_dir() {
        if let Some(found) = find_main_js(&resolved) {
            return Some(found);
        }
    }
    Some(resolved)
}
