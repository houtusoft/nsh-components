//! 本库保留的核心原生与扩展组件示例：
//! `NativeList`、`NativeDialog`、`NativeSheet`、`GlassEffect`、`ColorPicker`、`Link`、`SearchField`。

use super::{desktop_nav_header, note, page_bg, row, section, section_desc};
use crate::{
    theme::theme,
    ui::{self, GlassEffect, ListAction, ListModel, ListRow as Row, ListSection as Section},
};
use nsh_base::{ColorChannel, ColorFormat, ColorPickerEvent};
use nsh_core::{element::header::HeaderItem, prelude::*};

fn initial_list_model() -> ListModel {
    let mut backup = Section::new("backup", "自动备份").footer("选择一项作为备份间隔。");
    for (name, symbol) in [
        ("30 分钟", "timer"),
        ("1 小时", "clock"),
        ("4 小时", "clock.badge"),
        ("每天", "calendar"),
        ("从不", "nosign"),
    ] {
        let mut row = Row::new(name, name).symbol(symbol);
        row.checked = name == "4 小时";
        backup.rows.push(row);
    }
    let modes = ["浅色", "深色", "跟随系统"];
    ListModel::default()
        .menu(&["复制标题", "共享", "删除"])
        .section(
            Section::new("name", "名称")
                .row(Row::new("input", "工作区名称").input("nsh-components", false))
                .row(
                    Row::new("alias", "别名")
                        .subtitle("与上方名称双向联动")
                        .input("nsh-components", false),
                ),
        )
        .section(
            Section::new("workspace", "工作区")
                .menu(&["工作区菜单"])
                .footer("导航行在 iOS 上跟随 UIKit 转场淡出或恢复选中高亮。")
                .row(
                    Row::new("nav", "导航")
                        .navigation()
                        .subtitle("带有 chevron 的导航行")
                        .menu(&["导航专属菜单"])
                        .symbol("slider.horizontal.3"),
                )
                .row(
                    Row::new("detail", "详情")
                        .navigation()
                        .subtitle("带有 chevron 的导航行")
                        .menu(&["详情专属菜单"])
                        .symbol("info.circle"),
                )
                .row(
                    Row::new("members", "成员")
                        .navigation()
                        .subtitle("邀请、角色与访问权限")
                        .symbol("person.2"),
                )
                .row(
                    Row::new("skip", "编辑时不可选择")
                        .selectable(false)
                        .subtitle("编辑模式下不显示选择标记，也不会加入已选项"),
                )
                .row(
                    Row::new("off", "始终禁用")
                        .disabled(true)
                        .subtitle("普通和编辑模式均禁用整行"),
                ),
        )
        .section(
            Section::new("appearance", "外观与 ColorPicker 结合")
                .footer("点击强调色行弹出 ColorPicker，支持色区、色相、Hex 与预设色板。")
                .row(
                    Row::new("accent", "强调色")
                        .symbol("paintpalette")
                        .color(0x2563eb),
                )
                .row(Row::new("theme", "主题模式").picker(&modes, "跟随系统"))
                .row(Row::new("auto", "自动同步").switch(true)),
        )
        .section(Section::new("note", "备注").row(Row::new("note", "工作区备注").input("", true)))
        .section(backup)
        .section(Section::new("single", "动态行").row(Row::new("single", "仅一个 Item").menu(&[])))
}

