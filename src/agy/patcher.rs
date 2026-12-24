use std::fs;
use std::path::Path;
use std::time::Duration;

use crate::interaction::{Interaction, LogKey, OpReport};
use crate::utils::atomic::apply_patches_to_data;
use crate::utils::binary::{copy_to_user_bin, is_locked, make_literal_backup, write_binary};
use crate::utils::file::{
    ensure_macos_writable, file_hash, file_size, fix_posix_permissions, format_bytes,
    remove_backup_after_restore, resign_macos_binary, resign_macos_bundle,
};
pub use crate::utils::literal::{GATE, NEW, OLD, get_status};
use crate::utils::literal::{count_subslice, offsets_of, replace_subslice};
use crate::utils::update::handle_patch_failure;

pub const BAK_EXT: &str = ".agybak";

pub fn is_already_patched(path: &Path) -> bool {
    get_status(path).0 == "patched"
}

fn hash_short(hash: &str) -> String {
    if hash.len() >= 64 {
        format!("{}...{}", &hash[..8], &hash[56..])
    } else {
        hash.to_string()
    }
}

fn sleep_secs(secs: f64) {
    std::thread::sleep(Duration::from_secs_f64(secs));
}

pub fn do_patch_agy(path: &Path, ui: &dyn Interaction) -> Option<OpReport> {
    if !path.is_file() {
        return None;
    }
    let hash_before = file_hash(path).unwrap_or_default();
    ui.info_key(LogKey::Target, vec![path.display().to_string()]);
    ui.hint_key(LogKey::Size, vec![format_bytes(file_size(path))]);

    let mut write_success = false;
    let mut offsets: Vec<usize> = Vec::new();
    for attempt in 0..2 {
        if is_locked(path) {
            if attempt == 0 {
                ui.warn_key(LogKey::AgyBinaryLocked, vec![]);
                if ui.confirm(
                    "Would you like to automatically close running agy processes and retry?",
                ) {
                    crate::utils::admin::terminate_processes(&["agy"]);
                    sleep_secs(1.5);
                    continue;
                }
            }
            ui.err_key(LogKey::FileLockedCloseAgy, vec![]);
            return None;
        }

        let mut bdata = match fs::read(path) {
            Ok(d) => d,
            Err(e) => {
                ui.err_key(LogKey::ReadError, vec![e.to_string()]);
                return None;
            }
        };
        let n_old = count_subslice(&bdata, OLD);
        let n_new = count_subslice(&bdata, NEW);
        if n_old == 0 {
            if n_new > 0 {
                ui.hint_key(LogKey::AgyAlreadyPatched, vec![]);
                return None;
            }
            ui.err_key(LogKey::IneligibleLiteralNotFound, vec![]);
            handle_patch_failure(ui);
            return None;
        }
        offsets = offsets_of(&bdata, OLD);
        if n_new == 0 {
            if let Err(e) = make_literal_backup(path, ui, BAK_EXT) {
                ui.err_key(LogKey::BackupError, vec![e]);
                if cfg!(target_os = "macos") {
                    ui.hint_key(LogKey::MacosBlockedWriting, vec![]);
                    ui.hint_key(LogKey::CloseAntigravityRerunSudo, vec![]);
                } else {
                    ui.hint_key(LogKey::NoWriteAccessCloseAgy, vec![]);
                }
                handle_patch_failure(ui);
                return None;
            }
        }
        let patches: Vec<(usize, &crate::utils::literal::LiteralGate)> =
            offsets.iter().map(|off| (*off, &GATE)).collect();
        if let Err(e) = apply_patches_to_data(&mut bdata, &patches) {
            ui.err_key(LogKey::WriteError, vec![e]);
            handle_patch_failure(ui);
            return None;
        }
        match write_binary(path, &bdata) {
            Ok(_) => {
                write_success = true;
                break;
            }
            Err(e) => {
                if attempt == 0 {
                    if cfg!(target_os = "macos") {
                        ui.warn_key(LogKey::WriteBlockedMacos, vec![e.clone()]);
                        ensure_macos_writable(path);
                        sleep_secs(0.5);
                        continue;
                    }
                    ui.warn_key(LogKey::PermissionDeniedFileLocked, vec![e.clone()]);
                    if ui.confirm(
                        "Would you like to automatically close running agy processes and retry?",
                    ) {
                        crate::utils::admin::terminate_processes(&["agy"]);
                        sleep_secs(1.5);
                        continue;
                    }
                }
                ui.err_key(LogKey::WriteError, vec![e]);
                if cfg!(target_os = "macos") {
                    ui.hint_key(LogKey::CloseAntigravityRerunSudoShort, vec![]);
                }
                handle_patch_failure(ui);
                return None;
            }
        }
    }
    if !write_success {
        handle_patch_failure(ui);
        return None;
    }
    let hash_after = file_hash(path).unwrap_or_default();
    resign_macos_bundle(path, ui);
    resign_macos_binary(path, ui);
    copy_to_user_bin(path, ui);
    ui.step_key(
        LogKey::StepPatchAgy,
        Some(true),
        vec![offsets.len().to_string()],
    );
    let mut rows = vec![
        (
            "Target".to_string(),
            path.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
        ),
        ("Patch".to_string(), GATE.desc.to_string()),
        ("Matches".to_string(), offsets.len().to_string()),
    ];
    if !hash_before.is_empty() && !hash_after.is_empty() {
        rows.push(("Before".to_string(), hash_short(&hash_before)));
        rows.push(("After".to_string(), hash_short(&hash_after)));
    }
    ui.hint_key(LogKey::RestartAgy, vec![]);
    Some(OpReport {
        title: "PATCH COMPLETE".into(),
        rows,
        success: true,
    })
}

