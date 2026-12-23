use gpui::{Context, Div, FontWeight, div, prelude::*, px, rgb, svg};

use crate::gui::app::AppView;
use crate::gui::models::{PathKind, TargetCard};
use crate::gui::ui::widgets::{button, pill};

impl AppView {
    pub(crate) fn render_card(
        &self,
        cx: &mut Context<Self>,
        title: &'static str,
        subtitle: &'static str,
        icon_data: &'static [u8],
        icon_color: u32,
        card: TargetCard,
        patch_action: usize,
        restore_action: usize,
        path_kind: PathKind,
    ) -> Div {
        let th = self.theme();
        let status_text = if !card.found {
            self.tr("Not found", "Не найдено").to_string()
        } else if card.unreadable {
            self.tr("Unreadable", "Нечитаемо").to_string()
        } else if card.patched {
            self.tr("Already patched", "Уже пропатчено").to_string()
        } else {
            self.tr("Not patched", "Не пропатчено").to_string()
        };
        let status_color = if !card.found || card.unreadable {
            th.red
        } else if card.patched {
            th.yellow
        } else {
            th.green
        };
        let found_badge = if card.found {
            self.tr("FOUND", "ЕСТЬ")
        } else {
            self.tr("MISSING", "НЕТ")
        };
        let found_color = if card.found { th.green } else { th.red };
        let path_display = if !card.found && card.path_display == "Not found" {
            self.tr("Not found", "Не найдено").to_string()
        } else {
            card.path_display.clone()
        };
        let actions_disabled = self.busy;
        let (patch_id, restore_id, path_id) = match patch_action {
            0 => ("ide-patch", "ide-restore", "ide-path"),
            1 => ("mgr-patch", "mgr-restore", "mgr-path"),
            2 => ("agy-patch", "agy-restore", "agy-path"),
            _ => ("vsc-patch", "vsc-restore", "vsc-path"),
        };
        let patch_label = self.tr("Patch", "Пропатчить");
        let restore_label = self.tr("Restore", "Восстановить");
        let path_label = self.tr("Set path", "Указать путь");
        let mut patch_btn = button(patch_id, patch_label, th.green, th.on_accent).on_click(
            cx.listener(move |this, _, _, cx| match patch_action {
                0 => this.on_patch_ide(cx),
                1 => this.on_patch_manager(cx),
                2 => this.on_patch_agy(cx),
                _ => this.on_patch_vscode(cx),
            }),
        );
        let mut restore_btn = button(restore_id, restore_label, th.warn_btn, th.text).on_click(
            cx.listener(move |this, _, _, cx| match restore_action {
                0 => this.on_restore_ide(cx),
                1 => this.on_restore_manager(cx),
                2 => this.on_restore_agy(cx),
                _ => this.on_restore_vscode(cx),
            }),
        );
        let mut path_btn = button(path_id, path_label, th.dark_btn, th.text).on_click(cx.listener(
            move |this, _, _, cx| {
                this.open_custom_path(path_kind, cx);
            },
        ));
        if actions_disabled {
            patch_btn = patch_btn.opacity(0.6);
            restore_btn = restore_btn.opacity(0.6);
            path_btn = path_btn.opacity(0.6);
        }
        let size_text = if card.size.is_empty() {
            format!("{}: —", self.tr("Size", "Размер"))
        } else {
            format!("{}: {}", self.tr("Size", "Размер"), card.size)
        };
        let version_text = if card.version.is_empty() {
            format!(
                "{}: {}",
                self.tr("Version", "Версия"),
                self.tr("not detected", "не определена")
            )
        } else {
            format!("{}: {}", self.tr("Version", "Версия"), card.version)
        };

        div()
            .flex()
            .flex_col()
            .gap_3()
            .w_full()
            .p_4()
            .rounded_lg()
            .border_1()
            .border_color(rgb(if card.found {
                th.border
            } else {
                th.border_missing
            }))
            .bg(rgb(th.panel))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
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
                                    .border_color(rgb(if card.found {
                                        th.border
                                    } else {
                                        th.border_missing
                                    }))
                                    .bg(rgb(th.panel_2))
                                    .child(
                                        svg()
                                            .data(icon_data)
                                            .w(px(20.))
                                            .h(px(20.))
                                            .text_color(rgb(icon_color)),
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
                                            .text_lg()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(th.text))
                                            .child(title),
                                    )
                                    .child(
                                        div().text_xs().text_color(rgb(th.muted)).child(subtitle),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(pill(found_badge, found_color, th.pill_bg))
                            .child(pill(status_text, status_color, th.pill_bg)),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(if card.found { th.blue } else { th.muted }))
                    .child(path_display)
                    .child(
                        div()
                            .mt_1()
                            .flex()
                            .gap_4()
                            .text_xs()
                            .text_color(rgb(th.muted))
                            .child(size_text)
                            .child(version_text),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(patch_btn)
                    .child(restore_btn)
                    .child(path_btn),
            )
    }
}
