use std::fs;
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use crate::interaction::{Interaction, LogKey};
use crate::utils::atomic::atomic_replace_posix;
use crate::utils::file::{ensure_macos_writable, file_size, fix_posix_permissions, format_bytes};

/// True, если файл занят (приложение запущено). Блокирующим считаем только Windows.
pub fn is_locked(path: &Path) -> bool {
    if !cfg!(windows) {
        return false;
    }
    match fs::OpenOptions::new().read(true).write(true).open(path) {
        Ok(_) => false,
        Err(_) => true,
    }
}

pub fn make_literal_backup(path: &Path, ui: &dyn Interaction, bak_ext: &str) -> Result<(), String> {
    let bak = PathBuf::from(format!("{}{}", path.display(), bak_ext));
    if bak.exists() {
        let same = match (fs::read(path), fs::read(&bak)) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        };
        if same {
            return Ok(());
        }
        let name = bak
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        ui.info_key(LogKey::BackupStaleApp, vec![name]);
    } else {
        let name = bak
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        ui.info_key(LogKey::CreatingBackupTo, vec![name]);
    }
    if cfg!(target_os = "macos") {
        ensure_macos_writable(path);
    }
    if let Err(err) = fs::copy(path, &bak) {
        if cfg!(target_os = "macos") {
            ui.warn_key(LogKey::BackupBlockedMacosRetry, vec![]);
            ensure_macos_writable(path);
            fs::copy(path, &bak).map_err(|e| e.to_string())?;
        } else {
            return Err(err.to_string());
        }
    }
    fix_posix_permissions(&bak);
    ui.ok_key(
        LogKey::BackupCreated,
        vec![
            bak.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
            format_bytes(file_size(&bak)),
        ],
    );
    Ok(())
}

pub fn write_binary(path: &Path, data: &[u8]) -> Result<(), String> {
    if cfg!(windows) {
        let mut file = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .map_err(|e| e.to_string())?;
        file.seek(SeekFrom::Start(0)).map_err(|e| e.to_string())?;
        file.write_all(data).map_err(|e| e.to_string())?;
        file.flush().map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
        Ok(())
    } else {
        if cfg!(target_os = "macos") {
            ensure_macos_writable(path);
        }
        atomic_replace_posix(path, data, None)
    }
}

pub fn copy_to_user_bin(path: &Path, ui: &dyn Interaction) {
    #[cfg(not(unix))]
    {
        let _ = (path, ui);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        use crate::utils::file::get_posix_invoking_user_home;
        let user_home = get_posix_invoking_user_home();
        let dest_dir = if !user_home.is_empty() {
            PathBuf::from(user_home).join(".local/bin")
        } else {
            crate::utils::file::home_dir().join(".local/bin")
        };
        let dest_path = dest_dir.join("agy");
        let abs_src = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let abs_dest = fs::canonicalize(&dest_path).unwrap_or_else(|_| dest_path.clone());
        if abs_src == abs_dest {
            return;
        }
        ui.info_key(
            LogKey::StoringFileUserBin,
            vec![dest_path.display().to_string()],
        );
        let result = (|| -> std::io::Result<()> {
            fs::create_dir_all(&dest_dir)?;
            if dest_path.exists() {
                let _ = fs::remove_file(&dest_path);
            }
            fs::copy(path, &dest_path)?;
            fs::set_permissions(&dest_path, fs::Permissions::from_mode(0o755))?;
            Ok(())
        })();
        match result {
            Ok(_) => ui.ok_key(LogKey::FileCopiedTo, vec![dest_path.display().to_string()]),
            Err(e) => ui.warn_key(
                LogKey::CouldNotCopyFileTo,
                vec![dest_path.display().to_string(), e.to_string()],
            ),
        }
    }
}
