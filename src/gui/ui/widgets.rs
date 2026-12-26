use gpui::{
    AnimationExt, BoxShadow, Div, FontWeight, SharedString, SpringAnimation, SpringConfig, Stateful,
    div, linear_color_stop, linear_gradient, prelude::*, px, rgb, rgba, svg,
};

use crate::gui::icons;
use crate::gui::theme::{Theme, mix_color, with_alpha};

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

/// Visual role of a button: a green call-to-action, an amber warning action or
/// a quiet neutral surface.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ButtonKind {
    Primary,
    Warning,
    Neutral,
}

struct ButtonStyle {
    top: u32,
    bottom: u32,
    hover_top: u32,
    hover_bottom: u32,
    pressed: u32,
    border: u32,
    hover_border: u32,
    fg: u32,
    highlight: u32,
    shadow: u32,
}

fn button_style(kind: ButtonKind, th: Theme) -> ButtonStyle {
    const WHITE: u32 = 0xffffff;
    const BLACK: u32 = 0x000000;
    match kind {
        ButtonKind::Primary => ButtonStyle {
            top: mix_color(th.green, WHITE, 0.18),
            bottom: mix_color(th.green, BLACK, 0.08),
            hover_top: mix_color(th.green, WHITE, 0.28),
            hover_bottom: th.green,
            pressed: mix_color(th.green, BLACK, 0.18),
            border: mix_color(th.green, WHITE, 0.30),
            hover_border: mix_color(th.green, WHITE, 0.48),
            fg: th.on_accent,
            highlight: with_alpha(WHITE, 0x2e),
            shadow: with_alpha(th.green, 0x55),
        },
        ButtonKind::Warning => ButtonStyle {
            top: mix_color(th.warn_btn, th.yellow, 0.12),
            bottom: mix_color(th.warn_btn, BLACK, 0.10),
            hover_top: mix_color(th.warn_btn, th.yellow, 0.22),
            hover_bottom: mix_color(th.warn_btn, th.yellow, 0.06),
            pressed: mix_color(th.warn_btn, BLACK, 0.24),
            border: mix_color(th.warn_btn, th.yellow, 0.42),
            hover_border: mix_color(th.warn_btn, th.yellow, 0.62),
            fg: th.yellow,
            highlight: with_alpha(WHITE, 0x1c),
            shadow: with_alpha(th.yellow, 0x30),
        },
        ButtonKind::Neutral => ButtonStyle {
            top: mix_color(th.dark_btn, WHITE, 0.05),
            bottom: th.dark_btn,
            hover_top: mix_color(th.dark_btn, th.blue, 0.16),
            hover_bottom: mix_color(th.dark_btn, th.blue, 0.08),
            pressed: mix_color(th.dark_btn, BLACK, 0.16),
            border: th.border,
            hover_border: mix_color(th.border, th.blue, 0.65),
            fg: th.text,
            highlight: with_alpha(WHITE, 0x12),
            shadow: with_alpha(BLACK, 0x38),
        },
    }
}

fn button_inner(
    id: &'static str,
    label: SharedString,
    icon: Option<&'static [u8]>,
    th: Theme,
    kind: ButtonKind,
) -> Stateful<Div> {
    let s = button_style(kind, th);
    let mut button = div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .px(px(14.))
        .py(px(8.))
        .rounded_lg()
        .border_1()
        .border_color(rgb(s.border))
        .bg(linear_gradient(
            180.0,
            linear_color_stop(rgb(s.top), 0.0),
            linear_color_stop(rgb(s.bottom), 1.0),
        ))
        .shadow(vec![
            BoxShadow::new(px(0.), px(1.), rgba(s.highlight).into()).inset(),
            BoxShadow::new(px(0.), px(3.), rgba(s.shadow).into())
                .blur_radius(px(10.))
                .spread_radius(px(-2.)),
        ])
        .text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(s.fg))
        .cursor_pointer()
        .hover(move |style| {
            style
                .bg(linear_gradient(
                    180.0,
                    linear_color_stop(rgb(s.hover_top), 0.0),
                    linear_color_stop(rgb(s.hover_bottom), 1.0),
                ))
                .border_color(rgb(s.hover_border))
        })
        .active(move |style| style.bg(rgb(s.pressed)).shadow_none());
    if let Some(icon_data) = icon {
        button = button.child(
            svg()
                .data(icon_data)
                .w(px(15.))
                .h(px(15.))
                .flex_none()
                .text_color(rgb(s.fg)),
        );
    }
    button.child(label)
}

pub(crate) fn button(
    id: &'static str,
    label: impl Into<SharedString>,
    th: Theme,
    kind: ButtonKind,
) -> Stateful<Div> {
    button_inner(id, label.into(), None, th, kind)
}

pub(crate) fn button_with_icon(
    id: &'static str,
    label: impl Into<SharedString>,
    icon: &'static [u8],
    th: Theme,
    kind: ButtonKind,
) -> Stateful<Div> {
    button_inner(id, label.into(), Some(icon), th, kind)
}

/// Pill-shaped toggle button: a mini switch track with a spring-animated knob
/// plus a label. The whole pill is clickable; clicking flips the state and the
/// knob slides to the other end with a soft spring.
pub(crate) fn toggle_button(
    id: &'static str,
    label: impl Into<SharedString>,
    active: bool,
    th: Theme,
) -> Stateful<Div> {
    // Switch track geometry.
    let track_w = 28.0_f32;
    let track_h = 16.0_f32;
    let knob_d = 12.0_f32;
    let knob_pad = 2.0_f32;
    let travel = track_w - knob_d - knob_pad * 2.0;
    let knob_x = if active { travel } else { 0.0 };

    let mut btn = div()
        .id(id)
        .flex()
        .items_center()
        .gap_2()
        .pl(px(8.))
        .pr_3()
        .py(px(6.))
        .rounded_full()
        .border_1()
        .cursor_pointer();

    if active {
        btn = btn.bg(rgb(th.blue_soft)).border_color(rgb(th.blue));
    } else {
        btn = btn
            .bg(rgb(th.dark_btn))
            .border_color(rgb(th.border))
            .hover(|style| style.bg(rgb(th.hover_bg)));
    }

    btn.child(
        // Switch track.
        div()
            .relative()
            .w(px(track_w))
            .h(px(track_h))
            .rounded_full()
            .bg(rgb(if active { th.blue } else { th.neutral_btn }))
            .child(
                // Sliding knob; the spring keeps position and velocity across
                // retargets, so rapid clicks stay smooth.
                div()
                    .w(px(knob_d))
                    .h(px(knob_d))
                    .rounded_full()
                    .bg(rgb(if active { th.on_accent } else { th.switch_knob }))
                    .with_spring(
                        format!("{id}-knob"),
                        SpringAnimation::new(SpringConfig::new(400.0, 28.0, 1.0))
                            .to(px(knob_x)),
                        move |el, x| el.absolute().top(px(knob_pad)).left(x),
                    ),
            ),
    )
    .child(
        div()
            .text_sm()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(if active { th.blue } else { th.text }))
            .child(label.into()),
    )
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
