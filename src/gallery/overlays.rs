//! 浮层、菜单与反馈组件示例（`nsh-longbridge` + iOS `native_sheet` / 原生 Toast 占位口子，对标 `rn-ui-kit` 示例丰富度）：
//! `AlertDialog`、`Command`、`ContextMenu`、`Dialog`、`DropdownMenu`、`HoverCard`、`Popover`、
//! `Progress`、`Sheet`、`Shimmer`、`Skeleton`、`Spinner`、`Toaster`、`Tooltip`。

use super::{note, row, section, section_desc};
use crate::theme::theme;
use crate::ui::{
    self, ButtonVariant, CommandItem, DialogEvent, IconName, MenuItemVariant, NativeToastKind,
    NativeToastOptions, SelectItem, SelectValue, Size, ToastKind,
};
use nsh_core::{overlay::Placement, prelude::*};
use std::time::Duration;

pub(super) fn alert_dialog() -> impl IntoElement {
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

pub(super) fn command() -> impl IntoElement {
    let open = signal(false);
    let last = signal("尚未执行命令".to_string());
    let items = vec![
        CommandItem::new("new-note", "新建笔记")
            .group("常用")
            .shortcut("mod+n"),
        CommandItem::new("search", "全局搜索")
            .group("常用")
            .shortcut("mod+k"),
        CommandItem::new("theme", "切换主题")
            .group("设置")
            .keywords(["dark", "light"]),
        CommandItem::new("export", "导出工作区")
            .group("设置")
            .keywords(["zip", "backup"]),
    ];

    view().gap_4().child(
        section_desc("Command 命令面板", "支持分组、关键词过滤与快捷键标注。").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::button()
                        .variant(ButtonVariant::Outline)
                        .icon(IconName::Search)
                        .on_press(move |_: &_| open.set(true))
                        .child("打开命令面板"),
                )
                .child(text(move || format!("最近命令：{}", last.get())))
                .child(
                    ui::command_dialog()
                        .open(move || Some(open.get()))
                        .on_open_change(move |e: &DialogEvent| {
                            if let DialogEvent::OpenChange(next, _) = e {
                                open.set(*next);
                            }
                        })
                        .child(
                            ui::command()
                                .items(items)
                                .placeholder("输入命令或关键词…")
                                .on_select(move |id: &SharedString| {
                                    last.set(id.to_string());
                                    open.set(false);
                                }),
                        ),
                ),
        ),
    )
}

pub(super) fn context_menu() -> impl IntoElement {
    let last = signal("尚未选择");
    let show_meta = signal(true);

    view().gap_4().child(
        section_desc(
            "ContextMenu 右键 / 长按菜单",
            "桌面端右键、移动端长按唤出上下文菜单。",
        )
        .child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::context_menu()
                        .trigger(
                            view()
                                .test_id("touch")
                                .p_6()
                                .items_center()
                                .justify_center()
                                .rounded(px(12.))
                                .border_1()
                                .border_color(|| theme().border)
                                .bg(|| theme().muted)
                                .child(text("桌面右键或手机长按此区域")),
                        )
                        .child(
                            ui::dropdown_menu_item()
                                .on_select(move || last.set("重命名"))
                                .child("重命名"),
                        )
                        .child(
                            ui::dropdown_menu_item()
                                .on_select(move || last.set("归档"))
                                .child("移动到归档"),
                        )
                        .child(
                            ui::dropdown_menu_checkbox_item()
                                .checked(show_meta)
                                .on_change(move |v: &bool| show_meta.set(*v))
                                .child("显示详细信息"),
                        )
                        .child(ui::dropdown_menu_separator())
                        .child(
                            ui::dropdown_menu_item()
                                .variant(MenuItemVariant::Destructive)
                                .on_select(move || last.set("删除"))
                                .child("删除"),
                        ),
                )
                .child(text(move || {
                    format!(
                        "最近动作：{} · 详细信息：{}",
                        last.get(),
                        if show_meta.get() { "显示" } else { "隐藏" }
                    )
                })),
        ),
    )
}