pub(super) fn native_list() -> impl IntoElement {
    let model = signal(initial_list_model());
    let basic = signal(!cfg!(target_os = "ios"));
    let reject = signal(false);
    let last = signal("尚未点击".to_string());

    let handle = move |id: &str, a: ListAction| {
        model.update(|m| {
            let Some(title) = m.row_mut(id).map(|r| r.title.clone()) else {
                return;
            };
            match a {
                ListAction::Open => {
                    if reject.get() {
                        last.set("已拒绝导航".into());
                    } else {
                        last.set(format!("打开{title}"));
                        m.opened = Some(id.into());
                    }
                }
                ListAction::Select(v) => {
                    if v {
                        m.selected.insert(id.into());
                    } else {
                        m.selected.remove(id);
                    }
                }
                ListAction::Press => {
                    last.set(format!("点击{title}"));
                    if let Some(s) = m
                        .sections
                        .iter_mut()
                        .find(|s| s.id == "backup" && s.rows.iter().any(|r| r.id == id))
                    {
                        for r in &mut s.rows {
                            r.checked = r.id == id;
                        }
                    }
                }
                ListAction::Menu(v) => last.set(format!("{title} · {v}")),
                ListAction::Switch(v) => {
                    if let Some(r) = m.row_mut(id) {
                        r.kind = ui::ListKind::Switch(v);
                    }
                }
                ListAction::Color(hex) => {
                    let rgb24 = hex & 0xffffff;
                    let formatted = format!("#{rgb24:06x}");
                    last.set(format!("{title} · {formatted}"));
                    if let Some(r) = m.row_mut(id) {
                        r.kind = ui::ListKind::Color(rgb24);
                        r.value = formatted;
                    }
                }
                ListAction::Input(v) => {
                    if id == "note" {
                        if let Some(r) = m.row_mut(id) {
                            r.value = v;
                        }
                    } else {
                        for k in ["input", "alias"] {
                            if let Some(r) = m.row_mut(k) {
                                r.value = v.clone();
                            }
                        }
                    }
                }
                ListAction::Choose(v) => {
                    last.set(v.clone());
                    if let Some(r) = m.row_mut(id) {
                        r.value = v;
                    }
                }
            }
        });
    };

    let controls = view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap_3()
        .px_3()
        .py_2()
        .border_b_1()
        .border_color(|| theme().border)
        .when(cfg!(target_os = "ios"), |v| {
            v.child(
                ui::switch()
                    .size(ui::Size::Sm)
                    .checked(move || !basic.get())
                    .on_change(move |b: &bool| basic.set(!b))
                    .child("原生 List"),
            )
        })
        .child(
            ui::switch()
                .size(ui::Size::Sm)
                .checked(move || model.get().editing)
                .on_change(move |b: &bool| {
                    model.update(|m| {
                        m.editing = *b;
                        m.selected.clear();
                    });
                })
                .child(text(move || {
                    format!("编辑模式 ({})", model.get().selected.len())
                })),
        )
        .child(
            ui::switch()
                .size(ui::Size::Sm)
                .checked(move || model.get().disabled)
                .on_change(move |b: &bool| model.update(|m| m.disabled = *b))
                .child("禁用"),
        )
        .child(
            ui::switch()
                .size(ui::Size::Sm)
                .checked(reject)
                .on_change(move |b: &bool| reject.set(*b))
                .child("拒绝导航"),
        )
        .child(
            ui::switch()
                .size(ui::Size::Sm)
                .checked(move || model.get().plain)
                .on_change(move |b: &bool| model.update(|m| m.plain = *b))
                .child("通栏"),
        )
        .child(when(basic, move || {
            ui::switch()
                .size(ui::Size::Sm)
                .checked(move || model.get().square_selection)
                .on_change(move |b: &bool| model.update(|m| m.square_selection = *b))
                .child("方形标记")
        }))
        .child(
            ui::button()
                .variant(ui::ButtonVariant::Outline)
                .size(ui::Size::Xs)
                .on_press(move |_: &_| {
                    model.update(|m| {
                        if let Some(s) = m.sections.last_mut() {
                            if s.rows.len() > 1 {
                                s.rows.pop();
                                m.selected.remove("added");
                            } else {
                                s.rows.push(Row::new("added", "新增行").navigation());
                            }
                        }
                    });
                })
                .child("增删末行"),
        );

    let close = move || model.update(|m| m.opened = None);
    nsh_base::nav_stack()
        .flex_1()
        .child(
            nsh_base::nav_page()
                .key("list")
                .header_visible(false)
                .child(
                    view()
                        .flex_1()
                        .child(controls)
                        .child(dynamic(move || ui::native_list(model, basic.get(), handle)))
                        .child(
                            text(move || format!("最近动作：{}", last.get()))
                                .px_3()
                                .py_2()
                                .text_size(px(12.))
                                .text_color(|| theme().muted_foreground),
                        ),
                ),
        )
        .child(when(
            move || model.get().opened.is_some(),
            move || {
                nsh_base::nav_page()
                    .key("details")
                    .title("工作区详情")
                    .header_style_with(|s| s.tint_color(|| theme().primary))
                    .on_dismiss(close)
                    .child(
                        view()
                            .flex_1()
                            .p_4()
                            .gap_3()
                            .bg(|| theme().background)
                            .child(text(move || last.get()))
                            .child(
                                ui::button()
                                    .variant(ui::ButtonVariant::Outline)
                                    .on_press(move |_: &_| close())
                                    .child("返回列表"),
                            ),
                    )
            },
        ))
}

