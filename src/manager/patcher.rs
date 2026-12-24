use std::fs;
use std::path::Path;
use std::time::Duration;

use crate::constants::MIN_ANTIGRAVITY_VERSION;
use crate::ide::discovery::VersionStatus;
use crate::interaction::{Interaction, OpReport};
use crate::manager::discovery::{find_asar_relative_to_manager, read_package_json_from_asar};
use crate::utils::atomic::apply_patches_to_data;
use crate::utils::binary::{is_locked, make_literal_backup, write_binary};
use crate::utils::file::{
    ensure_macos_writable, file_hash, file_size, fix_posix_permissions, format_bytes,
    remove_backup_after_restore, resign_macos_binary, resign_macos_bundle,
};
pub use crate::utils::literal::{GATE, NEW, OLD, get_status};
use crate::utils::literal::{count_subslice, offsets_of, replace_subslice};
use crate::utils::update::handle_patch_failure;

pub const BAK_EXT: &str = ".agybak";

pub fn check_antigravity_version(asar_path: &Path) -> (VersionStatus, Option<String>) {
    let Some(ver_str) = read_package_json_from_asar(asar_path) else {
        return (VersionStatus::NotFound, None);
    };
    if !crate::is_valid_version(&ver_str) {
        return (VersionStatus::ParseError, Some(ver_str));
    }
    let status = if crate::version_gte(&ver_str, MIN_ANTIGRAVITY_VERSION) {
        VersionStatus::Ok
    } else {
        VersionStatus::TooOld
    };
    (status, Some(ver_str))
}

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