pub(super) fn dialog() -> impl IntoElement {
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
                                            ui::select()
                                                .w_full()
                                                .items(options)
                                                .value(move || {
                                                    SelectValue::Controlled(choice.get())
                                                })
                                                .on_change(move |v: &Option<SharedString>| {
                                                    choice.set(v.clone())
                                                }),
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
                                        .child(when(child_sheet, move || {
                                            ui::native_sheet(false)
                                                .detents(vec![SheetDetent::Medium])
                                                .on_close(move || child_sheet.set(false))
                                                .on_cancel(move || child_sheet.set(false))
                                                .child(
                                                    view()
                                                        .flex_1()
                                                        .p_4()
                                                        .gap_3()
                                                        .bg(|| theme().background)
                                                        .child(text("Dialog 中的子 Sheet"))
                                                        .child(
                                                            ui::button()
                                                                .variant(ButtonVariant::Outline)
                                                                .on_press(move |_: &_| {
                                                                    child_sheet.set(false)
                                                                })
                                                                .child("关闭子 Sheet"),
                                                        ),
                                                )
                                        })),
                                )
                                .child(
                                    ui::dialog_footer().child(ui::dialog_close().child("完成")),
                                ),
                        ),
                ),
            ),
        )
}

pub(super) fn dropdown_menu() -> impl IntoElement {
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

pub(super) fn hover_card() -> impl IntoElement {
    view().gap_4().child(
        section("HoverCard 悬停预览卡片").child(
            ui::card_content().child(
                ui::hover_card()
                    .trigger(
                        ui::button()
                            .variant(ButtonVariant::Link)
                            .child("@nsh-longbridge"),
                    )
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(ui::avatar().name("NSH"))
                            .child(
                                view()
                                    .gap_1()
                                    .child(text("nsh-longbridge").font_weight(FontWeight::SEMIBOLD))
                                    .child(note("长桥官方 NSH 标准样式组件库")),
                            ),
                    ),
            ),
        ),
    )
}

pub(super) fn popover() -> impl IntoElement {
    let width = signal("100%".to_string());
    view().gap_4().child(
        section("Popover 弹出面板").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::popover()
                        .trigger(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .child("打开 Popover"),
                        )
                        .child(
                            view()
                                .w(px(240.))
                                .gap_3()
                                .child(
                                    ui::popover_header()
                                        .child(ui::popover_title().child("图层尺寸"))
                                        .child(
                                            ui::popover_description()
                                                .child("调整当前面板的显示宽度。"),
                                        ),
                                )
                                .child(
                                    ui::input()
                                        .size(Size::Sm)
                                        .accessibility_label("宽度")
                                        .value(move || Some(SharedString::from(width.get())))
                                        .on_change(move |v: &String| width.set(v.clone())),
                                ),
                        ),
                )
                .child(text(move || format!("当前宽度：{}", width.get()))),
        ),
    )
}

pub(super) fn progress() -> impl IntoElement {
    let value = signal(35.0_f32);
    view()
        .gap_4()
        .child(
            section_desc("可控进度条", "点击下方按钮调节上传进度。").child(
                ui::card_content()
                    .gap_3()
                    .child(text(move || format!("{:.0}%", value.get())))
                    .child(
                        ui::progress()
                            .value(move || value.get())
                            .accessibility_label("上传进度"),
                    )
                    .child(
                        row()
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Outline)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| {
                                        value.update(|v| *v = (*v - 15.).max(0.))
                                    })
                                    .child("-15"),
                            )
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Outline)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| {
                                        value.update(|v| *v = (*v + 15.).min(100.))
                                    })
                                    .child("+15"),
                            )
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Secondary)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| value.set(100.))
                                    .child("完成"),
                            )
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Ghost)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| value.set(0.))
                                    .child("重置"),
                            ),
                    ),
            ),
        )
        .child(
            section("不确定进度（Indeterminate）").child(
                ui::card_content()
                    .gap_3()
                    .child(note("未传 value 时自动播放循环加载动画。"))
                    .child(ui::progress().accessibility_label("加载中")),
            ),
        )
}