pub(super) fn native_dialog() -> impl IntoElement {
    let result = signal("尚未打开".to_string());
    let show = move |kind: u8| {
        let opts = match kind {
            0 => ui::native_dialog()
                .title("处理当前草稿")
                .description("这是平台原生确认弹窗（UIAlertController / Android AlertDialog）。")
                .cancel("cancel", "取消")
                .action("archive", "归档")
                .destructive("delete", "删除"),
            1 => ui::native_dialog()
                .title("保存更改")
                .description("当前草稿还没有写入本地文件。")
                .cancel("cancel", "稍后")
                .action("save", "保存"),
            _ => ui::native_dialog()
                .title("选择操作")
                .action_sheet()
                .cancel("cancel", "取消")
                .action("share", "分享")
                .destructive("delete", "删除"),
        };
        let answer = opts.close_on_escape(true).show();
        spawn(async move {
            let reply = match answer.await {
                Ok(reply) => match reply.action.as_deref() {
                    Some("archive") => "归档",
                    Some("save") => "保存",
                    Some("share") => "分享",
                    Some("delete") => "删除",
                    _ => "取消",
                }
                .to_string(),
                Err(error) => error,
            };
            result.set(reply);
        });
    };

    view().gap_4().child(
        section("系统原生弹窗 / ActionSheet").child(
            ui::card_content()
                .gap_3()
                .child(note(
                    "底层直接调用 NSH `nsh_base::alert_dialog()` 原生接口。",
                ))
                .child(
                    row()
                        .child(
                            ui::button()
                                .on_press(move |_: &_| show(0))
                                .child("打开原生弹窗"),
                        )
                        .child(
                            ui::button()
                                .variant(ui::ButtonVariant::Secondary)
                                .on_press(move |_: &_| show(1))
                                .child("普通确认"),
                        )
                        .child(
                            ui::button()
                                .variant(ui::ButtonVariant::Outline)
                                .on_press(move |_: &_| show(2))
                                .child("ActionSheet"),
                        ),
                )
                .child(text(move || format!("最近结果：{}", result.get()))),
        ),
    )
}

