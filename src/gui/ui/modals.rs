use std::time::Duration;

use gpui::{
    Animation, AnimationExt, BoxShadow, Context, Div, FontWeight, SharedString, Stateful, div,
    prelude::*, px, rgb, rgba, svg,
};

use crate::gui::app::AppView;
use crate::gui::icons;
use crate::gui::models::{Modal, PathKind};
use crate::gui::theme::Theme;
use crate::gui::ui::widgets::button;

fn modal_shadow(th: Theme) -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(24.), rgba(th.shadow).into())
            .blur_radius(px(64.))
            .spread_radius(px(-12.)),
    ]
}

fn key_hint(key: &'static str, label: &'static str, th: Theme) -> Div {
    div()
        .flex()
        .items_center()
        .gap_1()
        .child(
            div()
                .px(px(6.))
                .py(px(2.))
                .rounded_md()
                .border_1()
                .border_color(rgb(th.border))
                .bg(rgb(th.panel))
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(th.muted))
                .child(key),
        )
        .child(div().text_xs().text_color(rgb(th.muted)).child(label))
}

fn path_tab_id(kind: PathKind) -> &'static str {
    match kind {
        PathKind::Ide => "kind-ide",
        PathKind::Manager => "kind-mgr",
        PathKind::Agy => "kind-agy",
        PathKind::VscodeJs => "kind-vsjs",
        PathKind::VscodeAgy => "kind-vsagy",
    }
}

