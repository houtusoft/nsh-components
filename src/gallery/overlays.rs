//! 浮层、菜单与反馈组件示例（`nsh-longbridge` + iOS `native_sheet` / 原生 Toast 占位口子）：
//! `AlertDialog`、`Command`、`ContextMenu`、`Dialog`、`DropdownMenu`、`HoverCard`、`Popover`、
//! `Progress`、`Sheet`、`Shimmer`、`Skeleton`、`Spinner`、`Toaster`、`Tooltip`。

use super::{note, row, section};
use crate::theme::theme;
use crate::ui::{
    self, ButtonVariant, CommandItem, DialogEvent, IconName, MenuItemVariant, NativeToastKind,
    NativeToastOptions, Size, ToastKind,
};
use nsh_core::{overlay::Placement, prelude::*};
use std::time::Duration;

pub(super) fn alert_dialog() -> impl IntoElement {
    let result = signal("尚未操作");
    view().gap_4().child(
        section("AlertDialog 确认对话框").child(
            ui::card_content()
                .gap_3()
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
                                        .child(ui::alert_dialog_title().child("删除 3 个草稿？"))
                                        .child(
                                            ui::alert_dialog_description()
                                                .child("此操作仅用于演示，不会删除真实数据。"),
                                        ),
                                )
                                .child(
                                    ui::alert_dialog_footer()
                                        .child(ui::alert_dialog_cancel().child("取消"))
                                        .child(
                                            ui::alert_dialog_action()
                                                .on_press(move |_: &_| result.set("确认删除"))
                                                .child("删除"),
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
    ];

    view().gap_4().child(
        section("Command 命令面板").child(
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
    view().gap_4().child(
        section("ContextMenu 右键 / 长按菜单").child(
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
                        .child(ui::dropdown_menu_separator())
                        .child(
                            ui::dropdown_menu_item()
                                .variant(MenuItemVariant::Destructive)
                                .on_select(move || last.set("删除"))
                                .child("删除"),
                        ),
                )
                .child(text(move || format!("最近动作：{}", last.get()))),
        ),
    )
}

pub(super) fn dialog() -> impl IntoElement {
    let saved = signal("尚未保存".to_string());
    let draft = signal("组件实验室".to_string());

    view().gap_4().child(
        section("Dialog 表单对话框").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::dialog()
                        .trigger(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .child("编辑名称"),
                        )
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
}

pub(super) fn dropdown_menu() -> impl IntoElement {
    let show_bar = signal(true);
    let last = signal("尚未选择");

    view().gap_4().child(
        section("DropdownMenu 下拉菜单").child(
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
                        .child(
                            ui::dropdown_menu_item()
                                .variant(MenuItemVariant::Destructive)
                                .on_select(move || last.set("退出登录"))
                                .child("退出登录"),
                        ),
                )
                .child(text(move || {
                    format!(
                        "最近动作：{} · 状态栏：{}",
                        last.get(),
                        if show_bar.get() { "显示" } else { "隐藏" }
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
    view().gap_4().child(
        section("Progress 进度条").child(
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
                                .on_press(move |_: &_| value.update(|v| *v = (*v - 15.).max(0.)))
                                .child("-15"),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .size(Size::Sm)
                                .on_press(move |_: &_| value.update(|v| *v = (*v + 15.).min(100.)))
                                .child("+15"),
                        ),
                )
                .child(note("不确定进度（Indeterminate）："))
                .child(ui::progress().accessibility_label("加载中")),
        ),
    )
}

pub(super) fn sheet() -> impl IntoElement {
    let native_open = signal(false);

    view()
        .gap_4()
        .child(
            section("Sheet（nsh-longbridge 跨平台抽屉）").child(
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
                        ),
                ),
            ),
        )
        .child(
            section("NativeSheet（iOS 原生 PageSheet / Detents）").child(
                ui::card_content()
                    .gap_3()
                    .child(note("iOS 上使用 UIKit UISheetPresentationController（支持 Medium/Large 档位与抓手）。"))
                    .child(
                        ui::button()
                            .on_press(move |_: &_| native_open.set(true))
                            .child("打开 iOS 原生 Sheet"),
                    )
                    .child(when(native_open, move || {
                        ui::native_sheet(false)
                            .detents(vec![SheetDetent::Medium, SheetDetent::Large])
                            .on_close(move || native_open.set(false))
                            .on_cancel(move || native_open.set(false))
                            .child(
                                view()
                                    .flex_1()
                                    .p_4()
                                    .gap_3()
                                    .bg(|| theme().background)
                                    .text_color(|| theme().foreground)
                                    .child(text("原生 PageSheet 内容").text_size(px(18.)))
                                    .child(note("可上下拖动切换 Medium / Large 档位，或直接下拉关闭。"))
                                    .child(
                                        ui::button()
                                            .variant(ButtonVariant::Outline)
                                            .on_press(move |_: &_| native_open.set(false))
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
    view().gap_4().child(
        section("Skeleton 骨架屏").child(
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
                        .gap_3()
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
            section("Toaster（nsh-longbridge 跨平台通知队列）").child(
                ui::card_content()
                    .gap_3()
                    .child(note("自绘 Toast 完全使用 nsh-longbridge::Toaster，支持按 ID 原地更新与 Action 按钮。"))
                    .child(
                        row()
                            .child(
                                ui::button()
                                    .on_press(|_: &_| {
                                        ui::toast("已保存到工作区")
                                            .kind(ToastKind::Success)
                                            .show();
                                    })
                                    .child("成功提示"),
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
                                    .variant(ButtonVariant::Ghost)
                                    .on_press(|_: &_| ui::dismiss_toast(None))
                                    .child("关闭全部"),
                            ),
                    ),
            ),
        )
        .child(
            section("原生 Toast 扩展预留口子（后续对标 Burnt）").child(
                ui::card_content()
                    .gap_3()
                    .child(note(
                        "保留 iOS/Android 原生 Toast 桥接入口（`ui::native_toast_banner`），后续升级为对标 Burnt 的系统级原生 Toast。",
                    ))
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