pub(super) fn native_sheet() -> impl IntoElement {
    let page_open = signal(false);
    let form_open = signal(false);
    let stack_open = signal(false);
    let pushed_detail = signal(false);
    let current_detent = signal("Medium".to_string());
    let dialog_answer = signal("尚未触发".to_string());

    let mode_desc = if ui::native_sheet_uses_platform_modal() {
        "当前平台为 iOS：使用系统原生 UISheetPresentationController（支持 PageSheet / FormSheet、多档位停靠与内部导航栈）。"
    } else {
        "当前平台无系统原生 Sheet：自动回退为通用的 nsh-longbridge::Sheet（底部弹出、背景遮罩、抓手与下滑关闭）。"
    };

    view()
        .gap_4()
        .child(
            section_desc("平台自适应说明", mode_desc).child(
                ui::card_content().child(
                    row()
                        .child(
                            ui::badge()
                                .variant(ui::BadgeVariant::Secondary)
                                .child(if ui::native_sheet_uses_platform_modal() {
                                    "iOS 原生 Sheet"
                                } else {
                                    "通用 Sheet 自动回退"
                                }),
                        )
                        .child(text(move || format!("最近档位：{}", current_detent.get()))),
                ),
            ),
        )
        .child(
            section_desc(
                "基础模态形态（PageSheet / FormSheet）",
                "支持多档位（Medium / 85%）拖动切换，在非 iOS 平台自动以通用底部 Sheet 呈现。",
            )
            .child(
                ui::card_content()
                    .gap_3()
                    .child(
                        row()
                            .child(
                                ui::button()
                                    .on_press(move |_: &_| page_open.set(true))
                                    .child("打开 NativeSheet"),
                            )
                            .child(
                                ui::button()
                                    .variant(ui::ButtonVariant::Outline)
                                    .on_press(move |_: &_| form_open.set(true))
                                    .child("打开 FormSheet"),
                            ),
                    )
                    .child(
                        ui::native_sheet()
                            .open(page_open)
                            .detents(vec![
                                SheetDetent::Medium,
                                SheetDetent::Fraction(Percentage(0.85)),
                            ])
                            .on_detent_change(move |d: &SheetDetent| {
                                current_detent.set(match d {
                                    SheetDetent::Medium => "Medium".into(),
                                    SheetDetent::Large => "Large".into(),
                                    SheetDetent::Fraction(f) => format!("{:.0}%", f.0 * 100.),
                                    SheetDetent::Height(h) => format!("{:.0}pt", h.0),
                                });
                            })
                            .on_open_change(move |open: &bool| page_open.set(*open))
                            .child(
                                view()
                                    .flex_1()
                                    .p_4()
                                    .gap_3()
                                    .bg(|| theme().background)
                                    .text_color(|| theme().foreground)
                                    .child(text("原生 PageSheet 内容").text_size(px(18.)))
                                    .child(note(
                                        "iOS 上可上下拖动切换 Medium / 85% 档位或下拉关闭；其他平台自动使用通用底部 Sheet。",
                                    ))
                                    .child(
                                        row()
                                            .child(
                                                ui::button()
                                                    .variant(ui::ButtonVariant::Secondary)
                                                    .size(ui::Size::Sm)
                                                    .on_press(move |_: &_| {
                                                        spawn(async move {
                                                            let answer = ui::native_dialog()
                                                                .title("NativeSheet 内弹窗")
                                                                .description("验证在 NativeSheet 之上弹出系统弹窗。")
                                                                .cancel("cancel", "取消")
                                                                .action("ok", "确认")
                                                                .show()
                                                                .await;
                                                            dialog_answer.set(format!("{answer:?}"));
                                                        });
                                                    })
                                                    .child("弹出 NativeDialog"),
                                            )
                                            .child(
                                                ui::button()
                                                    .variant(ui::ButtonVariant::Outline)
                                                    .size(ui::Size::Sm)
                                                    .on_press(move |_: &_| page_open.set(false))
                                                    .child("关闭"),
                                            ),
                                    )
                                    .child(note(move || {
                                        format!("Sheet 内弹窗结果：{}", dialog_answer.get())
                                    })),
                            ),
                    )
                    .child(
                        ui::native_sheet()
                            .open(form_open)
                            .form(true)
                            .on_open_change(move |open: &bool| form_open.set(*open))
                            .child(
                                view()
                                    .flex_1()
                                    .p_4()
                                    .gap_3()
                                    .bg(|| theme().background)
                                    .text_color(|| theme().foreground)
                                    .child(text("原生 FormSheet 内容").text_size(px(18.)))
                                    .child(note(
                                        "iPad / 大屏以居中表单形态展示；非 iOS 平台回退为通用底部 Sheet。",
                                    ))
                                    .child(
                                        ui::button()
                                            .variant(ui::ButtonVariant::Outline)
                                            .on_press(move |_: &_| form_open.set(false))
                                            .child("关闭"),
                                    ),
                            ),
                    ),
            ),
        )
        .child(
            section_desc(
                "嵌套导航栈（NativeSheet + nav_stack）",
                "在 NativeSheet 中承载多级导航，顶部使用原生 UIBarButtonItem 关闭按钮与透明滚动边缘标题栏。",
            )
            .child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::button()
                            .variant(ui::ButtonVariant::Secondary)
                            .on_press(move |_: &_| {
                                pushed_detail.set(false);
                                stack_open.set(true);
                            })
                            .child("打开带导航栈的 NativeSheet"),
                    )
                    .child(
                        ui::native_sheet()
                            .open(stack_open)
                            .detents(vec![SheetDetent::Fraction(Percentage(0.85))])
                            .on_open_change(move |open: &bool| {
                                stack_open.set(*open);
                                if !*open {
                                    pushed_detail.set(false);
                                }
                            })
                            .child(
                                nsh_base::nav_stack()
                                    .flex_1()
                                    .child(
                                        nsh_base::nav_page()
                                            .key("demo-sheet-root")
                                            .title("NativeSheet 首页")
                                            .header_transparent(true)
                                            .header_background_on_scroll(true)
                                            .header_style_with(|s| s.tint_color(|| theme().primary))
                                            .header_right_items(vec![HeaderItem::new("关闭")
                                                .on_press(move || stack_open.set(false))])
                                            .header(desktop_nav_header(
                                                "NativeSheet 首页",
                                                None::<fn()>,
                                                Some(
                                                    ui::button()
                                                        .variant(ui::ButtonVariant::Ghost)
                                                        .size(ui::Size::Sm)
                                                        .on_press(move |_: &_| {
                                                            stack_open.set(false)
                                                        })
                                                        .child("关闭")
                                                        .into_element(),
                                                ),
                                            ))
                                            .child(super::detail_scroll(
                                                "支持在 Sheet 内继续推入二级页面",
                                                section("二级页面跳转").child(
                                                    ui::card_content().gap_3().child(
                                                        ui::button()
                                                            .on_press(move |_: &_| {
                                                                pushed_detail.set(true)
                                                            })
                                                            .child("进入二级详情页"),
                                                    ),
                                                ),
                                            )),
                                    )
                                    .child(when(pushed_detail, move || {
                                        nsh_base::nav_page()
                                            .key("demo-sheet-detail")
                                            .title("二级详情")
                                            .header_transparent(true)
                                            .header_background_on_scroll(true)
                                            .header_style_with(|s| s.tint_color(|| theme().primary))
                                            .on_dismiss(move || pushed_detail.set(false))
                                            .header(desktop_nav_header(
                                                "二级详情",
                                                Some(move || pushed_detail.set(false)),
                                                None,
                                            ))
                                            .child(super::detail_scroll(
                                                "左滑或点按左上角返回上一层",
                                                section("Sheet 内二级页").child(
                                                    ui::card_content()
                                                        .gap_3()
                                                        .child(note(
                                                            "该页面位于 NativeSheet 内的独立 nav_stack。",
                                                        ))
                                                        .child(
                                                            ui::button()
                                                                .variant(ui::ButtonVariant::Outline)
                                                                .on_press(move |_: &_| {
                                                                    pushed_detail.set(false)
                                                                })
                                                                .child("返回上一页"),
                                                        ),
                                                ),
                                            ))
                                    })),
                            ),
                    ),
            ),
        )
}

