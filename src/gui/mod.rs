// Модули GUI на GPUI собираются только с фичей `gui` (по умолчанию включена).
// В CLI-only сборке (Termux/Android, `--no-default-features`) остаются
// `constants`, `i18n`, `settings` и `theme` — они не зависят от GPUI и
// нужны консольному интерфейсу (`cli.rs`, `cli_ui.rs`).
#[cfg(feature = "gui")]
pub mod app;
pub mod constants;
pub mod i18n;
#[cfg(feature = "gui")]
pub mod icons;
#[cfg(feature = "gui")]
pub mod models;
pub mod settings;
pub mod theme;
#[cfg(feature = "gui")]
pub mod ui;
