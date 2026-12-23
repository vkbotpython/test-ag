use gpui::{Div, FontWeight, SharedString, Stateful, div, prelude::*, px, rgb, svg};

use crate::gui::i18n::Lang;
use crate::gui::icons;
use crate::gui::theme::Theme;

pub(crate) fn pill(text: impl Into<SharedString>, fg: u32, bg: u32) -> Div {
    div()
        .px_2()
        .py_1()
        .rounded_full()
        .bg(rgb(bg))
        .text_xs()
        .text_color(rgb(fg))
        .child(text.into())
}

pub(crate) fn button(
    id: &'static str,
    label: impl Into<SharedString>,
    bg: u32,
    fg: u32,
) -> Stateful<Div> {
    div()
        .id(id)
        .px_3()
        .py_2()
        .rounded_md()
        .bg(rgb(bg))
        .text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(fg))
        .cursor_pointer()
        .hover(|style| style.opacity(0.9))
        .child(label.into())
}

pub(crate) fn icon_button(
    id: &'static str,
    icon_data: &'static [u8],
    icon_color: u32,
    bg: u32,
    border: u32,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(36.))
        .h(px(36.))
        .rounded_md()
        .border_1()
        .border_color(rgb(border))
        .bg(rgb(bg))
        .cursor_pointer()
        .hover(|style| style.opacity(0.85))
        .child(
            svg()
                .data(icon_data)
                .w(px(18.))
                .h(px(18.))
                .text_color(rgb(icon_color)),
        )
}

pub(crate) fn flag_icon(lang: Lang) -> Div {
    match lang {
        Lang::Ru => div()
            .w(px(20.))
            .h(px(14.))
            .flex()
            .flex_col()
            .rounded_sm()
            .overflow_hidden()
            .flex_none()
            .child(div().flex_1().w_full().bg(rgb(0xffffff)))
            .child(div().flex_1().w_full().bg(rgb(0x0039a6)))
            .child(div().flex_1().w_full().bg(rgb(0xd52b1e))),
        Lang::En => div()
            .w(px(20.))
            .h(px(14.))
            .relative()
            .flex()
            .flex_col()
            .rounded_sm()
            .overflow_hidden()
            .flex_none()
            .children((0..7).map(|i| {
                div()
                    .flex_1()
                    .w_full()
                    .bg(rgb(if i % 2 == 0 { 0xb22234 } else { 0xffffff }))
            }))
            .child(
                div()
                    .absolute()
                    .top(px(0.))
                    .left(px(0.))
                    .w(px(9.))
                    .h(px(7.))
                    .bg(rgb(0x3c3b6e)),
            ),
    }
}

pub(crate) fn lang_button(
    id: &'static str,
    lang: Lang,
    label: &'static str,
    selected: bool,
    th: Theme,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap_1()
        .px_2()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(rgb(if selected { th.blue } else { th.border }))
        .bg(rgb(if selected { th.pill_bg } else { th.panel_2 }))
        .cursor_pointer()
        .hover(|style| style.opacity(0.85))
        .child(flag_icon(lang))
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(if selected { th.blue } else { th.muted }))
                .child(label),
        )
}

pub(crate) fn feature_card(th: Theme, title: &'static str, description: &'static str) -> Div {
    div()
        .flex()
        .items_start()
        .gap_2()
        .p_3()
        .rounded_lg()
        .border_1()
        .border_color(rgb(th.border))
        .bg(rgb(th.panel))
        .child(
            svg()
                .data(icons::CHECK)
                .w(px(16.))
                .h(px(16.))
                .flex_none()
                .text_color(rgb(th.green)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(th.text))
                        .child(title),
                )
                .child(div().text_xs().text_color(rgb(th.muted)).child(description)),
        )
}

pub(crate) fn social_card(
    id: &'static str,
    icon_data: &'static [u8],
    label: &'static str,
    handle: &'static str,
    brand: u32,
    th: Theme,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap_2()
        .w(px(226.))
        .p_3()
        .rounded_lg()
        .border_1()
        .border_color(rgb(th.border))
        .bg(rgb(th.panel))
        .cursor_pointer()
        .hover(|style| style.border_color(rgb(th.blue)).bg(rgb(th.card_hover)))
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(32.))
                .h(px(32.))
                .rounded_md()
                .flex_none()
                .bg(rgb(brand))
                .child(
                    svg()
                        .data(icon_data)
                        .w(px(18.))
                        .h(px(18.))
                        .text_color(rgb(0xffffff)),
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
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(th.text))
                        .child(label),
                )
                .child(div().text_xs().text_color(rgb(th.muted)).child(handle)),
        )
}
