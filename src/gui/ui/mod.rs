mod about;
mod cards;
mod header;
mod logs;
mod modals;
mod widgets;

use gpui::{
    Animation, AnimationExt, Context, Div, FontWeight, Render, SharedString, Window, div, prelude::*,
    px, rgb, rgba, svg,
};

use open_ag_patcher::vscode::discovery::describe_gemini_binary_path;

use crate::gui::app::AppView;
use crate::gui::icons;
use crate::gui::models::PathKind;
use crate::gui::theme::Theme;
use crate::gui::ui::widgets::{button, pill};

impl AppView {
    /// Custom always-visible scrollbar for the targets list. GPUI does not draw
    /// native scrollbars, so the thumb position is derived from `ScrollHandle`.
    fn render_targets_scrollbar(&self, th: Theme) -> Div {
        let column = div().w(px(8.)).flex_none().relative().rounded_full();
        let max_y = self.targets_scroll.max_offset().y.as_f32();
        let viewport_h = self.targets_scroll.bounds().size.height.as_f32();
        if max_y <= 1.0 || viewport_h <= 1.0 {
            return column;
        }
        let offset_y = (-self.targets_scroll.offset().y.as_f32()).clamp(0.0, max_y);
        let content_h = viewport_h + max_y;
        let min_thumb = 44.0_f32.min(viewport_h);
        let thumb_h = (viewport_h * (viewport_h / content_h)).clamp(min_thumb, viewport_h);
        let travel = (viewport_h - thumb_h).max(0.0);
        let progress = if max_y > 0.0 {
            (offset_y / max_y).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let thumb_top = travel * progress;
        column.bg(rgb(th.border)).child(
            div()
                .absolute()
                .top(px(thumb_top))
                .left(px(0.))
                .w(px(8.))
                .h(px(thumb_h))
                .rounded_full()
                .bg(rgb(th.muted)),
        )
    }
}

impl Render for AppView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.focus_input_next {
            self.focus_input_next = false;
            window.focus(&self.input_focus, cx);
        }
        let th = self.theme();
        let ide = self.ide.clone();
        let manager = self.manager.clone();
        let agy = self.agy.clone();
        let vscode = self.vscode.clone();
        let vscode_agy = self.vscode_agy.clone();
        let busy_note = if self.busy {
            self.tr("Working... please wait", "Выполняется... подождите")
        } else {
            self.tr("Ready", "Готово")
        };
        let set_path_label = self.tr("Set path", "Указать путь");
        let vscode_agy_status = if vscode_agy.found {
            if vscode_agy.patched {
                self.tr("Already patched", "Уже пропатчено")
            } else {
                self.tr("Not patched", "Не пропатчено")
            }
        } else {
            self.tr("Not found", "Не найдено")
        };
        let vscode_agy_path = if !vscode_agy.found && vscode_agy.path_display == "Not found" {
            self.tr("Not found", "Не найдено").to_string()
        } else {
            vscode_agy.path_display.clone()
        };

        let left_column = div()
            .flex()
            .flex_col()
            .gap_3()
            .flex_1()
            .min_w_0()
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
                            .child(self.tr("TARGETS", "ЦЕЛИ")),
                    )
                    .child(pill(
                        busy_note,
                        if self.busy { th.yellow } else { th.green },
                        th.pill_bg,
                    )),
            )
            .child(self.render_card(
                cx,
                "Antigravity IDE",
                self.tr(
                    "main.js · isGoogleInternal bypass",
                    "main.js · обход isGoogleInternal",
                ),
                icons::CODE,
                th.blue,
                ide,
                0,
                0,
                PathKind::Ide,
            ))
            .child(self.render_card(
                cx,
                "Antigravity 2.0",
                "language_server · literal patch",
                icons::MEMORY,
                th.green,
                manager,
                1,
                1,
                PathKind::Manager,
            ))
            .child(self.render_card(
                cx,
                "Antigravity CLI (agy)",
                self.tr(
                    "agy/agy.exe · eligibility check bypass",
                    "agy/agy.exe · обход проверки eligibility",
                ),
                icons::TERMINAL,
                th.yellow,
                agy,
                2,
                2,
                PathKind::Agy,
            ))
            .child(self.render_card(
                cx,
                "Antigravity VS Code Extension",
                "extension.js + ~/.gemini/bin binary",
                icons::EXTENSION,
                th.blue,
                vscode,
                3,
                3,
                PathKind::VscodeJs,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .p_4()
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(th.border))
                    .bg(rgb(th.panel))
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
                                    .w(px(38.))
                                    .h(px(38.))
                                    .rounded_md()
                                    .flex_none()
                                    .border_1()
                                    .border_color(rgb(th.border))
                                    .bg(rgb(th.panel_2))
                                    .child(
                                        svg()
                                            .data(icons::DOWNLOAD)
                                            .w(px(20.))
                                            .h(px(20.))
                                            .text_color(rgb(th.muted)),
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
                                            .text_sm()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(th.text))
                                            .child(self.tr(
                                                "VS Code downloaded binary (agy)",
                                                "Загружаемый бинарник VS Code (agy)",
                                            )),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(if vscode_agy.found {
                                                th.blue
                                            } else {
                                                th.muted
                                            }))
                                            .child(vscode_agy_path),
                                    )
                                    .child(div().text_xs().text_color(rgb(th.muted)).child(format!(
                                        "{}: {} · {}",
                                        self.tr("Expected", "Ожидается"),
                                        describe_gemini_binary_path(),
                                        vscode_agy_status
                                    ))),
                            ),
                    )
                    .child(
                        button("vsagy-path", set_path_label, th.dark_btn, th.text).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.open_custom_path(PathKind::VscodeAgy, cx);
                            }),
                        ),
                    ),
            );

        let logs_panel = self.render_logs_panel(cx);
        let footer = self.render_footer();

        let modal_element = self.render_modal(cx);
        let modal_seq = self.modal_seq;
        let content_opacity = self.content_opacity();
        let content_shift = self.content_shift();

        let content = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .relative()
            .top(px(content_shift))
            .opacity(content_opacity)
            .child(self.render_header(cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .gap_4()
                    .p_5()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .gap_2()
                            .child(
                                div()
                                    .id("left-scroll")
                                    .flex_1()
                                    .min_w_0()
                                    .min_h_0()
                                    .overflow_scroll()
                                    .track_scroll(&self.targets_scroll)
                                    .pr_1()
                                    .child(left_column),
                            )
                            .child(self.render_targets_scrollbar(th)),
                    )
                    .child(logs_panel),
            )
            .child(footer);

        div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(th.bg))
            .text_color(rgb(th.text))
            .child(content)
            .children(modal_element.map(|modal| {
                let card = modal.with_animation(
                    SharedString::from(format!("modal-card-{modal_seq}")),
                    Animation::new(std::time::Duration::from_millis(260))
                        .with_easing(gpui::ease_out_quint()),
                    |el, t| el.opacity(t).mt(px((1.0 - t) * 22.0)),
                );
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(rgba(th.overlay))
                    .occlude()
                    .child(card)
                    .with_animation(
                        SharedString::from(format!("modal-overlay-{modal_seq}")),
                        Animation::new(std::time::Duration::from_millis(220))
                            .with_easing(gpui::ease_out_quint()),
                        |el, t| el.opacity(t),
                    )
            }))
    }
}
