#![cfg_attr(target_family = "wasm", no_main)]

mod cli;
mod cli_ui;
mod gui;

use std::panic::{self, AssertUnwindSafe};

use gpui::{App, Bounds, WindowBounds, WindowOptions, point, prelude::*, px, size};
use gpui_platform::application;

use open_ag_patcher::constants::VERSION;

use crate::gui::app::AppView;
use crate::gui::i18n::Lang;
use crate::gui::settings::load_settings;

#[cfg(not(any(windows, unix)))]
fn is_admin_platform() -> bool {
    true
}

#[cfg(windows)]
fn console_is_owned() -> bool {
    use windows_sys::Win32::System::Console::GetConsoleProcessList;
    unsafe {
        let mut pids = [0u32; 2];
        GetConsoleProcessList(pids.as_mut_ptr(), pids.len() as u32) <= 1
    }
}

#[cfg(not(windows))]
fn console_is_owned() -> bool {
    false
}

#[cfg(windows)]
fn hide_console_if_owned() {
    use windows_sys::Win32::System::Console::GetConsoleWindow;
    use windows_sys::Win32::UI::WindowsAndMessaging::{SW_HIDE, ShowWindow};
    if !console_is_owned() {
        return;
    }
    unsafe {
        let hwnd = GetConsoleWindow();
        if !hwnd.is_null() {
            ShowWindow(hwnd, SW_HIDE);
        }
    }
}

#[cfg(not(windows))]
fn hide_console_if_owned() {}

#[cfg(windows)]
fn show_console_if_owned() {
    use windows_sys::Win32::System::Console::GetConsoleWindow;
    use windows_sys::Win32::UI::WindowsAndMessaging::{SW_SHOW, ShowWindow};
    if !console_is_owned() {
        return;
    }
    unsafe {
        let hwnd = GetConsoleWindow();
        if !hwnd.is_null() {
            ShowWindow(hwnd, SW_SHOW);
        }
    }
}

#[cfg(not(windows))]
fn show_console_if_owned() {}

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

fn main() -> std::process::ExitCode {
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    let parsed = cli::parse_args(&raw_args);

    if parsed.is_gui() && parsed.error.is_none() {
        // На Windows автоматически запрашиваем повышение прав (UAC) только для GUI.
        #[cfg(windows)]
        {
            use std::process::ExitCode;
            if std::env::var("SKIP_ELEVATION").ok().as_deref() != Some("1")
                && !open_ag_patcher::utils::admin::is_admin()
            {
                if open_ag_patcher::utils::admin::run_as_admin() {
                    return ExitCode::SUCCESS;
                }
                eprintln!("[!] Could not elevate privileges. The patcher may fail to modify files.");
            }
        }

        hide_console_if_owned();
        match launch_gui(parsed.gui_initial_arg(), parsed.gui_lang()) {
            Ok(()) => return std::process::ExitCode::SUCCESS,
            Err(err) => {
                show_console_if_owned();
                eprintln!(
                    "{}: {err}",
                    if parsed.lang == Lang::Ru {
                        "GUI недоступен, переход в консольное меню"
                    } else {
                        "GUI unavailable, falling back to CLI menu"
                    }
                );
                return cli::run_menu(&parsed);
            }
        }
    }

    cli::run_parsed(&parsed)
}
