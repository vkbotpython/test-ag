use gpui::{Context, Div, FontWeight, div, prelude::*, px, rgb};

use open_ag_patcher::interaction::LogLevel;

use crate::gui::app::AppView;
use crate::gui::i18n::Lang;
use crate::gui::ui::widgets::button;

impl AppView {
    pub(crate) fn render_logs_panel(&self, cx: &mut Context<Self>) -> Div {
        let th = self.theme();
        let clear_label = self.tr("Clear", "Очистить");
        let logs_panel = div()
            .flex()
            .flex_col()
            .gap_2()
            .w(px(430.))
            .flex_none()
            .h_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(th.muted))
                            .child(self.tr("OUTPUT", "ВЫВОД")),
                    )
                    .child(
                        button("clear-logs", clear_label, th.dark_btn, th.text).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.logs.clear();
                                cx.notify();
                            }),
                        ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .flex_1()
                    .min_h_0()
                    .child(div().id("report-panel").when(self.report.is_some(), |el| {
                        if let Some(report) = &self.report {
                            let mut col = div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .p_3()
                                .rounded_lg()
                                .border_1()
                                .border_color(rgb(if report.success { th.green } else { th.red }))
                                .bg(rgb(th.panel))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(if report.success {
                                            th.green
                                        } else {
                                            th.red
                                        }))
                                        .child(report.title.clone()),
                                );
                            for (k, v) in &report.rows {
                                col = col.child(
                                    div()
                                        .flex()
                                        .justify_between()
                                        .gap_3()
                                        .text_xs()
                                        .child(div().text_color(rgb(th.muted)).child(k.clone()))
                                        .child(div().text_color(rgb(th.blue)).child(v.clone())),
                                );
                            }
                            el.child(col)
                        } else {
                            el
                        }
                    }))
                    .child(
                        div()
                            .id("logs")
                            .flex()
                            .flex_col()
                            .gap_1()
                            .flex_1()
                            .min_h_0()
                            .overflow_scroll()
                            .p_3()
                            .rounded_lg()
                            .border_1()
                            .border_color(rgb(th.border))
                            .bg(rgb(th.panel))
                            .children(self.logs.iter().map(|entry| {
                                let color = match entry.level {
                                    LogLevel::Info => th.blue,
                                    LogLevel::Hint => th.muted,
                                    LogLevel::Ok => th.green,
                                    LogLevel::Warn => th.yellow,
                                    LogLevel::Error => th.red,
                                    LogLevel::Cancel => th.muted,
                                };
                                let prefix = match entry.level {
                                    LogLevel::Info => "[*]",
                                    LogLevel::Hint => "[i]",
                                    LogLevel::Ok => "[+]",
                                    LogLevel::Warn | LogLevel::Error => "[!]",
                                    LogLevel::Cancel => "[x]",
                                };
                                div()
                                    .text_xs()
                                    .text_color(rgb(color))
                                    .child(format!("{prefix} {}", entry.text))
                            })),
                    ),
            );

        logs_panel
    }

    pub(crate) fn render_footer(&self) -> Div {
        let th = self.theme();
        let footer = div()
            .flex()
            .items_center()
            .justify_between()
            .px_6()
            .py_2()
            .border_t_1()
            .border_color(rgb(th.border))
            .bg(rgb(th.panel))
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(th.muted))
                    .child(self.tr(
                        "Patches are reversible — use Restore any time. Backups: .bak / .agybak / .vscodebak",
                        "Патчи обратимы — используйте «Восстановить» в любой момент. Резервные копии: .bak / .agybak / .vscodebak",
                    )),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(th.muted))
                    .child(match self.lang {
                        Lang::En => format!(
                            "Session: {}s",
                            self.started_at.elapsed().as_secs()
                        ),
                        Lang::Ru => format!(
                            "Сессия: {}с",
                            self.started_at.elapsed().as_secs()
                        ),
                    }),
            );

        footer
    }
}
