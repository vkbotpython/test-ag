use gpui::{
    AnyView, Context, Div, FontWeight, SharedString, Window, div, prelude::*, px, rgb, svg,
};

use open_ag_patcher::constants::VERSION;
use open_ag_patcher::utils::update::UpdateResult;

use crate::gui::app::AppView;
use crate::gui::i18n::Text;
use crate::gui::icons;
use crate::gui::theme::ThemeKind;
use crate::gui::ui::widgets::{
    ButtonKind, icon_button, lang_trigger, pill, toolbar_divider, toolbar_icon_button,
};

/// Small floating view shown as a tooltip above the icon-only header buttons so
/// their meaning stays discoverable without consuming horizontal space.
struct HeaderTooltip {
    text: SharedString,
    bg: u32,
    fg: u32,
    border: u32,
}

impl Render for HeaderTooltip {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_3()
            .py_2()
            .rounded_md()
            .border_1()
            .border_color(rgb(self.border))
            .bg(rgb(self.bg))
            .text_sm()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(self.fg))
            .child(self.text.clone())
    }
}

impl AppView {
    pub(crate) fn render_header(&self, cx: &mut Context<Self>) -> Div {
        let th = self.theme();
        let status = match &self.update_result {
            Some(UpdateResult::UpdateAvailable { tag, .. }) => {
                (self.lang.fmt(Text::UpdateAvailable, tag), th.yellow)
            }
            Some(UpdateResult::UpToDate) => (self.lang.fmt(Text::UpToDate, VERSION), th.green),
            Some(UpdateResult::NetworkError) => {
                (self.tr(Text::UpdateFailed).to_string(), th.yellow)
            }
            None => (
                if self.update_checking {
                    self.tr(Text::CheckingUpdates)
                } else {
                    self.tr(Text::NotChecked)
                }
                .to_string(),
                th.muted,
            ),
        };
        let update_label = if self.update_checking {
            self.tr(Text::Checking)
        } else {
            self.tr(Text::CheckUpdates)
        };
        let about_label = self.tr(Text::About);
        let theme_label = self.tr(Text::ToggleTheme);
        let lang_label = self.tr(Text::Language);
        let verify_label = self.bi("Проверить сеть", "Verify network");
        let flow_label = self.bi("Расширение Google Flow", "Google Flow extension");

        // Shared tooltip styling so the icon buttons stay self-explanatory.
        let tip_bg = th.panel_2;
        let tip_fg = th.text;
        let tip_border = th.border;

        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .px_6()
            .py_4()
            .border_b_1()
            .border_color(rgb(th.border))
            .bg(rgb(th.panel))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_2xl()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(th.text))
                                    .child("Open AG Patcher"),
                            )
                            .child(
                                pill(format!("v{VERSION}"), th.green, th.green_soft)
                                    .id("version-pill")
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .child(
                                        svg()
                                            .data(icons::EXTERNAL_LINK)
                                            .size(px(13.))
                                            .flex_none()
                                            .text_color(rgb(th.green)),
                                    )
                                    .cursor_pointer()
                                    .hover(|style| style.opacity(0.85))
                                    .active(|style| style.opacity(0.65))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.on_open_version_release(cx)
                                    })),
                            )
                            .child(pill(status.0, status.1, th.pill_bg)),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(th.muted))
                            .child(self.tr(Text::Tagline)),
                    ),
            )
            .child(
                // One segmented toolbar holding every header action: the
                // primary update button, appearance controls and language
                // selection, with the About button as the rightmost icon.
                div()
                    .flex()
                    .items_center()
                    .flex_none()
                    .gap_1()
                    .p_1()
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(th.border))
                    .bg(rgb(th.panel_2))
                    .child(
                        icon_button("btn-update", icons::REFRESH, th, ButtonKind::Info)
                            .size(px(36.))
                            .tooltip(move |_window, cx| {
                                AnyView::from(cx.new(|_| HeaderTooltip {
                                    text: SharedString::from(update_label),
                                    bg: tip_bg,
                                    fg: tip_fg,
                                    border: tip_border,
                                }))
                            })
                            .on_click(cx.listener(|this, _, _, cx| this.on_check_updates(cx))),
                    )
                    .child(
                        toolbar_icon_button("btn-verify", icons::NETWORK, th)
                            .tooltip(move |_window, cx| {
                                AnyView::from(cx.new(|_| HeaderTooltip {
                                    text: SharedString::from(verify_label),
                                    bg: tip_bg,
                                    fg: tip_fg,
                                    border: tip_border,
                                }))
                            })
                            .on_click(cx.listener(|this, _, _, cx| this.on_verify_network(cx))),
                    )
                    .child(
                        toolbar_icon_button("btn-flow-ext", icons::EXTENSION, th)
                            .tooltip(move |_window, cx| {
                                AnyView::from(cx.new(|_| HeaderTooltip {
                                    text: SharedString::from(flow_label),
                                    bg: tip_bg,
                                    fg: tip_fg,
                                    border: tip_border,
                                }))
                            })
                            .on_click(cx.listener(|this, _, _, cx| this.on_flow_ext(cx))),
                    )
                    .child(toolbar_divider(th.border))
                    .child(
                        toolbar_icon_button(
                            "btn-theme",
                            if self.theme_kind == ThemeKind::Dark {
                                icons::SUN
                            } else {
                                icons::MOON
                            },
                            th,
                        )
                        .tooltip(move |_window, cx| {
                            AnyView::from(cx.new(|_| HeaderTooltip {
                                text: SharedString::from(theme_label),
                                bg: tip_bg,
                                fg: tip_fg,
                                border: tip_border,
                            }))
                        })
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_theme(cx))),
                    )
                    .child(toolbar_divider(th.border))
                    .child(
                        lang_trigger("lang-menu", self.lang.code(), self.lang_menu_open, th)
                            .tooltip(move |_window, cx| {
                                AnyView::from(cx.new(|_| HeaderTooltip {
                                    text: SharedString::from(lang_label),
                                    bg: tip_bg,
                                    fg: tip_fg,
                                    border: tip_border,
                                }))
                            })
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_lang_menu(cx))),
                    )
                    .child(
                        toolbar_icon_button("btn-about", icons::INFO, th)
                            .tooltip(move |_window, cx| {
                                AnyView::from(cx.new(|_| HeaderTooltip {
                                    text: SharedString::from(about_label),
                                    bg: tip_bg,
                                    fg: tip_fg,
                                    border: tip_border,
                                }))
                            })
                            .on_click(cx.listener(|this, _, _, cx| this.open_about(cx))),
                    ),
            )
    }
}
