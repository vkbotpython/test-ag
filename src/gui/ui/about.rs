use gpui::{Context, Div, FontWeight, div, prelude::*, px, rgb, svg};

use open_ag_patcher::constants::{
    AG_UNBLOCK_RS_URL, ELIGIBILITY_PATCHER_URL, REPOSITORY_URL, VERSION,
};

use crate::gui::app::AppView;
use crate::gui::constants::CARD_NUMBER;
use crate::gui::icons;
use crate::gui::theme::Theme;
use crate::gui::ui::widgets::{button, feature_card, pill, social_card};

impl AppView {
    pub(crate) fn render_about(&self, th: Theme, cx: &mut Context<Self>) -> Div {
        let tagline = self.tr(
            "Open-source region lock bypass tool for Antigravity products:",
            "Открытый инструмент для обхода региональных ограничений продуктов Antigravity:",
        );
        let products = self.tr(
            "Antigravity IDE, Antigravity 2.0 (language_server), Antigravity CLI (agy) and the Google Antigravity VS Code extension.",
            "Antigravity IDE, Antigravity 2.0 (language_server), Antigravity CLI (agy) и расширение Google Antigravity для VS Code.",
        );
        let features_title = self.tr("WHAT GETS PATCHED", "ЧТО ПАТЧИТСЯ");
        let socials_title = self.tr("AUTHOR & COMMUNITIES", "АВТОР И СООБЩЕСТВА");
        let author = self.tr("Author: AvenCores", "Автор: AvenCores");

        let features = [
            (
                "Antigravity IDE",
                self.tr(
                    "main.js · isGoogleInternal bypass",
                    "main.js · обход проверки isGoogleInternal",
                ),
            ),
            (
                "Antigravity 2.0",
                self.tr(
                    "language_server · binary patch",
                    "language_server · патч бинарника",
                ),
            ),
            (
                "Antigravity CLI",
                self.tr(
                    "agy · eligibility check bypass",
                    "agy · обход проверки eligibility",
                ),
            ),
            (
                "VS Code Extension",
                self.tr(
                    "extension.js + downloaded agy binary",
                    "extension.js + загружаемый бинарник agy",
                ),
            ),
        ];
        let feature_col = |items: [(&'static str, &'static str); 2]| {
            div()
                .flex()
                .flex_col()
                .gap_2()
                .flex_1()
                .child(feature_card(th, items[0].0, items[0].1))
                .child(feature_card(th, items[1].0, items[1].1))
        };

        let donate_title = self.tr("Support the author", "Поддержать автора");
        let donate_sub = self.tr(
            "SBER bank card · secure transfer",
            "Карта Сбербанка · перевод по номеру",
        );
        let copy_label = if self.about_copied {
            self.tr("Copied!", "Скопировано!")
        } else {
            self.tr("Copy card", "Скопировать")
        };
        let copy_icon = if self.about_copied {
            icons::CHECK
        } else {
            icons::COPY
        };

        let license_prefix = self.tr(
            "GPL-3.0 License · Based on ",
            "Лицензия GPL-3.0 · На основе ",
        );
        let license_mid = self.tr(" (MIT) and ", " (MIT) и ");
        let license_suffix = self.tr(" (GPL-3.0)", " (GPL-3.0)");

        div()
            .flex()
            .flex_col()
            .gap_4()
            .p_6()
            .w(px(780.))
            .rounded_lg()
            .border_1()
            .border_color(rgb(th.border))
            .bg(rgb(th.panel_2))
            .child(
                div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(px(44.))
                                    .h(px(44.))
                                    .rounded_lg()
                                    .bg(rgb(th.blue))
                                    .text_lg()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(th.on_accent))
                                    .child("AG"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .text_xl()
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(rgb(th.text))
                                                    .child("Open AG Patcher"),
                                            )
                                            .child(pill(format!("v{VERSION}"), th.blue, th.pill_bg))
                                            .child(pill(
                                                self.tr("Open source", "Open source"),
                                                th.green,
                                                th.green_soft,
                                            )),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(th.muted))
                                            .child("AvenCores"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .id("about-close-x")
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(32.))
                            .h(px(32.))
                            .rounded_md()
                            .bg(rgb(th.dark_btn))
                            .text_lg()
                            .text_color(rgb(th.muted))
                            .cursor_pointer()
                            .hover(|style| style.bg(rgb(th.hover_bg)))
                            .child("×")
                            .on_click(cx.listener(|this, _, _, cx| this.close_modal(cx))),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().text_sm().text_color(rgb(th.text)).child(tagline))
                    .child(div().text_xs().text_color(rgb(th.muted)).child(products)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(th.muted))
                            .child(features_title),
                    )
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap_2()
                            .child(feature_col([features[0], features[1]]))
                            .child(feature_col([features[2], features[3]])),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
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
                                    .child(socials_title),
                            )
                            .child(
                                div()
                                    .id("about-author-link")
                                    .text_xs()
                                    .text_color(rgb(th.yellow))
                                    .cursor_pointer()
                                    .hover(|style| style.opacity(0.8))
                                    .child(author)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.open_link("https://gitlab.com/avencores", cx)
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(
                                        social_card(
                                            "social-telegram",
                                            icons::TELEGRAM,
                                            "Telegram",
                                            "@avencoresyt",
                                            0x2aabee,
                                            th,
                                        )
                                        .on_click(cx.listener(
                                            |this, _, _, cx| {
                                                this.open_link("https://t.me/avencoresyt", cx)
                                            },
                                        )),
                                    )
                                    .child(
                                        social_card(
                                            "social-chat",
                                            icons::CHAT,
                                            self.tr("Telegram Chat", "Telegram-чат"),
                                            "t.me/avencoreschat",
                                            0x229ed9,
                                            th,
                                        )
                                        .on_click(cx.listener(
                                            |this, _, _, cx| {
                                                this.open_link("https://t.me/avencoreschat", cx)
                                            },
                                        )),
                                    )
                                    .child(
                                        social_card(
                                            "social-youtube",
                                            icons::YOUTUBE,
                                            "YouTube",
                                            "@avencores",
                                            0xff0033,
                                            th,
                                        )
                                        .on_click(cx.listener(
                                            |this, _, _, cx| {
                                                this.open_link("https://youtube.com/@avencores", cx)
                                            },
                                        )),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(
                                        social_card(
                                            "social-vk",
                                            icons::VK,
                                            "VK",
                                            "vk.ru/avencoresreuploads",
                                            0x0077ff,
                                            th,
                                        )
                                        .on_click(cx.listener(
                                            |this, _, _, cx| {
                                                this.open_link("https://vk.ru/avencoresreuploads", cx)
                                            },
                                        )),
                                    )
                                    .child(
                                        social_card(
                                            "social-dzen",
                                            icons::DZEN,
                                            "Dzen",
                                            "dzen.ru/avencores",
                                            0x7c3aed,
                                            th,
                                        )
                                        .on_click(cx.listener(
                                            |this, _, _, cx| {
                                                this.open_link("https://dzen.ru/avencores", cx)
                                            },
                                        )),
                                    )
                                    .child(
                                        social_card(
                                            "social-gitlab",
                                            icons::GITLAB,
                                            "GitLab",
                                            "open-antigravity-patcher",
                                            0xfc6d26,
                                            th,
                                        )
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.open_link(REPOSITORY_URL, cx)
                                        })),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .p_4()
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(th.donate_border))
                    .bg(rgb(th.donate_bg))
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
                                    .w(px(42.))
                                    .h(px(42.))
                                    .rounded_lg()
                                    .bg(rgb(th.green_soft))
                                    .flex_none()
                                    .child(
                                        svg()
                                            .data(icons::CARD)
                                            .w(px(22.))
                                            .h(px(22.))
                                            .text_color(rgb(th.green)),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(th.text))
                                            .child(donate_title),
                                    )
                                    .child(
                                        div().text_xs().text_color(rgb(th.muted)).child(donate_sub),
                                    )
                                    .child(
                                        div()
                                            .mt_1()
                                            .text_xl()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(th.text))
                                            .child(CARD_NUMBER),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .id("about-copy-card")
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
                                    .data(copy_icon)
                                    .w(px(16.))
                                    .h(px(16.))
                                    .text_color(rgb(th.on_accent)),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(th.on_accent))
                                    .child(copy_label),
                            )
                            .on_click(cx.listener(|this, _, _, cx| this.copy_card_number(cx))),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .text_xs()
                    .text_color(rgb(th.muted))
                    .child(license_prefix)
                    .child(
                        div()
                            .id("about-license-eligibility")
                            .text_color(rgb(th.blue))
                            .underline()
                            .cursor_pointer()
                            .hover(|style| style.opacity(0.8))
                            .child("eligibility-antigravity-patcher")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_link(ELIGIBILITY_PATCHER_URL, cx)
                            })),
                    )
                    .child(license_mid)
                    .child(
                        div()
                            .id("about-license-ag-unblock")
                            .text_color(rgb(th.blue))
                            .underline()
                            .cursor_pointer()
                            .hover(|style| style.opacity(0.8))
                            .child("ag-unblock-rs")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_link(AG_UNBLOCK_RS_URL, cx)
                            })),
                    )
                    .child(license_suffix),
            )
            .child(
                div().flex().justify_end().child(
                    button(
                        "about-close",
                        self.tr("Close", "Закрыть"),
                        th.green,
                        th.on_accent,
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.close_modal(cx))),
                ),
            )
    }
}
