use gpui::{Context, Div, FontWeight, div, prelude::*, px, rgb, svg};

use crate::gui::app::AppView;
use crate::gui::i18n::Text;
use crate::gui::icons;
use crate::gui::models::{PathKind, TargetCard};
use crate::gui::ui::widgets::{ButtonKind, button_with_icon};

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
        let (status_icon, status_text, status_color) = if !card.found {
            (icons::CROSS, Text::SelectPath, th.muted)
        } else if card.unreadable {
            (icons::INFO, Text::Unreadable, th.red)
        } else if card.patched {
            (icons::CHECK, Text::AlreadyPatched, th.yellow)
        } else {
            (icons::INFO, Text::NotPatched, th.green)
        };
        let (found_badge, found_color) = if card.found {
            (Text::Found, th.green)
        } else {
            (Text::Missing, th.red)
        };
        let status_badge = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .px_2()
            .py_1()
            .rounded_md()
            .bg(rgb(th.pill_bg))
            .child(
                svg()
                    .data(status_icon)
                    .size(px(15.))
                    .flex_none()
                    .text_color(rgb(if card.found {
                        status_color
                    } else {
                        found_color
                    })),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .text_xs()
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(found_color))
                            .child(self.tr(found_badge)),
                    )
                    .child(
                        div()
                            .text_color(rgb(status_color))
                            .child(self.tr(status_text)),
                    ),
            );
        let show_path = card.found || card.path_display != "Not found";
        let actions_disabled = self.busy;
        let (patch_id, restore_id, path_id) = match patch_action {
            0 => ("ide-patch", "ide-restore", "ide-path"),
            1 => ("mgr-patch", "mgr-restore", "mgr-path"),
            2 => ("agy-patch", "agy-restore", "agy-path"),
            _ => ("vsc-patch", "vsc-restore", "vsc-path"),
        };
        let patch_label = self.tr(Text::Patch);
        let restore_label = self.tr(Text::Restore);
        let path_label = self.tr(Text::SetPath);
        let mut patch_btn = button_with_icon(
            patch_id,
            patch_label,
            icons::BOLT,
            th,
            ButtonKind::Primary,
        )
        .on_click(cx.listener(move |this, _, _, cx| match patch_action {
            0 => this.on_patch_ide(cx),
            1 => this.on_patch_manager(cx),
            2 => this.on_patch_agy(cx),
            _ => this.on_patch_vscode(cx),
        }));
        let mut restore_btn = button_with_icon(
            restore_id,
            restore_label,
            icons::RESTORE,
            th,
            ButtonKind::Warning,
        )
        .on_click(cx.listener(move |this, _, _, cx| match restore_action {
            0 => this.on_restore_ide(cx),
            1 => this.on_restore_manager(cx),
            2 => this.on_restore_agy(cx),
            _ => this.on_restore_vscode(cx),
        }));
        let mut path_btn = button_with_icon(
            path_id,
            path_label,
            icons::FOLDER,
            th,
            ButtonKind::Neutral,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.open_custom_path(path_kind, cx);
        }));
        if actions_disabled {
            patch_btn = patch_btn.opacity(0.6);
            restore_btn = restore_btn.opacity(0.6);
            path_btn = path_btn.opacity(0.6);
        }
        let size_text = if card.size.is_empty() {
            format!("{}: —", self.tr(Text::Size))
        } else {
            format!("{}: {}", self.tr(Text::Size), card.size)
        };
        let version_text = if card.version.is_empty() {
            format!("{}: {}", self.tr(Text::Version), self.tr(Text::NotDetected))
        } else {
            format!("{}: {}", self.tr(Text::Version), card.version)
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
                    .gap_2()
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
                    .child(status_badge),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(if card.found { th.blue } else { th.muted }))
                    .when(show_path, |row| row.child(card.path_display))
                    .child(
                        div()
                            .when(show_path, |row| row.mt_1())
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
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(patch_btn)
                    .child(restore_btn)
                    .child(path_btn),
            )
    }
}
