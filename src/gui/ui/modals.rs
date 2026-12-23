use gpui::{Context, Div, FontWeight, Stateful, div, prelude::*, px, rgb};

use crate::gui::app::AppView;
use crate::gui::models::{Modal, PathKind};
use crate::gui::ui::widgets::button;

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
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .p_6()
                    .w(px(520.))
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(th.border))
                    .bg(rgb(th.panel_2))
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(th.text))
                            .child(title),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(th.text))
                            .child(question.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap_2()
                            .child(
                                button("modal-no", no_label, th.neutral_btn, th.text).on_click(
                                    cx.listener(move |this, _, _, cx| {
                                        let _ = reply_no.send_blocking(false);
                                        this.close_modal(cx);
                                    }),
                                ),
                            )
                            .child(
                                button("modal-yes", yes_label, th.green, th.on_accent).on_click(
                                    cx.listener(move |this, _, _, cx| {
                                        let _ = reply_yes.send_blocking(true);
                                        this.close_modal(cx);
                                    }),
                                ),
                            ),
                    )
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
                .rounded_lg()
                .border_1()
                .border_color(rgb(th.yellow))
                .bg(rgb(th.panel_2))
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
                        .child(message.clone()),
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
                    &format!("{answer}▌"),
                    answer.is_empty(),
                    cx,
                ))
                .child(if let Some(err) = error {
                    div().text_xs().text_color(rgb(th.red)).child(err.clone())
                } else {
                    div()
                })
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
            Modal::CustomPath { kind, input, error } => div()
                .flex()
                .flex_col()
                .gap_3()
                .p_6()
                .w(px(680.))
                .rounded_lg()
                .border_1()
                .border_color(rgb(th.border))
                .bg(rgb(th.panel_2))
                .child(
                    div()
                        .text_lg()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(th.text))
                        .child(self.tr("Select custom path", "Выберите путь вручную")),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(
                            button(
                                "kind-ide",
                                "Antigravity IDE",
                                if *kind == PathKind::Ide {
                                    th.blue
                                } else {
                                    th.neutral_btn
                                },
                                if *kind == PathKind::Ide {
                                    th.on_accent
                                } else {
                                    th.text
                                },
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(Modal::CustomPath { kind, .. }) = this.modal.as_mut() {
                                    *kind = PathKind::Ide;
                                }
                                cx.notify();
                            })),
                        )
                        .child(
                            button(
                                "kind-mgr",
                                "Antigravity 2.0",
                                if *kind == PathKind::Manager {
                                    th.blue
                                } else {
                                    th.neutral_btn
                                },
                                if *kind == PathKind::Manager {
                                    th.on_accent
                                } else {
                                    th.text
                                },
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(Modal::CustomPath { kind, .. }) = this.modal.as_mut() {
                                    *kind = PathKind::Manager;
                                }
                                cx.notify();
                            })),
                        )
                        .child(
                            button(
                                "kind-agy",
                                "Antigravity CLI",
                                if *kind == PathKind::Agy {
                                    th.blue
                                } else {
                                    th.neutral_btn
                                },
                                if *kind == PathKind::Agy {
                                    th.on_accent
                                } else {
                                    th.text
                                },
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(Modal::CustomPath { kind, .. }) = this.modal.as_mut() {
                                    *kind = PathKind::Agy;
                                }
                                cx.notify();
                            })),
                        )
                        .child(
                            button(
                                "kind-vsjs",
                                "VS Code JS",
                                if *kind == PathKind::VscodeJs {
                                    th.blue
                                } else {
                                    th.neutral_btn
                                },
                                if *kind == PathKind::VscodeJs {
                                    th.on_accent
                                } else {
                                    th.text
                                },
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(Modal::CustomPath { kind, .. }) = this.modal.as_mut() {
                                    *kind = PathKind::VscodeJs;
                                }
                                cx.notify();
                            })),
                        )
                        .child(
                            button(
                                "kind-vsagy",
                                "VS Code agy",
                                if *kind == PathKind::VscodeAgy {
                                    th.blue
                                } else {
                                    th.neutral_btn
                                },
                                if *kind == PathKind::VscodeAgy {
                                    th.on_accent
                                } else {
                                    th.text
                                },
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(Modal::CustomPath { kind, .. }) = this.modal.as_mut() {
                                    *kind = PathKind::VscodeAgy;
                                }
                                cx.notify();
                            })),
                        ),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(th.text))
                        .child(kind.prompt(self.lang)),
                )
                .child(div().text_xs().text_color(rgb(th.muted)).child(format!(
                    "{}: {}",
                    self.tr("Example", "Пример"),
                    kind.example()
                )))
                .child(self.render_text_input(
                    "path-input",
                    &format!("{input}▌"),
                    input.is_empty(),
                    cx,
                ))
                .child(if let Some(err) = error {
                    div().text_xs().text_color(rgb(th.red)).child(err.clone())
                } else {
                    div()
                })
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .gap_2()
                        .child(
                            button(
                                "path-cancel",
                                self.tr("Cancel", "Отмена"),
                                th.neutral_btn,
                                th.text,
                            )
                            .on_click(cx.listener(|this, _, _, cx| this.close_modal(cx))),
                        )
                        .child(
                            button(
                                "path-save",
                                self.tr("Apply path", "Применить путь"),
                                th.green,
                                th.on_accent,
                            )
                            .on_click(cx.listener(|this, _, _, cx| this.submit_custom_path(cx))),
                        ),
                ),
            Modal::About => self.render_about(th, cx),
        };
        Some(card)
    }

    pub(crate) fn render_text_input(
        &self,
        id: &'static str,
        text: &str,
        empty: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let _ = empty;
        let th = self.theme();
        div()
            .id(id)
            .track_focus(&self.input_focus)
            .on_key_down(cx.listener(Self::handle_input_key))
            .on_click(cx.listener(|this, _, window, cx| {
                window.focus(&this.input_focus, cx);
                cx.notify();
            }))
            .w_full()
            .min_h(px(40.))
            .px_3()
            .py_2()
            .rounded_md()
            .border_1()
            .border_color(rgb(th.border))
            .focus(|style| style.border_color(rgb(th.blue)))
            .bg(rgb(th.input_bg))
            .text_color(rgb(th.text))
            .child(text.to_string())
    }
}