#[component]
fn GlassEffectPage(cx: Scope<NoEvent>) -> impl IntoElement {
    let style_idx = signal(0usize);
    let interactive = signal(true);
    let playing = signal(false);
    let last = signal("尚未操作".to_string());

    let kind =
        move || [GlassEffect::Regular, GlassEffect::Clear, GlassEffect::None][style_idx.get()];

    view()
        .flex_1()
        .relative()
        .bg(page_bg)
        .child(
            scroll()
                .flex_1()
                .content_inset(move || {
                    let insets = cx.insets();
                    EdgeInsets {
                        top: insets.top,
                        right: px(0.),
                        bottom: insets.bottom,
                        left: px(0.),
                    }
                })
                .child(
                    view()
                        .pt(px(12.))
                        .pb(px(132.))
                        .pl(move || cx.insets().left + px(16.))
                        .pr(move || cx.insets().right + px(16.))
                        .gap_4()
                        .child(note(
                            "GlassEffect 示例 · 滚动下方色块并切换材质观察液态玻璃透视效果",
                        ))
                        .child(
                            section("iOS 26 液态玻璃（UIGlassEffect）").child(
                                ui::card_content()
                                    .gap_3()
                                    .child(note(if ui::ios_glass_available() {
                                        "当前设备支持 Liquid Glass 原生材质。"
                                    } else {
                                        "当前平台不支持 UIGlassEffect，已自动降级为卡片表面。"
                                    }))
                                    .child(
                                        row()
                                            .child(
                                                ui::button()
                                                    .variant(ui::ButtonVariant::Outline)
                                                    .size(ui::Size::Sm)
                                                    .on_press(move |_: &_| style_idx.set(0))
                                                    .child("Regular"),
                                            )
                                            .child(
                                                ui::button()
                                                    .variant(ui::ButtonVariant::Outline)
                                                    .size(ui::Size::Sm)
                                                    .on_press(move |_: &_| style_idx.set(1))
                                                    .child("Clear"),
                                            )
                                            .child(
                                                ui::button()
                                                    .variant(ui::ButtonVariant::Outline)
                                                    .size(ui::Size::Sm)
                                                    .on_press(move |_: &_| style_idx.set(2))
                                                    .child("None"),
                                            ),
                                    )
                                    .child(
                                        ui::switch()
                                            .checked(interactive)
                                            .on_change(move |v: &bool| interactive.set(*v))
                                            .child("可交互玻璃（interactive）"),
                                    )
                                    .child(text(move || format!("最近操作：{}", last.get()))),
                            ),
                        )
                        .child(
                            section("背景对比内容").child(ui::card_content().gap_2().children(
                                (1..=8).map(|i| {
                                    view()
                                        .p_3()
                                        .rounded(px(10.))
                                        .bg(if i % 2 == 0 {
                                            rgb(0x2563eb).opacity(0.16)
                                        } else {
                                            rgb(0xdb2777).opacity(0.16)
                                        })
                                        .child(text(format!("滚动对比色块 {i}")))
                                }),
                            )),
                        ),
                ),
        )
        .child(
            view()
                .absolute()
                .left(px(16.))
                .right(px(16.))
                .bottom(move || cx.insets().bottom + px(16.))
                .child(dynamic(move || {
                    ui::glass_effect(kind(), interactive.get())
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .px_4()
                        .py_3()
                        .gap_2()
                        .child(text("悬浮玻璃控制栏"))
                        .child(
                            row()
                                .child(ui::system_button_with_size(
                                    if playing.get() { "暂停" } else { "播放" },
                                    ui::SystemButtonStyle::Glass,
                                    false,
                                    (84., 40.),
                                    Some(if playing.get() {
                                        "pause.fill"
                                    } else {
                                        "play.fill"
                                    }),
                                    move || {
                                        let next = !playing.get();
                                        playing.set(next);
                                        last.set(if next { "暂停" } else { "播放" }.into());
                                    },
                                ))
                                .child(ui::system_button_with_size(
                                    "收藏",
                                    ui::SystemButtonStyle::ProminentGlass,
                                    false,
                                    (84., 40.),
                                    Some("heart.fill"),
                                    move || last.set("已收藏".into()),
                                )),
                        )
                })),
        )
}