pub fn do_restore_agy(path: &Path, ui: &dyn Interaction) -> Option<OpReport> {
    if !path.is_file() {
        ui.err_key(LogKey::TargetIsNotFile, vec![path.display().to_string()]);
        return None;
    }
    let bak = std::path::PathBuf::from(format!("{}{}", path.display(), BAK_EXT));
    let (status, _) = get_status(path);
    if status != "patched" {
        ui.hint_key(LogKey::AgyAlreadyClean, vec![]);
        return None;
    }
    if is_locked(path) {
        ui.err_key(LogKey::FileLockedCloseAgy, vec![]);
        return None;
    }
    if !ui.confirm("Restore agy from backup?") {
        ui.hint_key(LogKey::RestoreCancelled, vec![]);
        return None;
    }
    let hash_before = file_hash(path).unwrap_or_default();
    let source = if bak.exists() {
        let result = if cfg!(windows) {
            fs::copy(&bak, path).map(|_| ()).map_err(|e| e.to_string())
        } else {
            match fs::read(&bak) {
                Ok(bak_data) => crate::utils::atomic::atomic_replace_posix(path, &bak_data, Some(&bak)),
                Err(e) => Err(e.to_string()),
            }
        };
        if let Err(e) = result {
            ui.err_key(LogKey::RestoreError, vec![e]);
            return None;
        }
        fix_posix_permissions(path);
        remove_backup_after_restore(&bak, ui);
        "backup".to_string()
    } else {
        let mut data = match fs::read(path) {
            Ok(d) => d,
            Err(e) => {
                ui.err_key(LogKey::RestoreError, vec![e.to_string()]);
                return None;
            }
        };
        let reverted = match replace_subslice(&mut data, NEW, OLD) {
            Ok(n) => n,
            Err(e) => {
                ui.err_key(LogKey::RestoreError, vec![e]);
                return None;
            }
        };
        if reverted == 0 {
            ui.err_key(LogKey::NothingToRevertInexigible, vec![]);
            return None;
        }
        if let Err(e) = write_binary(path, &data) {
            ui.err_key(LogKey::RestoreError, vec![e]);
            return None;
        }
        fix_posix_permissions(path);
        format!("in-place ({reverted} occurrence(s))")
    };
    let hash_after = file_hash(path).unwrap_or_default();
    resign_macos_bundle(path, ui);
    resign_macos_binary(path, ui);
    copy_to_user_bin(path, ui);
    let mut rows = vec![
        (
            "Target".to_string(),
            path.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
        ),
        ("Source".to_string(), source),
    ];
    if !hash_before.is_empty() && !hash_after.is_empty() && hash_before != hash_after {
        rows.push(("Before".to_string(), hash_short(&hash_before)));
        rows.push(("After".to_string(), hash_short(&hash_after)));
    }
    Some(OpReport {
        title: "RESTORE COMPLETE".into(),
        rows,
        success: true,
    })
}
