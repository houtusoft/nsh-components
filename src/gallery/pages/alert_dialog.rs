use crate::gallery::{row, section_desc};
use crate::ui::{self, ButtonVariant};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let result = signal("尚未操作");
    view().gap_4().child(
        section_desc("AlertDialog 确认对话框", "用于删除、不可逆操作的二次确认。").child(
            ui::card_content()
                .gap_3()
                .child(
                    row()
                        .child(
                            ui::alert_dialog()
                                .trigger(
                                    ui::button()
                                        .variant(ButtonVariant::Destructive)
                                        .child("打开 AlertDialog"),
                                )
                                .child(
                                    ui::alert_dialog_content()
                                        .child(
                                            ui::alert_dialog_header()
                                                .child(
                                                    ui::alert_dialog_title()
                                                        .child("删除 3 个草稿？"),
                                                )
                                                .child(
                                                    ui::alert_dialog_description().child(
                                                        "此操作仅用于演示，不会删除真实数据。",
                                                    ),
                                                ),
                                        )
                                        .child(
                                            ui::alert_dialog_footer()
                                                .child(ui::alert_dialog_cancel().child("取消"))
                                                .child(
                                                    ui::alert_dialog_action()
                                                        .on_press(move |_: &_| {
                                                            result.set("确认删除")
                                                        })
                                                        .child("删除"),
                                                ),
                                        ),
                                ),
                        )
                        .child(
                            ui::alert_dialog()
                                .trigger(
                                    ui::button()
                                        .variant(ButtonVariant::Outline)
                                        .child("发布确认"),
                                )
                                .child(
                                    ui::alert_dialog_content()
                                        .child(
                                            ui::alert_dialog_header()
                                                .child(
                                                    ui::alert_dialog_title()
                                                        .child("发布当前版本？"),
                                                )
                                                .child(
                                                    ui::alert_dialog_description().child(
                                                        "发布后所有团队成员将立即收到更新。",
                                                    ),
                                                ),
                                        )
                                        .child(
                                            ui::alert_dialog_footer()
                                                .child(ui::alert_dialog_cancel().child("再想想"))
                                                .child(
                                                    ui::alert_dialog_action()
                                                        .on_press(move |_: &_| {
                                                            result.set("确认发布")
                                                        })
                                                        .child("立即发布"),
                                                ),
                                        ),
                                ),
                        ),
                )
                .child(text(move || format!("最近结果：{}", result.get()))),
        ),
    )
}
