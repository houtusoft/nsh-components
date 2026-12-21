use crate::gallery::{row, section_desc};
use crate::theme::theme;
use crate::ui::{self, ButtonVariant, SelectItem, SelectValue, Size, ToastKind};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let saved = signal("尚未保存".to_string());
    let draft = signal("组件实验室".to_string());
    let choice = signal(Some(SharedString::from("first")));
    let child_sheet = signal(false);

    let options = vec![
        SelectItem::new("first", "第一个选项"),
        SelectItem::new("second", "第二个选项"),
    ];

    view()
        .gap_4()
        .child(
            section_desc("编辑工作区", "表单输入框结合底部取消/保存按钮。").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::dialog()
                            .trigger(ui::button().variant(ButtonVariant::Outline).child("编辑名称"))
                            .child(
                                ui::dialog_content()
                                    .child(
                                        ui::dialog_header()
                                            .child(ui::dialog_title().child("编辑工作区名称"))
                                            .child(
                                                ui::dialog_description()
                                                    .child("修改完成后点击保存即可更新。"),
                                            ),
                                    )
                                    .child(
                                        ui::input()
                                            .accessibility_label("工作区名称")
                                            .value(move || Some(SharedString::from(draft.get())))
                                            .on_change(move |v: &String| draft.set(v.clone())),
                                    )
                                    .child(
                                        ui::dialog_footer()
                                            .child(ui::dialog_close().child("取消"))
                                            .child(
                                                ui::dialog_close()
                                                    .variant(ButtonVariant::Default)
                                                    .on_press(move |_: &_| saved.set(draft.get()))
                                                    .child("保存"),
                                            ),
                                    ),
                            ),
                    )
                    .child(text(move || format!("已保存名称：{}", saved.get()))),
            ),
        )
        .child(
            section_desc(
                "Dialog 内的嵌套弹层",
                "验证 Dialog 内部再弹出 Select、DropdownMenu、Popover、AlertDialog、Toast 与子 Sheet 的层级和焦点返回。",
            )
            .child(
                ui::card_content().child(
                    ui::dialog()
                        .trigger(ui::button().child("打开嵌套弹层"))
                        .child(
                            ui::dialog_content()
                                .child(
                                    ui::dialog_header()
                                        .child(ui::dialog_title().child("嵌套弹层验证"))
                                        .child(
                                            ui::dialog_description()
                                                .child("测试浮层叠加顺序与 Escape / 外部点击关闭。"),
                                        ),
                                )
                                .child(
                                    view()
                                        .gap_3()
                                        .child(
                                            ui::native_select::basic_select(
                                                ui::select()
                                                    .items(options)
                                                    .value(move || {
                                                        SelectValue::Controlled(choice.get())
                                                    })
                                                    .on_change(move |v: &Option<SharedString>| {
                                                        choice.set(v.clone())
                                                    }),
                                                false,
                                            ),
                                        )
                                        .child(
                                            row()
                                                .child(
                                                    ui::dropdown_menu()
                                                        .trigger(
                                                            ui::button()
                                                                .variant(ButtonVariant::Outline)
                                                                .size(Size::Sm)
                                                                .child("内嵌菜单"),
                                                        )
                                                        .child(
                                                            ui::dropdown_menu_item()
                                                                .child("操作一"),
                                                        )
                                                        .child(
                                                            ui::dropdown_menu_item()
                                                                .child("操作二"),
                                                        ),
                                                )
                                                .child(
                                                    ui::popover()
                                                        .trigger(
                                                            ui::button()
                                                                .variant(ButtonVariant::Outline)
                                                                .size(Size::Sm)
                                                                .child("内嵌 Popover"),
                                                        )
                                                        .child(
                                                            ui::input()
                                                                .placeholder("Popover 输入焦点"),
                                                        ),
                                                )
                                                .child(
                                                    ui::alert_dialog()
                                                        .trigger(
                                                            ui::button()
                                                                .variant(ButtonVariant::Outline)
                                                                .size(Size::Sm)
                                                                .child("子 AlertDialog"),
                                                        )
                                                        .child(
                                                            ui::alert_dialog_content()
                                                                .child(
                                                                    ui::alert_dialog_header()
                                                                        .child(
                                                                            ui::alert_dialog_title()
                                                                                .child("内层确认"),
                                                                        )
                                                                        .child(
                                                                            ui::alert_dialog_description()
                                                                                .child("取消后应保留外层 Dialog。"),
                                                                        ),
                                                                )
                                                                .child(
                                                                    ui::alert_dialog_footer()
                                                                        .child(
                                                                            ui::alert_dialog_cancel()
                                                                                .child("取消"),
                                                                        )
                                                                        .child(
                                                                            ui::alert_dialog_action()
                                                                                .child("确认"),
                                                                        ),
                                                                ),
                                                        ),
                                                ),
                                        )
                                        .child(
                                            row()
                                                .child(
                                                    ui::button()
                                                        .variant(ButtonVariant::Secondary)
                                                        .size(Size::Sm)
                                                        .on_press(|_: &_| {
                                                            ui::toast("Dialog 内提示")
                                                                .kind(ToastKind::Info)
                                                                .show();
                                                        })
                                                        .child("显示 Toast"),
                                                )
                                                .child(
                                                    ui::button()
                                                        .variant(ButtonVariant::Outline)
                                                        .size(Size::Sm)
                                                        .on_press(move |_: &_| {
                                                            child_sheet.set(true)
                                                        })
                                                        .child("打开子 Sheet"),
                                                ),
                                        )
                                        .child(
                                            ui::native_sheet()
                                                .open(child_sheet)
                                                .detents(vec![SheetDetent::Medium])
                                                .on_open_change(move |open: &bool| {
                                                    child_sheet.set(*open)
                                                })
                                                .child(
                                                    view()
                                                        .flex_1()
                                                        .p_4()
                                                        .gap_3()
                                                        .bg(|| theme().background)
                                                        .child(text("Dialog 中的子 NativeSheet"))
                                                        .child(
                                                            ui::button()
                                                                .variant(ButtonVariant::Outline)
                                                                .on_press(move |_: &_| {
                                                                    child_sheet.set(false)
                                                                })
                                                                .child("关闭子 Sheet"),
                                                        ),
                                                ),
                                        ),
                                )
                                .child(
                                    ui::dialog_footer().child(ui::dialog_close().child("完成")),
                                ),
                        ),
                ),
            ),
        )
}