pub(super) fn glass_effect() -> impl IntoElement {
    glass_effect_page().flex_1()
}

/// 嵌入在「组件总览」中的内联液态玻璃预览（不含外层 `scroll()` 与底部悬浮遮罩）。
pub(super) fn glass_effect_inline() -> impl IntoElement {
    let style_idx = signal(0usize);
    let interactive = signal(true);
    let kind =
        move || [GlassEffect::Regular, GlassEffect::Clear, GlassEffect::None][style_idx.get()];

    section("iOS 26 液态玻璃（UIGlassEffect）").child(
        ui::card_content()
            .gap_3()
            .child(note(if ui::ios_glass_available() {
                "当前设备支持 Liquid Glass 原生材质。"
            } else {
                "当前平台不支持 UIGlassEffect，已自动降级为卡片表面。"
            }))
            .child(
                row()
                    .child(
                        ui::button()
                            .variant(ui::ButtonVariant::Outline)
                            .size(ui::Size::Sm)
                            .on_press(move |_: &_| style_idx.set(0))
                            .child("Regular"),
                    )
                    .child(
                        ui::button()
                            .variant(ui::ButtonVariant::Outline)
                            .size(ui::Size::Sm)
                            .on_press(move |_: &_| style_idx.set(1))
                            .child("Clear"),
                    )
                    .child(
                        ui::button()
                            .variant(ui::ButtonVariant::Outline)
                            .size(ui::Size::Sm)
                            .on_press(move |_: &_| style_idx.set(2))
                            .child("None"),
                    ),
            )
            .child(
                ui::switch()
                    .checked(interactive)
                    .on_change(move |v: &bool| interactive.set(*v))
                    .child("可交互玻璃（interactive）"),
            )
            .child(dynamic(move || {
                ui::glass_effect(kind(), interactive.get())
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px_4()
                    .py_3()
                    .child(text("内联液态玻璃表面预览"))
            })),
    )
}

