use gpui::{Context, Div, FontWeight, div, prelude::*, rgb};

use open_ag_patcher::constants::VERSION;
use open_ag_patcher::utils::update::UpdateResult;

use crate::gui::app::AppView;
use crate::gui::i18n::Lang;
use crate::gui::icons;
use crate::gui::models::Modal;
use crate::gui::theme::ThemeKind;
use crate::gui::ui::widgets::{button, icon_button, lang_button, pill};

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
        let lang_label_ru = self.tr("RU", "RU");
        let lang_label_en = self.tr("EN", "EN");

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
                            .child(pill(format!("v{VERSION}"), th.green, th.green_soft))
                            .child(pill(status.0, status.1, th.pill_bg)),
                    )
                    .child(div().text_sm().text_color(rgb(th.muted)).child(self.tr(
                        "Region bypass for Antigravity · Clean · No keys · No telemetry",
                        "Обход региона для Antigravity · Чисто · Без ключей · Без телеметрии",
                    ))),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_none()
                    .gap_2()
                    .child(
                        button("btn-update", update_label, th.blue, th.on_accent)
                            .on_click(cx.listener(|this, _, _, cx| this.on_check_updates(cx))),
                    )
                    .child(
                        button("btn-repo", "GitLab", th.neutral_btn, th.text)
                            .on_click(cx.listener(|this, _, _, cx| this.on_open_repo(cx))),
                    )
                    .child(
                        button("btn-about", about_label, th.neutral_btn, th.text).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.modal = Some(Modal::About);
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .p_1()
                            .rounded_lg()
                            .border_1()
                            .border_color(rgb(th.border))
                            .bg(rgb(th.panel_2))
                            .child(
                                lang_button(
                                    "lang-ru",
                                    Lang::Ru,
                                    lang_label_ru,
                                    self.lang == Lang::Ru,
                                    th,
                                )
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.set_lang(Lang::Ru, cx)),
                                ),
                            )
                            .child(
                                lang_button(
                                    "lang-en",
                                    Lang::En,
                                    lang_label_en,
                                    self.lang == Lang::En,
                                    th,
                                )
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.set_lang(Lang::En, cx)),
                                ),
                            ),
                    )
                    .child(
                        icon_button(
                            "btn-theme",
                            if self.theme_kind == ThemeKind::Dark {
                                icons::SUN
                            } else {
                                icons::MOON
                            },
                            th.text,
                            th.neutral_btn,
                            th.border,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_theme(cx))),
                    ),
            )
    }
}
