use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::ide::discovery::{absolutize, clean_path, expand_path};
use crate::utils::file::get_posix_invoking_user_home;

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

#[cfg(windows)]
fn win_candidate_dirs() -> Vec<PathBuf> {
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
            out.push(base.clone());
            let programs = base.join("Programs");
            if programs.is_dir() {
                out.push(programs);
            }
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
    out.into_iter().filter(|p| p.is_dir()).collect()
}

fn posix_candidate_dirs() -> Vec<PathBuf> {
    let user_home = get_posix_invoking_user_home();
    let mut out: Vec<PathBuf> = vec![
        PathBuf::from("/usr/local/bin"),
        PathBuf::from("/usr/bin"),
        PathBuf::from("/opt/antigravity/bin"),
        PathBuf::from("/opt/antigravity"),
    ];
    // Termux/Android: стандартный каталог бинарей — $PREFIX/bin
    // (например /data/data/com.termux/files/usr/bin). Проверка ограничена
    // Android: на других Unix-системах PREFIX иногда выставляется сборочными
    // окружениями и может добавить лишний путь поиска.
    #[cfg(target_os = "android")]
    if let Ok(prefix) = env::var("PREFIX") {
        if !prefix.is_empty() {
            out.push(PathBuf::from(&prefix).join("bin"));
        }
    }
    if !user_home.is_empty() {
        out.push(PathBuf::from(&user_home).join(".local/bin"));
        out.push(PathBuf::from(&user_home).join("bin"));
    } else {
        let h = crate::utils::file::home_dir();
        out.push(h.join(".local/bin"));
        out.push(h.join("bin"));
    }
    out.into_iter().filter(|p| p.is_dir()).collect()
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
fn _win_find() -> Vec<PathBuf> {
    let mut cands = Vec::new();
    if let Ok(w) = which::which("agy") {
        let mut s = w.to_string_lossy().to_string();
        if let Some(pos) = s.rfind('.') {
            s = format!("{}{}", &s[..pos], s[pos..].to_lowercase());
        }
        cands.push(PathBuf::from(s));
    }
    for root in win_candidate_dirs() {
        let direct = root.join("agy/bin/agy.exe");
        if direct.is_file() {
            cands.push(direct);
        }
        for d in find_children(&root, |n| n.eq_ignore_ascii_case("agy")) {
            let p = d.join("bin/agy.exe");
            if p.is_file() {
                cands.push(p);
            }
            for v in find_children(&d, |_| true) {
                let p2 = v.join("bin/agy.exe");
                if p2.is_file() {
                    cands.push(p2);
                }
            }
        }
        for d in find_children(&root, |n| n.to_lowercase().starts_with("agy")) {
            let p = d.join("agy.exe");
            if p.is_file() {
                cands.push(p);
                continue;
            }
            let p2 = d.join("bin/agy.exe");
            if p2.is_file() {
                cands.push(p2);
            }
        }
    }
    dedup_newest(cands)
}

fn _posix_find() -> Vec<PathBuf> {
    let mut cands = Vec::new();
    if let Ok(cwd) = env::current_dir() {
        let local = cwd.join("agy");
        if local.is_file() {
            cands.push(local);
        }
    }
    if let Ok(w) = which::which("agy") {
        cands.push(w);
    }
    for root in posix_candidate_dirs() {
        for p in find_children(&root, |n| n == "agy") {
            if p.is_file() {
                cands.push(p);
            }
        }
    }
    dedup_newest(cands)
}

pub fn find_agy_binary() -> Option<PathBuf> {
    let hits = if cfg!(windows) {
        #[cfg(windows)]
        {
            _win_find()
        }
        #[cfg(not(windows))]
        {
            Vec::new()
        }
    } else {
        _posix_find()
    };
    hits.into_iter().next()
}

pub fn resolve_agy_path(raw_path: &str) -> Option<PathBuf> {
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
        let file_name = if cfg!(windows) { "agy.exe" } else { "agy" };
        let mut hits = Vec::new();
        let direct = resolved.join(file_name);
        if direct.is_file() {
            hits.push(direct);
        }
        let bin = resolved.join("bin").join(file_name);
        if bin.is_file() {
            hits.push(bin);
        }
        for sub in find_children(&resolved, |_| true) {
            if sub.is_dir() {
                let p1 = sub.join(file_name);
                if p1.is_file() {
                    hits.push(p1);
                }
                let p2 = sub.join("bin").join(file_name);
                if p2.is_file() {
                    hits.push(p2);
                }
            }
        }
        if let Some(found) = dedup_newest(hits).into_iter().next() {
            return Some(found);
        }
    }
    None
}
