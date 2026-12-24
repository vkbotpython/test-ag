use std::fs;
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

use crate::interaction::{Interaction, LogKey};

pub fn file_hash(path: &Path) -> Option<String> {
    let mut file = fs::File::open(path).ok()?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        use std::io::Read;
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Some(
        hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
    )
}

pub fn file_size(path: &Path) -> u64 {
    fs::metadata(path).map(|m| m.len()).unwrap_or(0)
}

pub fn format_bytes(size_bytes: u64) -> String {
    if size_bytes >= 1024 * 1024 {
        format!("{:.1} MB", size_bytes as f64 / 1024.0 / 1024.0)
    } else if size_bytes >= 1024 {
        format!("{:.1} KB", size_bytes as f64 / 1024.0)
    } else {
        format!("{size_bytes} B")
    }
}

pub fn home_dir() -> PathBuf {
    if let Some(home) = std::env::var_os("HOME").filter(|s| !s.is_empty()) {
        return PathBuf::from(home);
    }
    if let Some(profile) = std::env::var_os("USERPROFILE").filter(|s| !s.is_empty()) {
        return PathBuf::from(profile);
    }
    PathBuf::from(".")
}

/// Возвращает домашний каталог пользователя, вызвавшего sudo, на POSIX.
pub fn get_posix_invoking_user_home() -> String {
    #[cfg(unix)]
    {
        if let Ok(uid) = std::env::var("SUDO_UID") {
            if let Some(dir) = passwd_home(Some(&uid), None) {
                return dir;
            }
        }
        if let Ok(user) = std::env::var("SUDO_USER") {
            if let Some(dir) = passwd_home(None, Some(&user)) {
                return dir;
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            if !home.is_empty() {
                return home;
            }
        }
        return home_dir().to_string_lossy().to_string();
    }
    #[cfg(not(unix))]
    {
        String::new()
    }
}

#[cfg(unix)]
fn passwd_home(uid: Option<&str>, user: Option<&str>) -> Option<String> {
    let content = fs::read_to_string("/etc/passwd").ok()?;
    for line in content.lines() {
        let parts: Vec<&str> = line.split(':').collect();
        if parts.len() < 6 {
            continue;
        }
        let matches = match (uid, user) {
            (Some(u), _) => parts[2] == u,
            (_, Some(n)) => parts[0] == n,
            _ => false,
        };
        if matches {
            return Some(parts[5].to_string());
        }
    }
    None
}

/// Корректирует владельца файла и его содержимого на POSIX при запуске через sudo.
pub fn fix_posix_permissions(path: &Path) {
    #[cfg(unix)]
    {
        if unsafe { libc::getuid() } != 0 {
            return;
        }
        if let (Ok(uid), Ok(gid)) = (std::env::var("SUDO_UID"), std::env::var("SUDO_GID")) {
            let _ = Command::new("chown")
                .args(["-R", &format!("{uid}:{gid}")])
                .arg(path)
                .status();
        }
    }
    #[cfg(not(unix))]
    let _ = path;
}

pub fn backup_json_file(path: &Path) -> String {
    if !path.exists() {
        return String::new();
    }
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let base = format!("{}.bak-{}", path.display(), secs);
    let mut backup_path = PathBuf::from(&base);
    let mut counter = 1;
    while backup_path.exists() {
        counter += 1;
        backup_path = PathBuf::from(format!("{base}-{counter}"));
    }
    if fs::copy(path, &backup_path).is_err() {
        return String::new();
    }
    fix_posix_permissions(&backup_path);
    backup_path.to_string_lossy().to_string()
}

/// Удаляет файл резервной копии после успешного восстановления оригинала.
/// Не фатально: при ошибке удаления только сообщает предупреждение.
pub fn remove_backup_after_restore(bak: &Path, ui: &dyn Interaction) {
    if !bak.exists() {
        return;
    }
    match fs::remove_file(bak) {
        Ok(()) => ui.hint_key(LogKey::BackupFileRemoved, vec![]),
        Err(e) => ui.warn_key(LogKey::CouldNotRemoveBackup, vec![e.to_string()]),
    }
}

pub fn find_app_bundle(path: &Path) -> PathBuf {
    let abs = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let mut p: &Path = &abs;
    loop {
        if p.to_string_lossy().ends_with(".app") {
            return p.to_path_buf();
        }
        match p.parent() {
            Some(parent) if parent != p => p = parent,
            _ => break,
        }
    }
    PathBuf::new()
}

#[cfg(target_os = "macos")]
pub fn remove_macos_immutable_flags(path: &Path) -> bool {
    let p = path.to_string_lossy().to_string();
    for args in [
        vec!["-R", "nouchg,noschg", p.as_str()],
        vec!["-R", "nouchg", p.as_str()],
        vec!["nouchg", p.as_str()],
    ] {
        match Command::new("/usr/bin/chflags").args(&args).output() {
            Ok(res) if res.status.success() => return true,
            Ok(_) => continue,
            Err(_) => break,
        }
    }
    false
}

#[cfg(not(target_os = "macos"))]
pub fn remove_macos_immutable_flags(_path: &Path) -> bool {
    true
}

pub fn remove_macos_quarantine(path: &Path) {
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("/usr/bin/xattr")
            .args(["-dr", "com.apple.quarantine"])
            .arg(path)
            .output();
    }
    #[cfg(not(target_os = "macos"))]
    let _ = path;
}

