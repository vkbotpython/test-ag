use gpui::{Div, FontWeight, SharedString, Stateful, div, prelude::*, px, rgb, svg};

use crate::gui::icons;
use crate::gui::theme::Theme;

pub(crate) fn input_content(
    value: &str,
    placeholder: &'static str,
    focused: bool,
    th: Theme,
) -> Div {
    let row = div().flex().items_center().min_w_0().gap(px(2.));
    let caret = focused.then(|| {
        div()
            .flex_none()
            .w(px(2.))
            .h(px(16.))
            .rounded_full()
            .bg(rgb(th.blue))
    });
    if value.is_empty() {
        row.children(caret).child(
            div()
                .truncate()
                .text_color(rgb(th.muted))
                .child(placeholder),
        )
    } else {
        row.child(
            div()
                .min_w_0()
                .truncate()
                .text_ellipsis_start()
                .text_color(rgb(th.text))
                .child(value.to_owned()),
        )
        .children(caret)
    }
}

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

/// Flat icon button for the segmented header toolbar: no border of its own,
/// it blends into the toolbar container and highlights only on hover.
pub(crate) fn toolbar_icon_button(
    id: &'static str,
    icon_data: &'static [u8],
    icon_color: u32,
    hover_bg: u32,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(36.))
        .h(px(36.))
        .rounded_md()
        .cursor_pointer()
        .hover(move |style| style.bg(rgb(hover_bg)))
        .child(
            svg()
                .data(icon_data)
                .w(px(18.))
                .h(px(18.))
                .text_color(rgb(icon_color)),
        )
}

/// Thin vertical separator that splits logical groups inside the header toolbar.
pub(crate) fn toolbar_divider(color: u32) -> Div {
    div()
        .w(px(1.))
        .h(px(22.))
        .rounded_full()
        .bg(rgb(color))
        .flex_none()
}

/// Header button that opens the language dropdown: globe icon, the current
/// language code and a chevron hinting that a list opens below. Highlighted
/// while the dropdown is open.
pub(crate) fn lang_trigger(
    id: &'static str,
    code: &str,
    open: bool,
    th: Theme,
) -> Stateful<Div> {
    let fg = if open { th.blue } else { th.text };
    let button = div()
        .id(id)
        .flex()
        .items_center()
        .gap_1()
        .px_2()
        .h(px(36.))
        .rounded_md()
        .cursor_pointer();
    let button = if open {
        button.bg(rgb(th.blue_soft))
    } else {
        button
            .bg(rgb(th.panel_2))
            .hover(move |style| style.bg(rgb(th.hover_bg)))
    };
    button
        .child(
            svg()
                .data(icons::GLOBE)
                .w(px(16.))
                .h(px(16.))
                .text_color(rgb(fg)),
        )
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(fg))
                .child(code.to_uppercase()),
        )
        .child(
            svg()
                .data(icons::CHEVRON_DOWN)
                .w(px(14.))
                .h(px(14.))
                .text_color(rgb(th.muted)),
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
        .flex_1()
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
