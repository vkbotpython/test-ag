use std::path::Path;
use std::sync::OnceLock;

use gpui::{ClipboardItem, Context, Div, FontWeight, div, prelude::*, px, rgb};
use regex::Regex;

use open_ag_patcher::flow_ext;
use open_ag_patcher::interaction::LogLevel;

use crate::gui::app::{AppView, LOG_ANIM_SECS, ease_out_cubic};
use crate::gui::i18n::Text;
use crate::gui::models::LogContent;
use crate::gui::ui::widgets::{ButtonKind, button};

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
                        button("clear-logs", clear_label, th, ButtonKind::Neutral).on_click(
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
                                .gap_2()
                                .min_w_0()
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
                            for (row_idx, (k, v)) in report.rows.iter().enumerate() {
                                let key_text = self.lang.localize_report(k);
                                let value_text = self.lang.localize_report(v);
                                let is_path_row = k == "Path"
                                    || k == "Путь"
                                    || (!value_text.is_empty()
                                        && Path::new(&value_text).is_absolute());
                                if is_path_row {
                                    let path_value = value_text.clone();
                                    let open_label =
                                        self.bi("Открыть путь", "Open path").to_string();
                                    let copy_label =
                                        self.bi("Скопировать путь", "Copy path").to_string();
                                    let open_path = path_value.clone();
                                    let copy_path = path_value.clone();
                                    col = col.child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .min_w_0()
                                            .w_full()
                                            .px_2()
                                            .py_1()
                                            .rounded_md()
                                            .bg(rgb(th.panel_2))
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(rgb(th.muted))
                                                    .child(key_text),
                                            )
                                            .child(
                                                div()
                                                    .w_full()
                                                    .min_w_0()
                                                    .text_xs()
                                                    .text_color(rgb(th.blue))
                                                    .overflow_hidden()
                                                    .whitespace_nowrap()
                                                    .text_ellipsis_start()
                                                    .child(path_value),
                                            )
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_row()
                                                    .items_center()
                                                    .gap_2()
                                                    .child(
                                                        div()
                                                            .id(format!("report-open-path-{row_idx}"))
                                                            .px_2()
                                                            .py_1()
                                                            .rounded_md()
                                                            .border_1()
                                                            .border_color(rgb(th.border))
                                                            .bg(rgb(th.dark_btn))
                                                            .text_xs()
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .text_color(rgb(th.text))
                                                            .cursor_pointer()
                                                            .hover(|style| style.opacity(0.85))
                                                            .child(open_label)
                                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                                if let Err(e) = flow_ext::open_folder(
                                                                    Path::new(&open_path),
                                                                ) {
                                                                    this.push_log_raw(
                                                                        LogLevel::Warn,
                                                                        &format!(
                                                                            "{}: {e}",
                                                                            this.bi(
                                                                                "Не удалось открыть путь",
                                                                                "Could not open path"
                                                                            )
                                                                        ),
                                                                        cx,
                                                                    );
                                                                }
                                                                cx.notify();
                                                            })),
                                                    )
                                                    .child(
                                                        div()
                                                            .id(format!("report-copy-path-{row_idx}"))
                                                            .px_2()
                                                            .py_1()
                                                            .rounded_md()
                                                            .border_1()
                                                            .border_color(rgb(th.border))
                                                            .bg(rgb(th.dark_btn))
                                                            .text_xs()
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .text_color(rgb(th.text))
                                                            .cursor_pointer()
                                                            .hover(|style| style.opacity(0.85))
                                                            .child(copy_label)
                                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                                cx.write_to_clipboard(
                                                                    ClipboardItem::new_string(
                                                                        copy_path.clone(),
                                                                    ),
                                                                );
                                                                this.push_log_raw(
                                                                    LogLevel::Ok,
                                                                    this.bi(
                                                                        "Путь скопирован в буфер обмена",
                                                                        "Path copied to clipboard",
                                                                    ),
                                                                    cx,
                                                                );
                                                                cx.notify();
                                                            })),
                                                    ),
                                            ),
                                    );
                                } else {
                                    col = col.child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .min_w_0()
                                            .w_full()
                                            .text_xs()
                                            .child(
                                                div()
                                                    .text_color(rgb(th.muted))
                                                    .child(key_text),
                                            )
                                            .child(
                                                div()
                                                    .text_color(rgb(th.blue))
                                                    .min_w_0()
                                                    .w_full()
                                                    .child(value_text),
                                            ),
                                    );
                                }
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
                            .min_w_0()
                            .w_full()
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
                                        .min_w_0()
                                        .w_full()
                                        .whitespace_normal()
                                        .relative()
                                        .top(px(shift))
                                        .opacity(opacity)
                                        .child(line);
                                }
                                // Строка содержит URL: рендерим сегменты отдельными
                                // блоками на всю ширину панели, чтобы длинный текст
                                // переносился и не уезжал за границу окна.
                                let mut row = div()
                                    .text_xs()
                                    .flex()
                                    .flex_col()
                                    .w_full()
                                    .min_w_0()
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
                                                .w_full()
                                                .min_w_0()
                                                .overflow_hidden()
                                                .text_ellipsis_start()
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
                                        row = row.child(
                                            div()
                                                .w_full()
                                                .min_w_0()
                                                .whitespace_normal()
                                                .child(segment.to_string()),
                                        );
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
