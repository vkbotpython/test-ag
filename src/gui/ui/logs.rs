use std::sync::OnceLock;

use gpui::{Context, Div, FontWeight, div, prelude::*, px, rgb};
use regex::Regex;

use open_ag_patcher::interaction::LogLevel;

use crate::gui::app::{AppView, LOG_ANIM_SECS, ease_out_cubic};
use crate::gui::i18n::Text;
use crate::gui::models::LogContent;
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
        let clear_label = self.tr(Text::Clear);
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
                            .child(self.tr(Text::Output)),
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
                                        .child(self.lang.localize_report(&report.title)),
                                );
                            for (k, v) in &report.rows {
                                col = col.child(
                                    div()
                                        .flex()
                                        .justify_between()
                                        .gap_3()
                                        .text_xs()
                                        .child(
                                            div()
                                                .text_color(rgb(th.muted))
                                                .child(self.lang.localize_report(k)),
                                        )
                                        .child(
                                            div()
                                                .text_color(rgb(th.blue))
                                                .child(self.lang.localize_report(v)),
                                        ),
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
                                let text = match &entry.content {
                                    LogContent::Key(key, args) => {
                                        self.lang.log_line(entry.level, *key, args)
                                    }
                                    LogContent::Text(text) => self.lang.t(*text).to_string(),
                                    LogContent::TextArg(text, arg) => self.lang.fmt(*text, arg),
                                    LogContent::Raw(raw) => raw.clone(),
                                };
                                let line = format!("{prefix} {text}");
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
                                                        this.push_log_key(
                                                            LogLevel::Ok,
                                                            open_ag_patcher::log_text::LogKey::OpeningLink,
                                                            vec![url.clone()],
                                                            cx,
                                                        );
                                                    } else {
                                                        this.push_log_key(
                                                            LogLevel::Error,
                                                            open_ag_patcher::log_text::LogKey::CouldNotOpenLink,
                                                            vec![url.clone()],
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
                    .child(self.tr(Text::FooterNote)),
            )
            .child(
                div().text_xs().text_color(rgb(th.muted)).child(
                    self.lang
                        .fmt(Text::Session, self.started_at.elapsed().as_secs()),
                ),
            );

        footer
    }
}
