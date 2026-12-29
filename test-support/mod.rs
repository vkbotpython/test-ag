#![allow(dead_code)]

use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use flate2::read::GzDecoder;
use sha2::{Digest, Sha256};

pub const UA: &str = "open-antigravity-patcher-compat-test";

pub fn skip(reason: &str) {
    eprintln!("[SKIP] {reason}");
}

#[allow(deprecated)]
pub fn http_agent(timeout_secs: u64) -> ureq::Agent {
    // Как и в приложении, явно выбираем TLS-провайдер для rustls-no-provider.
    let _ = rustls::crypto::ring::default_provider().install_default();
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(timeout_secs)))
        .build()
        .into()
}

pub fn http_get_string(url: &str, timeout_secs: u64) -> Result<String, String> {
    let agent = http_agent(timeout_secs);
    let mut resp = agent
        .get(url)
        .header("User-Agent", UA)
        .call()
        .map_err(|e| e.to_string())?;
    resp.body_mut().read_to_string().map_err(|e| e.to_string())
}

pub fn http_get_bytes(url: &str, timeout_secs: u64, headers: &[(&str, &str)]) -> Result<Vec<u8>, String> {
    let agent = http_agent(timeout_secs);
    let mut req = agent.get(url).header("User-Agent", UA);
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let mut resp = req.call().map_err(|e| e.to_string())?;
    resp.body_mut().read_to_vec().map_err(|e| e.to_string())
}

pub fn http_json(url: &str, timeout_secs: u64, headers: &[(&str, &str)]) -> Result<serde_json::Value, String> {
    let bytes = http_get_bytes(url, timeout_secs, headers)?;
    serde_json::from_slice(&bytes).map_err(|e| e.to_string())
}

pub fn download_to_file(
    url: &str,
    dest: &Path,
    expected_size: Option<u64>,
    attempts: usize,
) -> Result<(), String> {
    let mut last_err = String::new();
    for _ in 0..attempts {
        let result = (|| -> Result<(), String> {
            let agent = http_agent(300);
            let mut resp = agent
                .get(url)
                .header("User-Agent", UA)
                .call()
                .map_err(|e| e.to_string())?;
            let mut file = fs::File::create(dest).map_err(|e| e.to_string())?;
            std::io::copy(&mut resp.body_mut().as_reader(), &mut file)
                .map_err(|e| e.to_string())?;
            file.flush().map_err(|e| e.to_string())?;
            drop(file);
            if let Some(expected) = expected_size {
                let got = fs::metadata(dest).map(|m| m.len()).unwrap_or(0);
                if got != expected {
                    return Err(format!("size mismatch: got {got}, expected {expected}"));
                }
            }
            Ok(())
        })();
        if result.is_ok() {
            return Ok(());
        }
        last_err = result.unwrap_err();
        let _ = fs::remove_file(dest);
    }
    Err(last_err)
}

fn hex_bytes<T>(bytes: impl IntoIterator<Item = T>) -> String
where
    T: std::fmt::LowerHex,
{
    bytes.into_iter().map(|b| format!("{b:02x}")).collect()
}

pub fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

pub fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

pub fn cache_path(workdir: &Path, url: &str, token_re: &str, fallback: &str) -> String {
    let path = url.split('?').next().unwrap_or(url);
    let decoded = percent_decode(path);
    let name = decoded
        .rsplit('/')
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback)
        .to_string();
    let token = regex_capture(token_re, url).unwrap_or_else(|| {
        let mut h = Sha256::new();
        h.update(url.as_bytes());
        hex_bytes(h.finalize().iter())[..12].to_string()
    });
    let mut h = Sha256::new();
    h.update(url.as_bytes());
    let url_hash = hex_bytes(h.finalize().iter())[..12].to_string();
    workdir
        .join(format!("{}-{}-{}", token.replace('/', "_"), url_hash, name))
        .to_string_lossy()
        .to_string()
}

fn regex_capture(pattern: &str, text: &str) -> Option<String> {
    let re = regex::Regex::new(pattern).ok()?;
    let caps = re.captures(text)?;
    caps.get(1).map(|m| m.as_str().to_string())
}

pub fn temp_dir(prefix: &str) -> PathBuf {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("{prefix}-{}-{stamp}", std::process::id()));
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn safe_extract_tar_gz(archive: &Path, dest: &Path) -> Result<(), String> {
    let file = fs::File::open(archive).map_err(|e| e.to_string())?;
    let decoder = GzDecoder::new(file);
    let mut tar = tar::Archive::new(decoder);
    fs::create_dir_all(dest).map_err(|e| e.to_string())?;
    for entry in tar.entries().map_err(|e| e.to_string())? {
        let mut entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path().map_err(|e| e.to_string())?.to_path_buf();
        if path.is_absolute() || path.components().any(|c| c.as_os_str() == "..") {
            return Err(format!("unsafe path in archive: {path:?}"));
        }
        entry.unpack_in(dest).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn safe_extract_zip(archive: &Path, dest: &Path) -> Result<(), String> {
    let bytes = fs::read(archive).map_err(|e| e.to_string())?;
    safe_extract_zip_bytes(&bytes, dest)
}

pub fn safe_extract_zip_bytes(bytes: &[u8], dest: &Path) -> Result<(), String> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    fs::create_dir_all(dest).map_err(|e| e.to_string())?;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        let enclosed = match entry.enclosed_name() {
            Some(p) => p.to_path_buf(),
            None => {
                let name = entry.name().map_err(|e| e.to_string())?;
                return Err(format!("unsafe path in zip: {name}"));
            }
        };
        let out_path = dest.join(enclosed);
        if entry.is_dir() {
            fs::create_dir_all(&out_path).map_err(|e| e.to_string())?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let mut out = fs::File::create(&out_path).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub fn find_files_recursive(root: &Path, names: &[&str]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            if ft.is_dir() {
                stack.push(path);
            } else if ft.is_file() {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    if names.contains(&name) {
                        out.push(path);
                    }
                }
            }
        }
    }
    out.sort();
    out
}

pub fn node_available() -> bool {
    which::which("node").is_ok()
}

pub fn check_js_syntax(content: &str) -> Result<(), String> {
    let path = std::env::temp_dir().join(format!(
        "patched-check-{}-{}.js",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    fs::write(&path, content).map_err(|e| e.to_string())?;
    let output = std::process::Command::new("node")
        .arg("--check")
        .arg(&path)
        .output()
        .map_err(|e| e.to_string())?;
    let _ = fs::remove_file(&path);
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).chars().take(1000).collect())
    }
}
