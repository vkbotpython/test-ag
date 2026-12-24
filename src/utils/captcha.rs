use rand::RngExt;

use crate::interaction::{Interaction, LogKey};

pub fn generate_math_captcha() -> (String, String) {
    let mut rng = rand::rng();
    let a = rng.random_range(10..=99);
    let b = rng.random_range(10..=99);
    (format!("{a} + {b} = ?"), (a + b).to_string())
}

pub fn confirm_with_captcha(ui: &dyn Interaction, message: &str) -> bool {
    ui.warn_key(LogKey::CaptchaWarningAlreadyPatched, vec![]);
    ui.warn_key(LogKey::CaptchaRepatchUnnecessary, vec![]);
    ui.warn_key(LogKey::CaptchaSolveToProceed, vec![]);
    ui.hint_key(LogKey::CaptchaLeaveEmptyHint, vec![]);
    ui.confirm_with_captcha(message)
}
