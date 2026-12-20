use crate::gallery::{row, section};
use crate::ui::{self, ButtonVariant, IconName, Size};
use nsh_core::{geometry::Axis, prelude::*};

pub fn render() -> impl IntoElement {
    let last = signal("尚未操作");
    view()
        .gap_4()
        .child(
            section("横向组合与 Split Button").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        row()
                            .child(
                                ui::button_group()
                                    .accessibility_label("历史记录")
                                    .child(
                                        ui::button()
                                            .variant(ButtonVariant::Outline)
                                            .on_press(move |_: &_| last.set("撤销"))
                                            .child("撤销"),
                                    )
                                    .child(
                                        ui::button()
                                            .variant(ButtonVariant::Outline)
                                            .on_press(move |_: &_| last.set("重做"))
                                            .child("重做"),
                                    ),
                            )
                            .child(
                                ui::button_group()
                                    .accessibility_label("保存操作")
                                    .child(
                                        ui::button()
                                            .on_press(move |_: &_| last.set("保存"))
                                            .child("保存"),
                                    )
                                    .child(ui::button_group_separator())
                                    .child(
                                        ui::dropdown_menu()
                                            .trigger(
                                                ui::button()
                                                    .icon_only(true)
                                                    .icon(IconName::ChevronDown)
                                                    .accessibility_label("更多保存选项"),
                                            )
                                            .child(
                                                ui::dropdown_menu_item()
                                                    .on_select(move || last.set("另存为"))
                                                    .child("另存为…"),
                                            )
                                            .child(
                                                ui::dropdown_menu_item()
                                                    .on_select(move || last.set("导出 PDF"))
                                                    .child("导出 PDF"),
                                            ),
                                    ),
                            ),
                    )
                    .child(text(move || format!("最近动作：{}", last.get()))),
            ),
        )
        .child(
            section("附带静态标签与纵向分组").child(
                ui::card_content().gap_3().child(
                    row()
                        .child(
                            ui::button_group()
                                .child(ui::button_group_text().child("缩放"))
                                .child(
                                    ui::button()
                                        .variant(ButtonVariant::Outline)
                                        .size(Size::Sm)
                                        .on_press(move |_: &_| last.set("缩小"))
                                        .child("-"),
                                )
                                .child(
                                    ui::button()
                                        .variant(ButtonVariant::Outline)
                                        .size(Size::Sm)
                                        .on_press(move |_: &_| last.set("100%"))
                                        .child("100%"),
                                )
                                .child(
                                    ui::button()
                                        .variant(ButtonVariant::Outline)
                                        .size(Size::Sm)
                                        .on_press(move |_: &_| last.set("放大"))
                                        .child("+"),
                                ),
                        )
                        .child(
                            ui::button_group()
                                .orientation(Axis::Vertical)
                                .child(
                                    ui::button()
                                        .variant(ButtonVariant::Outline)
                                        .size(Size::Sm)
                                        .on_press(move |_: &_| last.set("上移"))
                                        .child("上移"),
                                )
                                .child(
                                    ui::button()
                                        .variant(ButtonVariant::Outline)
                                        .size(Size::Sm)
                                        .on_press(move |_: &_| last.set("下移"))
                                        .child("下移"),
                                ),
                        ),
                ),
            ),
        )
}