impl AppView {
    pub(crate) fn render_modal(&self, cx: &mut Context<Self>) -> Option<Div> {
        let modal = self.modal.as_ref()?;
        let th = self.theme();
        let card = match modal {
            Modal::Confirm { question, reply } => {
                let reply_yes = reply.clone();
                let reply_no = reply.clone();
                let title = self.tr("Confirmation", "Подтверждение");
                let no_label = self.tr("No", "Нет");
                let yes_label = self.tr("Yes", "Да");
                let question_text = self.lang.tr_worker(question).into_owned();

                let header = div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(46.))
                            .h(px(46.))
                            .rounded_xl()
                            .flex_none()
                            .border_1()
                            .border_color(rgb(th.border))
                            .bg(rgb(th.blue_soft))
                            .child(
                                svg()
                                    .data(icons::QUESTION)
                                    .w(px(24.))
                                    .h(px(24.))
                                    .text_color(rgb(th.blue)),
                            ),
                    )
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(th.text))
                            .child(title),
                    );

                let question_card = div()
                    .mt_5()
                    .px_4()
                    .py_3()
                    .rounded_xl()
                    .border_1()
                    .border_color(rgb(th.border))
                    .bg(rgb(th.panel))
                    .text_sm()
                    .text_color(rgb(th.text))
                    .child(question_text);

                let footer = div()
                    .mt_5()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap_2()
                    .child(
                        div()
                            .id("modal-no")
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_4()
                            .py_2()
                            .rounded_lg()
                            .border_1()
                            .border_color(rgb(th.border))
                            .bg(rgb(th.dark_btn))
                            .cursor_pointer()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(th.text))
                            .hover(|style| style.bg(rgb(th.hover_bg)))
                            .child(div().text_lg().text_color(rgb(th.muted)).child("×"))
                            .child(no_label)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let _ = reply_no.send_blocking(false);
                                this.close_modal(cx);
                            })),
                    )
                    .child(
                        div()
                            .id("modal-yes")
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_4()
                            .py_2()
                            .rounded_lg()
                            .bg(rgb(th.green))
                            .cursor_pointer()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(th.on_accent))
                            .hover(|style| style.opacity(0.9))
                            .child(
                                svg()
                                    .data(icons::CHECK)
                                    .w(px(15.))
                                    .h(px(15.))
                                    .text_color(rgb(th.on_accent)),
                            )
                            .child(yes_label)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let _ = reply_yes.send_blocking(true);
                                this.close_modal(cx);
                            })),
                    );

                div()
                    .flex()
                    .flex_col()
                    .p_6()
                    .w(px(480.))
                    .rounded_2xl()
                    .border_1()
                    .border_color(rgb(th.border))
                    .bg(rgb(th.panel_2))
                    .shadow(modal_shadow(th))
                    .child(header)
                    .child(question_card)
                    .child(footer)
            }
            Modal::Captcha {
                message,
                question,
                answer,
                error,
                ..
            } => div()
                .flex()
                .flex_col()
                .gap_3()
                .p_6()
                .w(px(560.))
                .rounded_2xl()
                .border_1()
                .border_color(rgb(th.yellow))
                .bg(rgb(th.panel_2))
                .shadow(modal_shadow(th))
                .child(
                    div()
                        .text_lg()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(th.yellow))
                        .child(self.tr("CAPTCHA required", "Требуется капча")),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(th.text))
                        .child(self.lang.tr_worker(message).into_owned()),
                )
                .child(div().text_sm().text_color(rgb(th.muted)).child(self.tr(
                    "Solve the math expression. Leave empty to cancel.",
                    "Решите математическое выражение. Оставьте поле пустым для отмены.",
                )))
                .child(
                    div()
                        .text_xl()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(th.blue))
                        .child(format!("{question}")),
                )
                .child(self.render_text_input(
                    "captcha-input",
                    answer,
                    self.tr("Your answer", "Ваш ответ"),
                    error.is_some(),
                    cx,
                ))
                .children(error.as_ref().map(|err| {
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_3()
                        .py_2()
                        .rounded_lg()
                        .border_1()
                        .border_color(rgb(th.red))
                        .bg(rgb(th.red_soft))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(th.red))
                                .child("!"),
                        )
                        .child(div().text_xs().text_color(rgb(th.red)).child(err.clone()))
                }))
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .gap_2()
                        .child(
                            button(
                                "captcha-cancel",
                                self.tr("Cancel", "Отмена"),
                                th.neutral_btn,
                                th.text,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(Modal::Captcha { reply, .. }) = this.modal.take() {
                                    let _ = reply.send_blocking(false);
                                }
                                cx.notify();
                            })),
                        )
                        .child(
                            button(
                                "captcha-submit",
                                self.tr("Submit", "Отправить"),
                                th.green,
                                th.on_accent,
                            )
                            .on_click(cx.listener(|this, _, _, cx| this.submit_captcha(cx))),
                        ),
                ),
            Modal::CustomPath { kind, input, error } => {
                let kind = *kind;
                let title = self.tr("Select custom path", "Выберите путь вручную");
                let subtitle = self.tr(
                    "Choose a target and enter the path to its binary or folder.",
                    "Выберите цель и укажите путь к её бинарнику или папке.",
                );
                let placeholder = self.tr(
                    "Paste or type the path here...",
                    "Вставьте или введите путь...",
                );
                let cancel_label = self.tr("Cancel", "Отмена");
                let apply_label = self.tr("Apply path", "Применить путь");
                let has_error = error.is_some();

                let header = div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .min_w_0()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(px(46.))
                                    .h(px(46.))
                                    .rounded_xl()
                                    .flex_none()
                                    .border_1()
                                    .border_color(rgb(th.border))
                                    .bg(rgb(th.blue_soft))
                                    .child(
                                        svg()
                                            .data(kind.icon())
                                            .w(px(22.))
                                            .h(px(22.))
                                            .text_color(rgb(th.blue)),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .text_xl()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(th.text))
                                            .child(title),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(th.muted))
                                            .child(subtitle),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .id("path-close")
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(32.))
                            .h(px(32.))
                            .flex_none()
                            .rounded_lg()
                            .border_1()
                            .border_color(rgb(th.border))
                            .bg(rgb(th.dark_btn))
                            .text_lg()
                            .text_color(rgb(th.muted))
                            .cursor_pointer()
                            .hover(|style| style.bg(rgb(th.hover_bg)).text_color(rgb(th.text)))
                            .child("×")
                            .on_click(cx.listener(|this, _, _, cx| this.close_modal(cx))),
                    );

                let tabs = div()
                    .mt_5()
                    .grid()
                    .grid_cols(5)
                    .gap_2()
                    .children(
                        [
                            PathKind::Ide,
                            PathKind::Manager,
                            PathKind::Agy,
                            PathKind::VscodeJs,
                            PathKind::VscodeAgy,
                        ]
                        .into_iter()
                        .map(|pk| self.render_path_tab(pk, pk == kind, cx)),
                    );

                let body = div()
                    .mt_5()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(th.text))
                            .child(kind.prompt(self.lang)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_3()
                            .py_2()
                            .rounded_lg()
                            .border_1()
                            .border_color(rgb(th.border))
                            .bg(rgb(th.panel))
                            .child(
                                div()
                                    .flex_none()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(th.muted))
                                    .child(format!("{}:", self.tr("Example", "Пример"))),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_xs()
                                    .text_color(rgb(th.blue))
                                    .whitespace_nowrap()
                                    .truncate()
                                    .child(kind.example()),
                            ),
                    )
                    .child(self.render_text_input(
                        "path-input",
                        input,
                        placeholder,
                        has_error,
                        cx,
                    ))
                    .children(error.as_ref().map(|err| {
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_3()
                            .py_2()
                            .rounded_lg()
                            .border_1()
                            .border_color(rgb(th.red))
                            .bg(rgb(th.red_soft))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(px(18.))
                                    .h(px(18.))
                                    .flex_none()
                                    .rounded_full()
                                    .border_1()
                                    .border_color(rgb(th.red))
                                    .text_xs()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(th.red))
                                    .child("!"),
                            )
                            .child(div().text_xs().text_color(rgb(th.red)).child(err.clone()))
                    }))
                    .with_animation(
                        SharedString::from(format!("path-body-{}", kind.index())),
                        Animation::new(Duration::from_millis(200))
                            .with_easing(gpui::ease_out_quint()),
                        |el, t| el.opacity(t).relative().top(px((1.0 - t) * 6.0)),
                    );

                let footer = div()
                    .mt_5()
                    .pt_4()
                    .border_t_1()
                    .border_color(rgb(th.border))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(key_hint(
                                "Enter",
                                self.tr("Apply", "Применить"),
                                th,
                            ))
                            .child(key_hint("Esc", self.tr("Cancel", "Отмена"), th)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .id("path-cancel")
                                    .px_4()
                                    .py_2()
                                    .rounded_lg()
                                    .border_1()
                                    .border_color(rgb(th.border))
                                    .bg(rgb(th.dark_btn))
                                    .cursor_pointer()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(th.text))
                                    .hover(|style| style.bg(rgb(th.hover_bg)))
                                    .child(cancel_label)
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.close_modal(cx)),
                                    ),
                            )
                            .child(
                                div()
                                    .id("path-save")
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .px_4()
                                    .py_2()
                                    .rounded_lg()
                                    .bg(rgb(th.green))
                                    .cursor_pointer()
                                    .hover(|style| style.opacity(0.9))
                                    .child(
                                        svg()
                                            .data(icons::CHECK)
                                            .w(px(15.))
                                            .h(px(15.))
                                            .text_color(rgb(th.on_accent)),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(th.on_accent))
                                            .child(apply_label),
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.submit_custom_path(cx)
                                    })),
                            ),
                    );

                div()
                    .flex()
                    .flex_col()
                    .p_6()
                    .w(px(720.))
                    .rounded_2xl()
                    .border_1()
                    .border_color(rgb(th.border))
                    .bg(rgb(th.panel_2))
                    .shadow(modal_shadow(th))
                    .child(header)
                    .child(tabs)
                    .child(body)
                    .child(footer)
            }
            Modal::About => self.render_about(th, cx),
        };
        Some(card)
    }

    fn render_path_tab(
        &self,
        kind: PathKind,
        selected: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let th = self.theme();
        let accent = match kind {
            PathKind::Ide => th.blue,
            PathKind::Manager => th.green,
            PathKind::Agy => th.yellow,
            PathKind::VscodeJs => th.blue,
            PathKind::VscodeAgy => th.yellow,
        };
        let label = kind.tab_label();
        let hint = kind.tab_hint();
        div()
            .id(path_tab_id(kind))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .px_2()
            .py_3()
            .rounded_xl()
            .border_1()
            .border_color(rgb(if selected { th.blue } else { th.border }))
            .bg(rgb(if selected { th.blue_soft } else { th.panel }))
            .cursor_pointer()
            .hover(move |style| {
                style
                    .border_color(rgb(th.blue))
                    .bg(rgb(if selected { th.blue_soft } else { th.hover_bg }))
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(32.))
                    .h(px(32.))
                    .rounded_lg()
                    .bg(rgb(if selected { th.blue } else { th.pill_bg }))
                    .child(
                        svg()
                            .data(kind.icon())
                            .w(px(17.))
                            .h(px(17.))
                            .text_color(rgb(if selected { th.on_accent } else { accent })),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(if selected { th.text } else { th.muted }))
                    .child(label),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(if selected { th.blue } else { th.muted }))
                    .child(hint),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(Modal::CustomPath {
                    kind: current,
                    error,
                    ..
                }) = this.modal.as_mut()
                {
                    if *current != kind {
                        *current = kind;
                        *error = None;
                    }
                }
                this.focus_input_next = true;
                cx.notify();
            }))
    }

    pub(crate) fn render_text_input(
        &self,
        id: &'static str,
        value: &str,
        placeholder: &str,
        error: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let th = self.theme();
        let border_color = if error { th.red } else { th.border };
        let content = if value.is_empty() {
            div()
                .flex()
                .items_center()
                .min_w_0()
                .text_color(rgb(th.muted))
                .child(placeholder.to_string())
                .child(
                    div()
                        .ml(px(1.))
                        .text_color(rgb(th.text))
                        .child("▌"),
                )
        } else {
            div()
                .flex()
                .items_center()
                .min_w_0()
                .text_color(rgb(th.text))
                .child(format!("{value}▌"))
        };
        div()
            .id(id)
            .track_focus(&self.input_focus)
            .on_key_down(cx.listener(Self::handle_input_key))
            .on_click(cx.listener(|this, _, window, cx| {
                window.focus(&this.input_focus, cx);
                cx.notify();
            }))
            .w_full()
            .min_h(px(46.))
            .px_3()
            .py_2()
            .rounded_xl()
            .border_1()
            .border_color(rgb(border_color))
            .focus(|style| style.border_color(rgb(if error { th.red } else { th.blue })))
            .bg(rgb(th.input_bg))
            .text_sm()
            .cursor_text()
            .child(content)
    }
}
