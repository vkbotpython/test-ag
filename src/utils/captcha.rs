use rand::RngExt;

use crate::interaction::Interaction;

pub fn generate_math_captcha() -> (String, String) {
    let mut rng = rand::rng();
    let a = rng.random_range(10..=99);
    let b = rng.random_range(10..=99);
    (format!("{a} + {b} = ?"), (a + b).to_string())
}

pub fn confirm_with_captcha(ui: &dyn Interaction, message: &str) -> bool {
    ui.warn("Warning: this file appears to be already patched.");
    ui.warn("Re-patching is most likely unnecessary and may cause issues.");
    ui.warn("If you are sure, solve the CAPTCHA below to proceed.");
    ui.hint("Leave the answer empty to return to the main menu.");
    ui.confirm_with_captcha(message)
}