pub(super) fn color_picker() -> impl IntoElement {
    let value = signal(ui::hex_to_hsla(0x3b82f6));

    let mut swatches = row();
    for hex in ui::DEFAULT_SWATCHES {
        swatches = swatches.child(
            ui::color_swatch()
                .color(Some(ui::hex_to_hsla(hex)))
                .accessibility_label(format!("#{hex:06x}")),
        );
    }

    view()
        .gap_4()
        .child(
            section("ColorPicker（遵循 nsh-longbridge 令牌）").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        row()
                            .child(dynamic(move || {
                                ui::color_dot(ui::hsla_to_hex(value.get()), 24.)
                            }))
                            .child(text(move || {
                                format!("当前颜色：#{:06x}", ui::hsla_to_hex(value.get()))
                            })),
                    )
                    .child(
                        ui::color_picker()
                            .value(move || Some(value.get()))
                            .on_change(move |event: &ColorPickerEvent| {
                                if let ColorPickerEvent::Change(v, _) = event {
                                    value.set(*v);
                                }
                            })
                            .child(
                                ui::color_area()
                                    .h(px(220.))
                                    .accessibility_label("饱和度和亮度"),
                            )
                            .child(ui::color_slider(ColorChannel::Hue).accessibility_label("色相"))
                            .child(
                                ui::color_slider(ColorChannel::Brightness)
                                    .accessibility_label("亮度"),
                            )
                            .child(
                                ui::color_slider(ColorChannel::Alpha).accessibility_label("透明度"),
                            )
                            .child(ui::color_field(ColorFormat::Hex))
                            .child(swatches),
                    ),
            ),
        )
        .child(
            section("紧凑 Popover 取色（可嵌入 NativeList）").child(
                ui::card_content().gap_3().child(
                    ui::popover()
                        .trigger(
                            ui::button().variant(ui::ButtonVariant::Outline).child(
                                row()
                                    .child(dynamic(move || {
                                        ui::color_dot(ui::hsla_to_hex(value.get()), 14.)
                                    }))
                                    .child(text(move || {
                                        format!("选择颜色 #{:06x}", ui::hsla_to_hex(value.get()))
                                    })),
                            ),
                        )
                        .child(view().w(px(260.)).child(ui::color_picker_panel(
                            move || value.get(),
                            move |next| value.set(next),
                        ))),
                ),
            ),
        )
}

pub(super) fn link() -> impl IntoElement {
    let count = signal(0u32);
    view().gap_4().child(
        section("Link 文本超链接").child(
            ui::card_content()
                .gap_3()
                .child(note(
                    "基于 `nsh_base::link()` 保留系统链接与无障碍语义，使用主题主色。",
                ))
                .child(
                    row()
                        .child(
                            ui::link()
                                .on_press(move || count.update(|n| *n += 1))
                                .child(text("查看文档")),
                        )
                        .child(
                            ui::link()
                                .text_size(px(13.))
                                .on_press(move || count.update(|n| *n += 1))
                                .child(text("小号链接")),
                        )
                        .child(
                            ui::link()
                                .disabled(true)
                                .on_press(move || count.update(|n| *n += 1))
                                .child(text("禁用链接")),
                        ),
                )
                .child(text(move || format!("已触发 {} 次", count.get()))),
        ),
    )
}

pub(super) fn search_field() -> impl IntoElement {
    let query = signal(String::new());
    let submitted = signal("尚未提交".to_string());
    let cleared = signal(0u32);

    view().gap_4().child(
        section("SearchField（InputGroup 预设）").child(
            ui::card_content()
                .gap_3()
                .child(note(
                    "由 `nsh-longbridge::InputGroup` 组合前置搜索图标与清除按钮。",
                ))
                .child(ui::search_field(
                    query,
                    "搜索组件或文章…",
                    move |v| submitted.set(v),
                    move || cleared.update(|n| *n += 1),
                ))
                .child(text(move || {
                    format!(
                        "当前输入：{} · 最近提交：{} · 已清除 {} 次",
                        query.get(),
                        submitted.get(),
                        cleared.get()
                    )
                })),
        ),
    )
}
