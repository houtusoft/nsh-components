use crate::gallery::section_desc;
use crate::ui::{self, ButtonVariant, IconName, MenuItemVariant};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let show_bar = signal(true);
    let align = signal(SharedString::from("left"));
    let last = signal("尚未选择");

    view().gap_4().child(
        section_desc(
            "DropdownMenu 下拉菜单",
            "支持复选框、单选组、二级子菜单与危险项。",
        )
        .child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::dropdown_menu()
                        .trigger(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .icon_end(IconName::ChevronDown)
                                .child("打开菜单"),
                        )
                        .child(ui::dropdown_menu_label().child("文档操作"))
                        .child(
                            ui::dropdown_menu_item()
                                .on_select(move || last.set("新建文件"))
                                .child("新建文件"),
                        )
                        .child(
                            ui::dropdown_menu_checkbox_item()
                                .checked(show_bar)
                                .on_change(move |v: &bool| show_bar.set(*v))
                                .child("显示状态栏"),
                        )
                        .child(ui::dropdown_menu_separator())
                        .child(ui::dropdown_menu_label().child("对齐方式"))
                        .child(
                            ui::dropdown_menu_radio_group()
                                .value(move || Some(align.get()))
                                .on_change(move |v: &SharedString| align.set(v.clone()))
                                .child(ui::dropdown_menu_radio_item().value("left").child("左对齐"))
                                .child(
                                    ui::dropdown_menu_radio_item()
                                        .value("center")
                                        .child("居中对齐"),
                                )
                                .child(
                                    ui::dropdown_menu_radio_item()
                                        .value("right")
                                        .child("右对齐"),
                                ),
                        )
                        .child(ui::dropdown_menu_separator())
                        .child(
                            ui::dropdown_menu_sub()
                                .trigger(ui::dropdown_menu_sub_trigger().child("更多导出格式"))
                                .child(
                                    ui::dropdown_menu_item()
                                        .on_select(move || last.set("导出 Markdown"))
                                        .child("Markdown (.md)"),
                                )
                                .child(
                                    ui::dropdown_menu_item()
                                        .on_select(move || last.set("导出 PDF"))
                                        .child("PDF (.pdf)"),
                                ),
                        )
                        .child(ui::dropdown_menu_separator())
                        .child(
                            ui::dropdown_menu_item()
                                .variant(MenuItemVariant::Destructive)
                                .on_select(move || last.set("退出登录"))
                                .child("退出登录"),
                        ),
                )
                .child(text(move || {
                    format!(
                        "最近动作：{} · 状态栏：{} · 对齐：{}",
                        last.get(),
                        if show_bar.get() { "显示" } else { "隐藏" },
                        align.get()
                    )
                })),
        ),
    )
}
