use std::sync::{Arc, OnceLock};

use gpui::{Context, Div, FontWeight, Image, ImageFormat, div, img, prelude::*, px, rgb, svg};

use open_ag_patcher::constants::{
    AG_UNBLOCK_RS_URL, ELIGIBILITY_PATCHER_URL, REPOSITORY_URL, VERSION,
};

use crate::gui::app::AppView;
use crate::gui::constants::CARD_NUMBER;
use crate::gui::i18n::Text;
use crate::gui::icons;
use crate::gui::theme::Theme;
use crate::gui::ui::widgets::{ButtonKind, button, feature_card, pill, social_card};

impl AppView {
    pub(crate) fn render_about(&self, th: Theme, cx: &mut Context<Self>) -> Div {
        let tagline = self.tr(Text::AboutTagline);
        let products = self.tr(Text::AboutProducts);
        let features_title = self.tr(Text::WhatGetsPatched);
        let socials_title = self.tr(Text::AuthorCommunities);
        let author = self.tr(Text::Author);

        let features = [
            ("Antigravity IDE", self.tr(Text::IdeFeature)),
            ("Antigravity 2.0", self.tr(Text::ManagerFeature)),
            ("Antigravity CLI", self.tr(Text::AgyFeature)),
            ("VS Code Extension", self.tr(Text::VscodeFeature)),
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

        let donate_title = self.tr(Text::SupportAuthor);
        let donate_sub = self.tr(Text::DonateSub);
        let copy_label = if self.about_copied {
            self.tr(Text::Copied)
        } else {
            self.tr(Text::CopyCard)
        };
        let copy_icon = if self.about_copied {
            icons::CHECK
        } else {
            icons::COPY
        };

        let license_prefix = self.tr(Text::LicensePrefix);
        let license_mid = self.tr(Text::LicenseMid);
        let license_suffix = self.tr(Text::LicenseSuffix);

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
                                img(app_icon_image())
                                    .w(px(44.))
                                    .h(px(44.)),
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
                                                self.tr(Text::OpenSource),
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
                                            self.tr(Text::TelegramChat),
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
                    button("about-close", self.tr(Text::Close), th, ButtonKind::Primary)
                        .on_click(cx.listener(|this, _, _, cx| this.close_modal(cx))),
                ),
            )
    }
}

/// Decoded application icon for the About dialog, cached process-wide so the
/// ICO is only decoded once no matter how often the modal re-renders.
fn app_icon_image() -> Arc<Image> {
    static ICON: OnceLock<Arc<Image>> = OnceLock::new();
    ICON.get_or_init(|| {
        Arc::new(Image::from_bytes(
            ImageFormat::Ico,
            icons::APP_ICON.to_vec(),
        ))
    })
    .clone()
}