pub fn do_patch_manager(path: &Path, ui: &dyn Interaction) -> Option<OpReport> {
    if !path.is_file() {
        return None;
    }
    let hash_before = file_hash(path).unwrap_or_default();
    ui.info(&format!("Target: {}", path.display()));
    ui.hint(&format!("Size: {}", format_bytes(file_size(path))));

    if let Some(asar_path) = find_asar_relative_to_manager(path) {
        let (ver_status, ver_str) = check_antigravity_version(&asar_path);
        match ver_status {
            VersionStatus::TooOld => {
                let v = ver_str.clone().unwrap_or_default();
                ui.err(&format!("Unsupported version: {v}"));
                ui.err(&format!("Minimum required: {MIN_ANTIGRAVITY_VERSION}"));
                ui.hint("Please update Antigravity and try again.");
                if !ui.confirm("Proceed anyway?") {
                    return None;
                }
            }
            VersionStatus::NotFound => {
                ui.warn("Could not detect Antigravity version (package.json not found in ASAR).");
                if !ui.confirm("Proceed without version check?") {
                    return None;
                }
            }
            VersionStatus::ParseError => {
                let v = ver_str.clone().unwrap_or_default();
                ui.warn(&format!("Could not parse version string: {v}"));
                if !ui.confirm("Proceed anyway?") {
                    return None;
                }
            }
            VersionStatus::Ok => {}
        }
    }

    let mut write_success = false;
    let mut offsets: Vec<usize> = Vec::new();
    for attempt in 0..2 {
        if is_locked(path) {
            if attempt == 0 {
                ui.warn("Binary is locked (Antigravity Manager is running).");
                if ui.confirm(
                    "Would you like to automatically close running Antigravity processes and retry?",
                ) {
                    crate::utils::admin::terminate_processes(&[
                        "Antigravity",
                        "Antigravity IDE",
                        "antigravity",
                        "antigravity-ide",
                        "language_server",
                    ]);
                    sleep_secs(1.5);
                    continue;
                }
            }
            ui.err("File is locked — close the app first.");
            return None;
        }
        let mut bdata = match fs::read(path) {
            Ok(d) => d,
            Err(e) => {
                ui.err(&format!("Read error: {e}"));
                return None;
            }
        };
        let n_old = count_subslice(&bdata, OLD);
        let n_new = count_subslice(&bdata, NEW);
        if n_old == 0 {
            if n_new > 0 {
                ui.hint("Antigravity Manager already patched (ineligible -> inexigible).");
                return None;
            }
            ui.err("ineligible literal not found — nothing to patch (unsupported version?)");
            handle_patch_failure(ui);
            return None;
        }
        offsets = offsets_of(&bdata, OLD);
        if n_new == 0 {
            if let Err(e) = make_literal_backup(path, ui, BAK_EXT) {
                ui.err(&format!("Backup error: {e}"));
                if cfg!(target_os = "macos") {
                    ui.hint("macOS blocked writing inside Antigravity.app (Errno 1 Operation not permitted).");
                    ui.hint("Close Antigravity, then re-run the patcher with sudo.");
                } else {
                    ui.hint("No write access — re-run as admin/root and close Antigravity first.");
                }
                handle_patch_failure(ui);
                return None;
            }
        }
        let patches: Vec<(usize, &crate::utils::literal::LiteralGate)> =
            offsets.iter().map(|off| (*off, &GATE)).collect();
        if let Err(e) = apply_patches_to_data(&mut bdata, &patches) {
            ui.err(&format!("Write error: {e}"));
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
                        ui.warn(&format!("Write blocked by macOS (flags/owner): {e}"));
                        ensure_macos_writable(path);
                        sleep_secs(0.5);
                        continue;
                    }
                    ui.warn(&format!("Permission denied (file locked): {e}"));
                    if ui.confirm(
                        "Would you like to automatically close running processes and retry?",
                    ) {
                        crate::utils::admin::terminate_processes(&[
                            "Antigravity",
                            "Antigravity IDE",
                            "antigravity",
                            "antigravity-ide",
                            "language_server",
                        ]);
                        sleep_secs(1.5);
                        continue;
                    }
                }
                ui.err(&format!("Write error (Permission denied): {e}"));
                if cfg!(target_os = "macos") {
                    ui.hint("Close Antigravity and re-run with sudo.");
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
    ui.step(
        "Patch manager binary",
        Some(true),
        &format!("{} occurrence(s)", offsets.len()),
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
    ui.hint("Restart Antigravity/Antigravity IDE for the changes to take effect.");
    Some(OpReport {
        title: "PATCH COMPLETE".into(),
        rows,
        success: true,
    })
}

pub fn do_restore_manager(path: &Path, ui: &dyn Interaction) -> Option<OpReport> {
    if !path.is_file() {
        ui.err(&format!("Target is not a file: {}", path.display()));
        return None;
    }
    let bak = std::path::PathBuf::from(format!("{}{}", path.display(), BAK_EXT));
    let (status, _) = get_status(path);
    if status != "patched" {
        ui.hint("Manager is already clean — revert not needed (downgrade protection).");
        return None;
    }
    if is_locked(path) {
        ui.err("Binary is locked — close the app first.");
        return None;
    }
    if !ui.confirm("Restore Manager from backup?") {
        ui.hint("Restore cancelled.");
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
            ui.err(&format!("Restore error: {e}"));
            return None;
        }
        fix_posix_permissions(path);
        remove_backup_after_restore(&bak, ui);
        "backup".to_string()
    } else {
        let mut data = match fs::read(path) {
            Ok(d) => d,
            Err(e) => {
                ui.err(&format!("Restore error: {e}"));
                return None;
            }
        };
        let reverted = match replace_subslice(&mut data, NEW, OLD) {
            Ok(n) => n,
            Err(e) => {
                ui.err(&format!("Restore error: {e}"));
                return None;
            }
        };
        if reverted == 0 {
            ui.err("Nothing to revert on place (inexigible literal not found).");
            return None;
        }
        if let Err(e) = write_binary(path, &data) {
            ui.err(&format!("Restore error: {e}"));
            return None;
        }
        fix_posix_permissions(path);
        format!("in-place ({reverted} occurrence(s))")
    };
    let hash_after = file_hash(path).unwrap_or_default();
    resign_macos_bundle(path, ui);
    resign_macos_binary(path, ui);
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