pub(super) fn sheet() -> impl IntoElement {
    let page_sheet_open = signal(false);
    let form_sheet_open = signal(false);

    view()
        .gap_4()
        .child(
            section_desc(
                "Sheet（nsh-longbridge 跨平台抽屉）",
                "支持底部、右侧、左侧方向与下滑手势关闭。",
            )
            .child(
                ui::card_content().child(
                    row()
                        .child(
                            ui::sheet()
                                .close_on_swipe(true)
                                .trigger(
                                    ui::button()
                                        .variant(ButtonVariant::Outline)
                                        .child("底部 Sheet"),
                                )
                                .child(
                                    ui::sheet_content()
                                        .side(Placement::Bottom)
                                        .grabber(true)
                                        .child(
                                            ui::sheet_header()
                                                .child(ui::sheet_title().child("筛选条件"))
                                                .child(
                                                    ui::sheet_description()
                                                        .child("支持下滑手势关闭。"),
                                                ),
                                        )
                                        .child(
                                            ui::sheet_footer()
                                                .child(ui::sheet_close().child("完成")),
                                        ),
                                ),
                        )
                        .child(
                            ui::sheet()
                                .trigger(
                                    ui::button()
                                        .variant(ButtonVariant::Secondary)
                                        .child("右侧 Sheet"),
                                )
                                .child(
                                    ui::sheet_content()
                                        .side(Placement::Right)
                                        .child(
                                            ui::sheet_header()
                                                .child(ui::sheet_title().child("详情侧栏")),
                                        )
                                        .child(
                                            ui::sheet_footer()
                                                .child(ui::sheet_close().child("关闭")),
                                        ),
                                ),
                        )
                        .child(
                            ui::sheet()
                                .trigger(
                                    ui::button()
                                        .variant(ButtonVariant::Outline)
                                        .child("左侧 Sheet"),
                                )
                                .child(
                                    ui::sheet_content()
                                        .side(Placement::Left)
                                        .child(
                                            ui::sheet_header()
                                                .child(ui::sheet_title().child("导航抽屉")),
                                        )
                                        .child(
                                            ui::sheet_footer()
                                                .child(ui::sheet_close().child("关闭")),
                                        ),
                                ),
                        ),
                ),
            ),
        )
        .child(
            section_desc(
                "NativeSheet（iOS 原生 PageSheet / FormSheet）",
                "iOS 上使用 UIKit UISheetPresentationController（支持 Medium/Large 档位与抓手）。",
            )
            .child(
                ui::card_content()
                    .gap_3()
                    .child(
                        row()
                            .child(
                                ui::button()
                                    .on_press(move |_: &_| page_sheet_open.set(true))
                                    .child("打开 iOS 原生 Sheet"),
                            )
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Outline)
                                    .on_press(move |_: &_| form_sheet_open.set(true))
                                    .child("打开 FormSheet"),
                            ),
                    )
                    .child(when(page_sheet_open, move || {
                        ui::native_sheet(false)
                            .detents(vec![SheetDetent::Medium, SheetDetent::Large])
                            .on_close(move || page_sheet_open.set(false))
                            .on_cancel(move || page_sheet_open.set(false))
                            .child(
                                view()
                                    .flex_1()
                                    .p_4()
                                    .gap_3()
                                    .bg(|| theme().background)
                                    .text_color(|| theme().foreground)
                                    .child(text("原生 PageSheet 内容").text_size(px(18.)))
                                    .child(note(
                                        "可上下拖动切换 Medium / Large 档位，或直接下拉关闭。",
                                    ))
                                    .child(
                                        ui::button()
                                            .variant(ButtonVariant::Outline)
                                            .on_press(move |_: &_| page_sheet_open.set(false))
                                            .child("关闭"),
                                    ),
                            )
                    }))
                    .child(when(form_sheet_open, move || {
                        ui::native_sheet(true)
                            .on_close(move || form_sheet_open.set(false))
                            .on_cancel(move || form_sheet_open.set(false))
                            .child(
                                view()
                                    .flex_1()
                                    .p_4()
                                    .gap_3()
                                    .bg(|| theme().background)
                                    .text_color(|| theme().foreground)
                                    .child(text("原生 FormSheet 内容").text_size(px(18.)))
                                    .child(note("iPad / 大屏自动以居中表单样式展示。"))
                                    .child(
                                        ui::button()
                                            .variant(ButtonVariant::Outline)
                                            .on_press(move |_: &_| form_sheet_open.set(false))
                                            .child("关闭"),
                                    ),
                            )
                    })),
            ),
        )
}

