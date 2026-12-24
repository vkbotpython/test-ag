use gpui::{AnyView, Context, Div, FontWeight, SharedString, Window, div, prelude::*, rgb};

use open_ag_patcher::constants::VERSION;
use open_ag_patcher::utils::update::UpdateResult;

use crate::gui::app::AppView;
use crate::gui::i18n::Lang;
use crate::gui::icons;
use crate::gui::theme::ThemeKind;
use crate::gui::ui::widgets::{icon_button, lang_button, pill, toolbar_divider, toolbar_icon_button};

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
            Some(UpdateResult::UpdateAvailable { tag, .. }) => (
                match self.lang {
                    Lang::En => format!("Update available: {tag}"),
                    Lang::Ru => format!("Доступно обновление: {tag}"),
                },
                th.yellow,
            ),
            Some(UpdateResult::UpToDate) => (
                match self.lang {
                    Lang::En => format!("Up to date · v{VERSION}"),
                    Lang::Ru => format!("Актуальная версия · v{VERSION}"),
                },
                th.green,
            ),
            Some(UpdateResult::NetworkError) => (
                self.tr(
                    "Update check failed — VPN recommended",
                    "Ошибка проверки — включите VPN",
                )
                .to_string(),
                th.yellow,
            ),
            None => (
                if self.update_checking {
                    self.tr("Checking updates...", "Проверка обновлений...")
                } else {
                    self.tr("Not checked", "Не проверялось")
                }
                .to_string(),
                th.muted,
            ),
        };
        let update_label = if self.update_checking {
            self.tr("Checking...", "Проверка...")
        } else {
            self.tr("Check updates", "Проверить обновления")
        };
        let about_label = self.tr("About", "О программе");
        let repo_label = self.tr("Open GitLab", "Открыть GitLab");
        let lang_label_ru = self.tr("RU", "RU");
        let lang_label_en = self.tr("EN", "EN");
        let theme_label = self.tr("Toggle theme", "Сменить тему");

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
                                    .cursor_pointer()
                                    .hover(|style| style.opacity(0.85))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.on_open_version_release(cx)
                                    })),
                            )
                            .child(pill(status.0, status.1, th.pill_bg)),
                    )
                    .child(div().text_sm().text_color(rgb(th.muted)).child(self.tr(
                        "Region bypass for Antigravity · Clean · No keys · No telemetry",
                        "Обход региона для Antigravity · Чисто · Без ключей · Без телеметрии",
                    ))),
            )
            .child(
                // One segmented toolbar holding every header action: the
                // primary update button and info links on the left, language
                // and appearance controls on the right, split by a divider.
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
                        icon_button("btn-update", icons::REFRESH, th.on_accent, th.blue, th.blue)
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
                        toolbar_icon_button("btn-repo", icons::GITLAB, th.text, th.hover_bg)
                            .tooltip(move |_window, cx| {
                                AnyView::from(cx.new(|_| HeaderTooltip {
                                    text: SharedString::from(repo_label),
                                    bg: tip_bg,
                                    fg: tip_fg,
                                    border: tip_border,
                                }))
                            })
                            .on_click(cx.listener(|this, _, _, cx| this.on_open_repo(cx))),
                    )
                    .child(
                        toolbar_icon_button("btn-about", icons::INFO, th.text, th.hover_bg)
                            .tooltip(move |_window, cx| {
                                AnyView::from(cx.new(|_| HeaderTooltip {
                                    text: SharedString::from(about_label),
                                    bg: tip_bg,
                                    fg: tip_fg,
                                    border: tip_border,
                                }))
                            })
                            .on_click(cx.listener(|this, _, _, cx| this.open_about(cx))),
                    )
                    .child(toolbar_divider(th.border))
                    .child(
                        lang_button(
                            "lang-ru",
                            Lang::Ru,
                            lang_label_ru,
                            self.lang == Lang::Ru,
                            th,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.set_lang(Lang::Ru, cx))),
                    )
                    .child(
                        lang_button(
                            "lang-en",
                            Lang::En,
                            lang_label_en,
                            self.lang == Lang::En,
                            th,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.set_lang(Lang::En, cx))),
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
                            th.text,
                            th.hover_bg,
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
                    ),
            )
    }
}
