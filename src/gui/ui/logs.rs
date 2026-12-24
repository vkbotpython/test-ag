use std::sync::OnceLock;

use gpui::{Context, Div, FontWeight, div, prelude::*, px, rgb};
use regex::Regex;

use open_ag_patcher::interaction::LogLevel;

use crate::gui::app::{AppView, LOG_ANIM_SECS, ease_out_cubic};
use crate::gui::i18n::Lang;
use crate::gui::ui::widgets::button;

/// Разбивает строку лога на сегменты: (фрагмент, является_ссылкой).
/// Фрагментами-ссылками считаются URL, начинающиеся с http:// или https://.
fn log_line_segments(line: &str) -> Vec<(String, bool)> {
    static URL_RE: OnceLock<Regex> = OnceLock::new();
    let re = URL_RE
        .get_or_init(|| Regex::new(r"https?://[^\s]+").expect("valid URL regex"));
    let mut segments = Vec::new();
    let mut last = 0;
    for cap in re.find_iter(line) {
        if cap.start() > last {
            segments.push((line[last..cap.start()].to_string(), false));
        }
        segments.push((cap.as_str().to_string(), true));
        last = cap.end();
    }
    if last < line.len() {
        segments.push((line[last..].to_string(), false));
    }
    segments
}

impl AppView {
    pub(crate) fn render_logs_panel(&self, cx: &mut Context<Self>) -> Div {
        let th = self.theme();
        let clear_label = self.tr("Clear", "Очистить");
        let reduce_motion = cx.reduce_motion();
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
                            .children(self.logs.iter().enumerate().map(|(idx, entry)| {
                                // Анимация появления новой записи: плавное
                                // проявление с выездом сверху вниз.
                                let t = entry.born_at.elapsed().as_secs_f32() / LOG_ANIM_SECS;
                                let (opacity, shift) = if !reduce_motion && t < 1.0 {
                                    let eased = ease_out_cubic(t);
                                    (eased, (1.0 - eased) * 6.0)
                                } else {
                                    (1.0, 0.0)
                                };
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
                                let line = format!("{prefix} {}", entry.text);
                                let segments = log_line_segments(&line);
                                if !segments.iter().any(|(_, is_link)| *is_link) {
                                    return div()
                                        .text_xs()
                                        .text_color(rgb(color))
                                        .relative()
                                        .top(px(shift))
                                        .opacity(opacity)
                                        .child(line);
                                }
                                // Строка содержит URL: рендерим её сегментами,
                                // чтобы ссылки были кликабельны прямо в логах.
                                let mut row = div()
                                    .text_xs()
                                    .flex()
                                    .flex_row()
                                    .flex_wrap()
                                    .gap_1()
                                    .text_color(rgb(color))
                                    .relative()
                                    .top(px(shift))
                                    .opacity(opacity);
                                for (seg_idx, (segment, is_link)) in
                                    segments.iter().enumerate()
                                {
                                    let segment = segment.trim();
                                    if segment.is_empty() {
                                        continue;
                                    }
                                    if *is_link {
                                        let url = segment.to_string();
                                        let id = format!("log-link-{idx}-{seg_idx}");
                                        row = row.child(
                                            div()
                                                .id(id)
                                                .underline()
                                                .text_color(rgb(th.blue))
                                                .cursor_pointer()
                                                .hover(|style| style.opacity(0.8))
                                                .child(url.clone())
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    if open::that(url.as_str()).is_ok() {
                                                        this.push_log(
                                                            LogLevel::Ok,
                                                            &format!("Opening: {url}"),
                                                            cx,
                                                        );
                                                    } else {
                                                        this.push_log(
                                                            LogLevel::Error,
                                                            &format!("Could not open link: {url}"),
                                                            cx,
                                                        );
                                                    }
                                                    cx.notify();
                                                })),
                                        );
                                    } else {
                                        row = row.child(div().child(segment.to_string()));
                                    }
                                }
                                row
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