pub(super) fn shimmer() -> impl IntoElement {
    view().gap_4().child(
        section("Shimmer 流光加载文字").child(
            ui::card_content()
                .gap_2()
                .child(ui::shimmer().children("正在思考与检索上下文…"))
                .child(ui::shimmer().children("Generating response…")),
        ),
    )
}

pub(super) fn skeleton() -> impl IntoElement {
    let loading = signal(true);
    view()
        .gap_4()
        .child(
            section_desc(
                "切换骨架与真实内容",
                "点击按钮在加载态与已加载卡片之间切换。",
            )
            .child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::button()
                            .variant(ButtonVariant::Outline)
                            .size(Size::Sm)
                            .on_press(move |_: &_| loading.update(|v| *v = !*v))
                            .child(text(move || {
                                if loading.get() {
                                    "显示内容"
                                } else {
                                    "重新加载"
                                }
                            })),
                    )
                    .child(dynamic(move || {
                        if loading.get() {
                            view()
                                .flex_row()
                                .items_center()
                                .gap_3()
                                .child(ui::skeleton().size(px(44.)).rounded_full())
                                .child(
                                    view()
                                        .flex_1()
                                        .gap_2()
                                        .child(ui::skeleton().h(px(14.)).w(relative(0.6)))
                                        .child(ui::skeleton().h(px(12.)).w(relative(0.85))),
                                )
                                .into_element()
                        } else {
                            view()
                                .flex_row()
                                .items_center()
                                .gap_3()
                                .child(ui::avatar().name("设计团队"))
                                .child(
                                    view()
                                        .gap_1()
                                        .child(text("设计团队").font_weight(FontWeight::SEMIBOLD))
                                        .child(note("内容加载完成")),
                                )
                                .into_element()
                        }
                    })),
            ),
        )
        .child(
            section("文章段落骨架").child(
                ui::card_content()
                    .gap_2()
                    .child(ui::skeleton().h(px(120.)).w_full().rounded(px(10.)))
                    .child(ui::skeleton().h(px(16.)).w(relative(0.75)))
                    .child(ui::skeleton().h(px(12.)).w_full())
                    .child(ui::skeleton().h(px(12.)).w(relative(0.5))),
            ),
        )
}

pub(super) fn spinner() -> impl IntoElement {
    let running = signal(true);
    view().gap_4().child(
        section("Spinner 加载指示器").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::button()
                        .variant(ButtonVariant::Outline)
                        .size(Size::Sm)
                        .on_press(move |_: &_| running.update(|v| *v = !*v))
                        .child(text(move || {
                            if running.get() {
                                "停止加载"
                            } else {
                                "开始加载"
                            }
                        })),
                )
                .child(when(running, || {
                    row()
                        .gap_4()
                        .child(ui::spinner().size(Size::Xs))
                        .child(ui::spinner().size(Size::Sm).accessibility_label("正在保存"))
                        .child(ui::spinner().size(Size::Md))
                        .child(ui::spinner().size(Size::Lg))
                })),
        ),
    )
}

