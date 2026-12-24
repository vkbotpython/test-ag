use gpui::{
    Animation, AnimationExt, Context, FontWeight, SharedString, Stateful, div, img, prelude::*, px,
    rgb, svg,
};

use crate::gui::app::AppView;
use crate::gui::i18n::{flags, Lang, Region, Text};
use crate::gui::icons;
use crate::gui::theme::Theme;

/// Смещение панели выпадающего списка от правого/верхнего края окна:
/// список раскрывается под кнопкой языка в тулбаре заголовка.
const LANG_MENU_TOP_PX: f32 = 72.0;
const LANG_MENU_RIGHT_PX: f32 = 28.0;
const LANG_MENU_WIDTH_PX: f32 = 320.0;
/// Максимальная высота прокручиваемого списка языков.
const LANG_LIST_MAX_H_PX: f32 = 430.0;

impl AppView {
    /// Выпадающий список выбора языка: невидимый полноэкранный слой перехвата
    /// кликов (закрывает меню при клике мимо) плюс панель со списком языков,
    /// сгруппированным по регионам (СНГ / Европа / Африка). Рендерится поверх
    /// основного контента, но под модальными окнами.
    pub(crate) fn render_lang_menu(&mut self, cx: &mut Context<Self>) -> Option<Stateful<gpui::Div>> {
        if !self.lang_menu_open {
            return None;
        }
        let th = self.theme();
        let lang_label = self.tr(Text::Language);

        // Поле поиска над списком: фильтрует языки по самоназванию,
        // английскому названию и коду. Фокус ставится при открытии меню.
        let search_content = if self.lang_search.is_empty() {
            div()
                .flex()
                .items_center()
                .min_w_0()
                .text_color(rgb(th.muted))
                .child(self.tr(Text::SearchLang))
                .child(
                    div()
                        .ml(px(1.))
                        .text_color(rgb(th.text))
                        .child("▌"),
                )
        } else {
            div()
                .flex()
                .items_center()
                .min_w_0()
                .text_color(rgb(th.text))
                .child(format!("{}▌", self.lang_search))
        };
        let search = div()
            .id("lang-search")
            .track_focus(&self.lang_search_focus)
            .on_key_down(cx.listener(Self::handle_lang_search_key))
            .on_click(cx.listener(|this, _, window, cx| {
                window.focus(&this.lang_search_focus, cx);
                cx.notify();
            }))
            .w_full()
            .min_h(px(34.))
            .px_2()
            .rounded_md()
            .border_1()
            .border_color(rgb(th.border))
            .focus(|style| style.border_color(rgb(th.blue)))
            .bg(rgb(th.input_bg))
            .text_sm()
            .cursor_text()
            .child(search_content);

        let mut list = div()
            .id("lang-list")
            .flex()
            .flex_col()
            .gap_1()
            .max_h(px(LANG_LIST_MAX_H_PX))
            .overflow_y_scroll()
            .pr_1();
        if self.lang_search.trim().is_empty() {
            // Без запроса список сгруппирован по регионам.
            for region in [Region::Cis, Region::Europe, Region::Africa] {
                let langs: Vec<Lang> = Lang::all()
                    .iter()
                    .copied()
                    .filter(|lang| lang.region() == region)
                    .collect();
                if langs.is_empty() {
                    continue;
                }
                let header = match region {
                    Region::Cis => self.tr(Text::RegionCis),
                    Region::Europe => self.tr(Text::RegionEurope),
                    Region::Africa => self.tr(Text::RegionAfrica),
                };
                let mut group = div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .px_2()
                            .pt_2()
                            .pb_1()
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(th.muted))
                            .child(header),
                    );
                for lang in langs {
                    group = group.child(self.render_lang_row(lang, th, cx));
                }
                list = list.child(group);
            }
        } else {
            // С запросом — плоский отфильтрованный список или заглушка.
            let matches = self.filtered_langs();
            if matches.is_empty() {
                list = list.child(
                    div()
                        .px_2()
                        .py_2()
                        .text_sm()
                        .text_color(rgb(th.muted))
                        .child(self.tr(Text::NoResults)),
                );
            } else {
                for lang in matches {
                    list = list.child(self.render_lang_row(lang, th, cx));
                }
            }
        }

        let panel = div()
            .absolute()
            .top(px(LANG_MENU_TOP_PX))
            .right(px(LANG_MENU_RIGHT_PX))
            .w(px(LANG_MENU_WIDTH_PX))
            .flex()
            .flex_col()
            .gap_1()
            .p_2()
            .rounded_lg()
            .border_1()
            .border_color(rgb(th.border))
            .bg(rgb(th.panel))
            .shadow_lg()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .pt_1()
                    .pb_2()
                    .child(
                        svg()
                            .data(icons::GLOBE)
                            .w(px(14.))
                            .h(px(14.))
                            .text_color(rgb(th.muted)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(th.muted))
                            .child(lang_label),
                    ),
            )
            .child(search)
            .child(list)
            .with_animation(
                SharedString::from("lang-menu-panel"),
                Animation::new(std::time::Duration::from_millis(160))
                    .with_easing(gpui::ease_out_quint()),
                |el, t| el.opacity(t).mt(px((1.0 - t) * 8.0)),
            );

        Some(
            div()
                .id("lang-menu-backdrop")
                .absolute()
                .inset_0()
                .occlude()
                .on_click(cx.listener(|this, _, _, cx| this.close_lang_menu(cx)))
                .child(panel),
        )
    }

    /// Строка языка в выпадающем списке: флаг страны, самоназвание и
    /// английское название. Активный язык подсвечен.
    fn render_lang_row(&self, lang: Lang, th: Theme, cx: &mut Context<Self>) -> Stateful<gpui::Div> {
        let selected = self.lang == lang;
        let native = lang.native_name();
        let english = lang.english_name();
        div()
            .id(SharedString::from(format!("lang-row-{}", lang.code())))
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .py_1()
            .rounded_md()
            .cursor_pointer()
            .bg(rgb(if selected { th.blue_soft } else { th.panel }))
            .hover(move |style| {
                if selected {
                    style
                } else {
                    style.bg(rgb(th.hover_bg))
                }
            })
            .on_click(cx.listener(move |this, _, _, cx| this.select_lang(lang, cx)))
            .child(
                img(flags::flag_image(lang))
                    .w(px(21.))
                    .h(px(14.))
                    .rounded_sm()
                    .flex_none(),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_sm()
                    .font_weight(if selected {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(rgb(if selected { th.blue } else { th.text }))
                    .child(native),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(th.muted))
                    .child(english),
            )
    }
}