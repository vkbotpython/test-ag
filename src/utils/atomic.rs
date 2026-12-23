use std::fs;
use std::path::Path;

use crate::utils::literal::LiteralGate;

#[cfg(unix)]
pub fn fsync_dir(dirpath: &Path) {
    use std::os::unix::io::AsRawFd;
    if let Ok(dir) = fs::File::open(dirpath) {
        unsafe {
            libc::fsync(dir.as_raw_fd());
        }
    }
}

#[cfg(not(unix))]
pub fn fsync_dir(_dirpath: &Path) {}

/// Атомарная замена файла на POSIX с безопасным временным файлом.
pub fn atomic_replace_posix(
    path: &Path,
    data: &[u8],
    meta_source: Option<&Path>,
) -> Result<(), String> {
    let abs = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());

    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::fs::MetadataExt;
        use std::os::unix::fs::OpenOptionsExt;
        use std::os::unix::io::AsRawFd;

        let lmeta = fs::symlink_metadata(&abs).map_err(|e| e.to_string())?;
        if lmeta.file_type().is_symlink() {
            return Err("Refusing to patch symlink".into());
        }
        if !lmeta.file_type().is_file() {
            return Err("Target is not a regular file".into());
        }
        let source = meta_source.unwrap_or(&abs);
        let st = fs::metadata(source).map_err(|e| e.to_string())?;
        let directory = abs.parent().unwrap_or(Path::new("."));
        let name = abs
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let mut attempt = 0u64;
        let tmp_path = loop {
            let candidate = directory.join(format!(
                ".{name}.{}.{}.tmp",
                std::process::id(),
                attempt
            ));
            attempt += 1;
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&candidate)
            {
                Ok(mut file) => {
                    let write_res = (|| -> Result<(), String> {
                        file.write_all(data).map_err(|e| e.to_string())?;
                        file.flush().map_err(|e| e.to_string())?;
                        file.sync_all().map_err(|e| e.to_string())?;
                        let fd = file.as_raw_fd();
                        let _ = unsafe { libc::fchown(fd, st.uid(), st.gid()) };
                        let _ = unsafe { libc::fchmod(fd, (st.mode() & 0o7777) as libc::mode_t) };
                        Ok(())
                    })();
                    drop(file);
                    if let Err(err) = write_res {
                        let _ = fs::remove_file(&candidate);
                        return Err(err);
                    }
                    break candidate;
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.to_string()),
            }
        };
        if let Err(err) = fs::rename(&tmp_path, &abs) {
            let _ = fs::remove_file(&tmp_path);
            return Err(err.to_string());
        }
        fsync_dir(directory);
        Ok(())
    }

    #[cfg(not(unix))]
    {
        let _ = meta_source;
        use std::io::Write;
        let mut file = fs::OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(&abs)
            .map_err(|e| e.to_string())?;
        file.write_all(data).map_err(|e| e.to_string())?;
        file.flush().map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
        Ok(())
    }
}

pub fn validate_patch_params(bdata: &[u8], patches: &[(usize, &LiteralGate)]) -> Result<(), String> {
    for (off, gate) in patches {
        let orig = gate.orig;
        let fix = gate.fix;
        if fix.len() != orig.len() {
            return Err(format!(
                "Patch changes file size: orig={}, fix={}",
                orig.len(),
                fix.len()
            ));
        }
        if *off + orig.len() > bdata.len() {
            return Err(format!(
                "Patch offset out of bounds: offset={off}, patch_size={}, file_size={}",
                orig.len(),
                bdata.len()
            ));
        }
        if &bdata[*off..*off + orig.len()] != orig {
            return Err(format!("Original bytes mismatch at offset {off}"));
        }
    }
    Ok(())
}

pub fn apply_patches_to_data(
    bdata: &mut [u8],
    patches: &[(usize, &LiteralGate)],
) -> Result<(), String> {
    validate_patch_params(bdata, patches)?;
    for (off, gate) in patches {
        let end = *off + gate.orig.len();
        bdata[*off..end].copy_from_slice(gate.fix);
    }
    Ok(())
}