pub(super) fn toaster() -> impl IntoElement {
    let show_native_preview = signal(false);

    view()
        .gap_4()
        .child(
            section_desc("基础 Toast（六种语义）", "自绘 Toast 完全使用 nsh-longbridge::Toaster。").child(
                ui::card_content().gap_3().child(
                    row()
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .on_press(|_: &_| {
                                    ui::toast("普通消息")
                                        .description("这是一条基础提示。")
                                        .show();
                                })
                                .child("普通"),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Secondary)
                                .on_press(|_: &_| {
                                    ui::toast("同步中")
                                        .description("正在连接服务器。")
                                        .kind(ToastKind::Info)
                                        .show();
                                })
                                .child("信息"),
                        )
                        .child(
                            ui::button()
                                .on_press(|_: &_| {
                                    ui::toast("已保存到工作区")
                                        .description("工作区配置已写入本地。")
                                        .kind(ToastKind::Success)
                                        .show();
                                })
                                .child("成功提示"),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .on_press(|_: &_| {
                                    ui::toast("空间不足")
                                        .description("建议先清理附件缓存。")
                                        .kind(ToastKind::Warning)
                                        .show();
                                })
                                .child("警告"),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Destructive)
                                .on_press(|_: &_| {
                                    ui::toast("同步失败")
                                        .description("请检查网络状态后重试。")
                                        .kind(ToastKind::Error)
                                        .show();
                                })
                                .child("错误提示"),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Ghost)
                                .on_press(|_: &_| {
                                    ui::toast("仅标题提示").kind(ToastKind::Success).show();
                                })
                                .child("仅 Title"),
                        ),
                ),
            ),
        )
        .child(
            section_desc("加载、原地更新与 Action 按钮", "按相同 ID 原地切换加载态到完成态。").child(
                ui::card_content().gap_3().child(
                    row()
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .on_press(|_: &_| {
                                    ui::toast("正在刷新索引…")
                                        .id("refresh-index")
                                        .kind(ToastKind::Loading)
                                        .show();
                                    set_timeout(Duration::from_millis(900), || {
                                        ui::toast("索引已刷新")
                                            .id("refresh-index")
                                            .description("异步任务已完成。")
                                            .kind(ToastKind::Success)
                                            .show();
                                    });
                                })
                                .child("加载后完成"),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .on_press(|_: &_| {
                                    ui::toast("已归档 3 项内容")
                                        .action("undo", "撤销")
                                        .kind(ToastKind::Info)
                                        .show();
                                })
                                .child("附带操作按钮"),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Ghost)
                                .on_press(|_: &_| ui::dismiss_toast(None))
                                .child("关闭全部"),
                        ),
                ),
            ),
        )
        .child(
            section_desc(
                "原生 Toast 扩展预留口子（后续对标 Burnt）",
                "保留 iOS/Android 原生 Toast 桥接入口（`ui::native_toast_banner`），后续升级为对标 Burnt 的系统级原生 Toast。",
            )
            .child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::switch()
                            .checked(show_native_preview)
                            .on_change(move |v: &bool| show_native_preview.set(*v))
                            .child("显示原生 Toast 占位视图"),
                    )
                    .child(when(show_native_preview, || {
                        ui::native_toast_banner(
                            NativeToastOptions::new("原生 Toast 占位")
                                .subtitle("后续对标 Burnt")
                                .kind(NativeToastKind::Success),
                        )
                    })),
            ),
        )
}

pub(super) fn tooltip() -> impl IntoElement {
    view().gap_4().child(
        section("Tooltip 悬停与焦点提示").child(
            ui::card_content().child(
                row()
                    .child(
                        view().tooltip(ui::tooltip().child("保存当前修改")).child(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .child("悬停或聚焦"),
                        ),
                    )
                    .child(
                        view().tooltip(ui::tooltip().child("新建文档")).child(
                            ui::button()
                                .variant(ButtonVariant::Ghost)
                                .icon_only(true)
                                .icon(IconName::Plus)
                                .accessibility_label("新建文档"),
                        ),
                    ),
            ),
        ),
    )
}
