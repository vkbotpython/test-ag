#![cfg_attr(target_family = "wasm", no_main)]
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod cli;
mod cli_ui;
mod gui;

// GPUI-окно собирается только с фичей `gui` (включена по умолчанию).
// В CLI-only сборке (Termux/Android, `--no-default-features`) GUI отсутствует,
// и запуск сразу открывает консольное меню.
#[cfg(feature = "gui")]
use std::panic::{self, AssertUnwindSafe};

#[cfg(feature = "gui")]
use gpui::{App, Bounds, WindowBounds, WindowOptions, point, prelude::*, px, size};
#[cfg(feature = "gui")]
use gpui_platform::application;

#[cfg(feature = "gui")]
use open_ag_patcher::constants::VERSION;

#[cfg(feature = "gui")]
use crate::gui::app::AppView;
#[cfg(feature = "gui")]
use crate::gui::i18n::Lang;
#[cfg(feature = "gui")]
use crate::gui::settings::load_settings;

#[cfg(feature = "gui")]
fn gui_unavailable_reason() -> Option<String> {
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let has_display = std::env::var_os("DISPLAY")
            .filter(|v| !v.is_empty())
            .is_some();
        let has_wayland = std::env::var_os("WAYLAND_DISPLAY")
            .filter(|v| !v.is_empty())
            .is_some();
        if !has_display && !has_wayland {
            return Some("no DISPLAY/WAYLAND_DISPLAY (headless session)".into());
        }
    }
    None
}

#[cfg(feature = "gui")]
fn launch_gui(initial_arg: Option<String>, lang_override: Option<Lang>) -> Result<(), String> {
    if let Some(reason) = gui_unavailable_reason() {
        return Err(reason);
    }

    let saved_window = load_settings().window;

    let previous_hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let run_result = panic::catch_unwind(AssertUnwindSafe(|| {
        application().run(move |cx: &mut App| {
            let bounds = match saved_window {
                Some([x, y, w, h]) => Bounds {
                    origin: point(px(x), px(y)),
                    size: size(px(w), px(h)),
                },
                None => Bounds::centered(None, size(px(1660.), px(1200.)), cx),
            };
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(gpui::TitlebarOptions {
                        title: Some(format!("Open AG Patcher v{VERSION}").into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                move |window, cx| {
                    let arg = initial_arg.clone();
                    cx.new(|cx| AppView::new(window, cx, arg, lang_override))
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
    }));
    panic::set_hook(previous_hook);

    if run_result.is_err() {
        return Err("GUI failed to initialize (OpenGL/driver)".into());
    }
    Ok(())
}

/// Пробует открыть GUI; `Some(code)` — приложение уже отработало (окно или
/// консольный фолбэк), `None` — нужно идти в обычный CLI-разбор команд.
#[cfg(feature = "gui")]
fn try_launch_gui(parsed: &cli::ParsedArgs) -> Option<std::process::ExitCode> {
    if !parsed.is_gui() || parsed.error.is_some() {
        return None;
    }

    // На Windows автоматически запрашиваем повышение прав (UAC) только для GUI.
    #[cfg(windows)]
    {
        use std::process::ExitCode;
        if std::env::var("SKIP_ELEVATION").ok().as_deref() != Some("1")
            && !open_ag_patcher::utils::admin::is_admin()
        {
            if open_ag_patcher::utils::admin::run_as_admin() {
                return Some(ExitCode::SUCCESS);
            }
            eprintln!("[!] Could not elevate privileges. The patcher may fail to modify files.");
        }
    }

    match launch_gui(parsed.gui_initial_arg(), parsed.gui_lang()) {
        Ok(()) => Some(std::process::ExitCode::SUCCESS),
        Err(err) => {
            cli_ui::setup_console();
            eprintln!(
                "{}: {err}",
                if parsed.lang == Lang::Ru {
                    "GUI недоступен, переход в консольное меню"
                } else {
                    "GUI unavailable, falling back to CLI menu"
                }
            );
            Some(cli::run_menu(parsed))
        }
    }
}

fn main() -> std::process::ExitCode {
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    let parsed = cli::parse_args(&raw_args);

    #[cfg(feature = "gui")]
    if let Some(code) = try_launch_gui(&parsed) {
        return code;
    }

    // В CLI-only сборке (Termux/Android) GUI нет — сразу консольное меню.
    #[cfg(not(feature = "gui"))]
    if parsed.is_gui() && parsed.error.is_none() {
        // Бинарник собран с `windows_subsystem = "windows"`, поэтому до
        // инициализации консоли на Windows её может не быть — без этого
        // вызова сообщение потерялось бы в headless-сборках Windows.
        cli_ui::setup_console();
        eprintln!(
            "{}",
            cli_ui::t(
                parsed.lang,
                "GUI недоступен в этой сборке (CLI-only), открываю консольное меню",
                "GUI is not available in this build (CLI-only), opening the console menu"
            )
        );
    }

    cli::run_parsed(&parsed)
}