pub fn ensure_macos_writable(path: &Path) {
    #[cfg(target_os = "macos")]
    {
        if path.exists() {
            remove_macos_immutable_flags(path);
        }
        let app_path = find_app_bundle(path);
        if !app_path.as_os_str().is_empty() && app_path != path {
            remove_macos_immutable_flags(&app_path);
            remove_macos_quarantine(&app_path);
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = path;
}

pub fn resign_macos_bundle(main_js_path: &Path, ui: &dyn Interaction) {
    #[cfg(target_os = "macos")]
    {
        let app_path = find_app_bundle(main_js_path);
        if app_path.as_os_str().is_empty() {
            return;
        }
        let name = app_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        ui.info_key(LogKey::ResigningAdhoc, vec![name.clone()]);
        match Command::new("/usr/bin/codesign")
            .args(["--force", "--deep", "--sign", "-"])
            .arg(&app_path)
            .output()
        {
            Ok(res) if res.status.success() => ui.ok_key(LogKey::AdhocSignatureApplied, vec![]),
            Ok(res) => ui.warn_key(
                LogKey::CodesignFailed,
                vec![String::from_utf8_lossy(&res.stderr).trim().to_string()],
            ),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                ui.warn_key(LogKey::CodesignNotFound, vec![])
            }
            Err(err) => ui.warn_key(LogKey::CodesignFailed, vec![err.to_string()]),
        }
        remove_macos_quarantine(&app_path);
    }
    #[cfg(not(target_os = "macos"))]
    let _ = (main_js_path, ui);
}

pub fn resign_macos_binary(path: &Path, ui: &dyn Interaction) {
    #[cfg(target_os = "macos")]
    {
        let real = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let name = real
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        ui.info_key(LogKey::ResigningAdhoc, vec![name.clone()]);
        match Command::new("/usr/bin/codesign")
            .args(["--force", "--sign", "-"])
            .arg(&real)
            .output()
        {
            Ok(res) if res.status.success() => ui.ok_key(LogKey::AdhocSignatureApplied, vec![]),
            Ok(res) => ui.warn_key(
                LogKey::CodesignFailed,
                vec![String::from_utf8_lossy(&res.stderr).trim().to_string()],
            ),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                ui.warn_key(LogKey::CodesignNotFound, vec![])
            }
            Err(err) => ui.warn_key(LogKey::CodesignFailed, vec![err.to_string()]),
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = (path, ui);
}
