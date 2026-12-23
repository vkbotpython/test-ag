use std::fs;
use std::path::Path;

// Оба литерала ровно по 10 байт — размер файла инвариантен.
pub const OLD: &[u8] = b"ineligible";
pub const NEW: &[u8] = b"inexigible";

#[derive(Clone, Copy, Debug)]
pub struct LiteralGate {
    pub orig: &'static [u8],
    pub fix: &'static [u8],
    pub desc: &'static str,
}

pub const GATE: LiteralGate = LiteralGate {
    orig: OLD,
    fix: NEW,
    desc: "ineligible -> inexigible (client gate)",
};

pub const ALL_GATES: &[LiteralGate] = &[GATE];

pub fn count_subslice(data: &[u8], needle: &[u8]) -> usize {
    if needle.is_empty() || data.len() < needle.len() {
        return 0;
    }
    let mut count = 0;
    let mut pos = 0;
    while pos + needle.len() <= data.len() {
        if let Some(rel) = find_subslice(&data[pos..], needle) {
            count += 1;
            pos += rel + needle.len();
        } else {
            break;
        }
    }
    count
}

pub fn offsets_of(data: &[u8], needle: &[u8]) -> Vec<usize> {
    let mut out = Vec::new();
    if needle.is_empty() || data.len() < needle.len() {
        return out;
    }
    let mut pos = 0;
    while pos + needle.len() <= data.len() {
        if let Some(rel) = find_subslice(&data[pos..], needle) {
            let idx = pos + rel;
            out.push(idx);
            pos = idx + needle.len();
        } else {
            break;
        }
    }
    out
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Заменяет все вхождения old на new в изменяемом буфере.
/// Длины обязаны совпадать (иначе смещения поплывут). Возвращает число замен.
pub fn replace_subslice(data: &mut [u8], old: &[u8], new: &[u8]) -> Result<usize, String> {
    if old.len() != new.len() {
        return Err("literal patch must preserve file size".into());
    }
    let offsets = offsets_of(data, old);
    for idx in &offsets {
        data[*idx..*idx + old.len()].copy_from_slice(new);
    }
    Ok(offsets.len())
}

/// "patched" | "unpatched" | "unknown" по счётчикам литералов.
pub fn status_of_data(data: &[u8]) -> &'static str {
    let n_old = count_subslice(data, OLD);
    let n_new = count_subslice(data, NEW);
    if n_new > 0 && n_old == 0 {
        "patched"
    } else if n_old > 0 {
        "unpatched"
    } else {
        "unknown"
    }
}

pub fn read_file_bytes(path: &Path) -> std::io::Result<Vec<u8>> {
    fs::read(path)
}

pub fn get_status(path: &Path) -> (&'static str, Option<LiteralGate>) {
    if !path.is_file() {
        return ("unknown", None);
    }
    match fs::read(path) {
        Ok(data) => {
            let state = status_of_data(&data);
            (state, if state != "unknown" { Some(GATE) } else { None })
        }
        Err(_) => ("unknown", None),
    }
}

pub fn is_already_patched(path: &Path) -> bool {
    get_status(path).0 == "patched"
}
