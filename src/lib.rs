pub mod agy;
pub mod constants;
pub mod flow_ext;
pub mod ide;
pub mod interaction;
pub mod log_text;
pub mod manager;
pub mod net;
pub mod utils;
pub mod vscode;

/// Сравнение версий в стиле packaging.version.Version (числовые компоненты).
pub fn compare_versions(a: &str, b: &str) -> std::cmp::Ordering {
    fn parse(v: &str) -> Vec<u64> {
        let v = v.trim().trim_start_matches(['v', 'V']);
        let mut out = Vec::new();
        for part in v.split('.') {
            let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
            if digits.is_empty() {
                break;
            }
            out.push(digits.parse().unwrap_or(0));
        }
        while out.len() < 3 {
            out.push(0);
        }
        out
    }
    parse(a).cmp(&parse(b))
}

pub fn version_gte(a: &str, b: &str) -> bool {
    compare_versions(a, b) != std::cmp::Ordering::Less
}

pub fn is_valid_version(v: &str) -> bool {
    let v = v.trim().trim_start_matches(['v', 'V']);
    !v.is_empty() && v.chars().next().is_some_and(|c| c.is_ascii_digit())
}
