#![cfg_attr(target_family = "wasm", no_main)]
// Собранный Windows-бинарник — GUI-приложение без консольного окна CMD.
#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

mod gui;

use gpui::{App, Bounds, WindowBounds, WindowOptions, point, prelude::*, px, size};
use gpui_platform::application;

use open_ag_patcher::constants::VERSION;

use crate::gui::app::AppView;
use crate::gui::settings::load_settings;

#[cfg(not(any(windows, unix)))]
fn is_admin_platform() -> bool {
    true
}

fn main() {
    let initial_arg = std::env::args()
        .skip(1)
        .filter(|a| a != "--rollback" && a != "-r")
        .collect::<Vec<_>>()
        .join(" ");
    let initial_arg = if initial_arg.trim().is_empty() {
        None
    } else {
        Some(initial_arg.trim().to_string())
    };

    // На Windows автоматически запрашиваем повышение прав (UAC).
    #[cfg(windows)]
    {
        if std::env::var("SKIP_ELEVATION").ok().as_deref() != Some("1")
            && !open_ag_patcher::utils::admin::is_admin()
        {
            if open_ag_patcher::utils::admin::run_as_admin() {
                return;
            }
            eprintln!("[!] Could not elevate privileges. The patcher may fail to modify files.");
        }
    }

    // Сохранённая геометрия окна: если пользователь менял размер/положение,
    // восстанавливаем его; иначе — по центру экрана.
    let saved_window = load_settings().window;

    application().run(move |cx: &mut App| {
        let bounds = match saved_window {
            Some([x, y, w, h]) => Bounds {
                origin: point(px(x), px(y)),
                size: size(px(w), px(h)),
            },
            None => Bounds::centered(None, size(px(1655.), px(1167.)), cx),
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
                cx.new(|cx| AppView::new(window, cx, arg))
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
