use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::ide::discovery::{absolutize, clean_path, expand_path};
use crate::utils::file::{get_posix_invoking_user_home, home_dir};

fn user_home() -> PathBuf {
    if !cfg!(windows) {
        let home = get_posix_invoking_user_home();
        if !home.is_empty() {
            return PathBuf::from(home);
        }
    }
    home_dir()
}

fn mtime(path: &Path) -> SystemTime {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .unwrap_or(SystemTime::UNIX_EPOCH)
}

fn extension_roots() -> Vec<PathBuf> {
    let home = user_home();
    let mut roots = Vec::new();
    if let Ok(env_path) = env::var("VSCODE_EXTENSIONS") {
        let p = PathBuf::from(env_path);
        if p.is_dir() {
            roots.push(p);
        }
    }
    roots.extend([
        home.join(".vscode/extensions"),
        home.join(".vscode-insiders/extensions"),
        home.join(".vscode-oss/extensions"),
        home.join(".vscode-server/extensions"),
        home.join(".vscode-server-insiders/extensions"),
    ]);
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for r in roots {
        let abs = absolutize(&r);
        let key = abs.to_string_lossy().to_lowercase();
        if seen.insert(key) && abs.is_dir() {
            out.push(abs);
        }
    }
    out
}

fn find_antigravity_extension_dirs(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(root) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("google.google-antigravity-")
                && entry.file_type().map(|t| t.is_dir()).unwrap_or(false)
            {
                out.push(entry.path());
            }
        }
    }
    out
}

pub fn find_extension_dir() -> Option<PathBuf> {
    let mut dirs = Vec::new();
    for root in extension_roots() {
        dirs.extend(find_antigravity_extension_dirs(&root));
    }
    dirs.sort_by(|a, b| mtime(b).cmp(&mtime(a)));
    dirs.into_iter().next()
}

pub fn find_extension_js() -> Option<PathBuf> {
    let dir = find_extension_dir()?;
    let js = dir.join("extension.js");
    if js.is_file() { Some(js) } else { None }
}

pub fn resolve_extension_path(raw_path: &str) -> Option<PathBuf> {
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
        let direct = resolved.join("extension.js");
        if direct.is_file() {
            return Some(direct);
        }
        let mut hits: Vec<PathBuf> = find_antigravity_extension_dirs(&resolved)
            .into_iter()
            .map(|d| d.join("extension.js"))
            .filter(|p| p.is_file())
            .collect();
        hits.sort_by(|a, b| mtime(b).cmp(&mtime(a)));
        if let Some(first) = hits.into_iter().next() {
            return Some(first);
        }
    }
    None
}

pub fn find_gemini_antigravity_binary() -> Option<PathBuf> {
    let home = user_home();
    let ext = if cfg!(windows) { ".exe" } else { "" };
    for name in ["antigravity", "agy"] {
        let p = home.join(".gemini/bin").join(format!("{name}{ext}"));
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

pub fn describe_gemini_binary_path() -> String {
    let name = if cfg!(windows) {
        "antigravity.exe"
    } else {
        "antigravity"
    };
    format!("~/.gemini/bin/{name}")
}
