//! 本库保留的核心原生与扩展组件示例：
//! `NativeList`、`NativeDialog`、`NativeSheet`、`GlassEffect`、`ColorPicker`、`Link`、`SearchField`。

use super::{desktop_nav_header, note, page_bg, row, section, section_desc};
use crate::{
    theme::theme,
    ui::{self, GlassEffect, ListAction, ListModel, ListRow as Row, ListSection as Section},
};
use nsh_base::{ColorChannel, ColorFormat, ColorPickerEvent};
use nsh_core::{
    element::{header::HeaderItem, platform_name},
    prelude::*,
};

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

const GLASS_STYLES: [GlassEffect; 3] =
    [GlassEffect::Regular, GlassEffect::Clear, GlassEffect::None];
const GLASS_STYLE_KEYS: [&str; 3] = ["regular", "clear", "none"];
const GLASS_STYLE_LABELS: [&str; 3] = ["Regular", "Clear", "None"];
const GLASS_TINT_LABELS: [&str; 6] = ["无", "主色", "海洋蓝", "樱花粉", "翡翠绿", "琥珀橙"];
const GLASS_TINT_ALPHAS: [f32; 3] = [0.18, 0.32, 0.50];
const GLASS_RADIUS_VALUES: [f32; 2] = [16., 24.];
const GLASS_RADIUS_LABELS: [&str; 3] = ["16pt", "24pt", "胶囊"];

fn glass_tint_base(idx: usize) -> Option<AdaptiveColor> {
    match idx {
        1 => Some(theme().primary),
        2 => Some(rgb(0x0ea5e9).into()),
        3 => Some(rgb(0xec4899).into()),
        4 => Some(rgb(0x10b981).into()),
        5 => Some(rgb(0xf59e0b).into()),
        _ => None,
    }
}

fn glass_tint_color(idx: usize, alpha_idx: usize) -> Option<AdaptiveColor> {
    let alpha = GLASS_TINT_ALPHAS[alpha_idx.min(GLASS_TINT_ALPHAS.len() - 1)];
    glass_tint_base(idx).map(|c| c.opacity(alpha))
}

fn apply_glass_surface(
    style: GlassEffect,
    interactive: bool,
    tint_idx: usize,
    alpha_idx: usize,
    radius_idx: usize,
    force_capsule: bool,
) -> View {
    let base = ui::glass_effect(style, interactive);
    let shaped = if force_capsule || radius_idx == 2 {
        base.rounded_full()
    } else {
        base.rounded(px(GLASS_RADIUS_VALUES[radius_idx.min(1)]))
    };
    if style == GlassEffect::None {
        return shaped;
    }
    let tint = glass_tint_color(tint_idx, alpha_idx);
    if ui::ios_glass_available() {
        shaped.glass_tint_color(tint)
    } else if let Some(color) = tint {
        let base_color = glass_tint_base(tint_idx).unwrap_or(color);
        shaped
            .bg(color)
            .border_1()
            .border_color(base_color.opacity(0.45))
    } else {
        shaped
    }
}

fn glass_backdrop_layers() -> View {
    view()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .bg(rgb(0x0f172a))
        .child(
            view()
                .absolute()
                .top(px(-28.))
                .left(px(-20.))
                .size(px(160.))
                .rounded_full()
                .bg(rgb(0xec4899).opacity(0.75)),
        )
        .child(
            view()
                .absolute()
                .top(px(10.))
                .right(px(-24.))
                .size(px(170.))
                .rounded_full()
                .bg(rgb(0x0ea5e9).opacity(0.75)),
        )
        .child(
            view()
                .absolute()
                .bottom(px(-32.))
                .left(px(88.))
                .size(px(150.))
                .rounded_full()
                .bg(rgb(0x10b981).opacity(0.72)),
        )
        .child(
            view()
                .flex_row()
                .justify_between()
                .px_4()
                .pt(px(10.))
                .child(
                    text("LIQUID GLASS")
                        .text_size(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(0xffffff).opacity(0.8)),
                )
                .child(
                    text("REFRACTION")
                        .text_size(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(0xfde68a).opacity(0.9)),
                ),
        )
}

fn glass_contrast_cards() -> impl IntoElement {
    let cards: [(&str, &str, &str, u32, u32); 6] = [
        (
            "极光青蓝",
            "观察高饱和冷色在 Regular 与 Clear 下的模糊差异",
            "冷色对比",
            0x0284c7,
            0x38bdf8,
        ),
        (
            "落日玫红",
            "滚动经过悬浮工具栏时可对比 tint 着色叠加效果",
            "暖色对比",
            0xbe185d,
            0xf472b6,
        ),
        (
            "翡翠森林",
            "浅色与深色背景下都能保留玻璃高光与边缘折射",
            "高对比",
            0x047857,
            0x34d399,
        ),
        (
            "琥珀金橙",
            "切换 16pt / 24pt / 胶囊观察圆角轮廓过渡",
            "暖金层次",
            0xb45309,
            0xfbbf24,
        ),
        (
            "午夜靛蓝",
            "模拟深色媒体封面经过悬浮控制栏底部",
            "深色背景",
            0x312e81,
            0x818cf8,
        ),
        (
            "极简浅灰",
            "用于观察浅色文本与浅色背景叠加时的可读性",
            "浅色对比",
            0xe2e8f0,
            0x94a3b8,
        ),
    ];
    ui::card_content()
        .gap_3()
        .children(cards.into_iter().enumerate().map(
            |(i, (title, desc, tag, base_hex, accent_hex))| {
                let light = base_hex == 0xe2e8f0;
                let fg = if light { rgb(0x0f172a) } else { rgb(0xffffff) };
                let sub_fg = if light {
                    rgb(0x334155)
                } else {
                    rgb(0xffffff).opacity(0.84)
                };
                view()
                    .relative()
                    .overflow_hidden()
                    .rounded(px(14.))
                    .bg(rgb(base_hex))
                    .p_4()
                    .gap_2()
                    .child(
                        view()
                            .absolute()
                            .right(px(-20.))
                            .bottom(px(-28.))
                            .size(px(96.))
                            .rounded_full()
                            .bg(rgb(accent_hex).opacity(0.55)),
                    )
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                text(format!("{}. {title}", i + 1))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(fg),
                            )
                            .child(
                                view()
                                    .rounded_full()
                                    .px_2()
                                    .py(px(2.))
                                    .bg(if light {
                                        rgb(0x0f172a).opacity(0.1)
                                    } else {
                                        rgb(0xffffff).opacity(0.22)
                                    })
                                    .child(text(tag).text_size(px(11.)).text_color(fg)),
                            ),
                    )
                    .child(text(desc).text_size(px(13.)).text_color(sub_fg))
            },
        ))
}

#[component]
fn GlassEffectPage(cx: Scope<NoEvent>) -> impl IntoElement {
    let preview_mode = signal(SharedString::from("bottom"));
    let control_tab = signal(SharedString::from("material"));
    let style_idx = signal(0usize);
    let interactive = signal(true);
    let tint_idx = signal(0usize);
    let tint_alpha_idx = signal(1usize);
    let radius_idx = signal(1usize);
    let playing = signal(false);
    let last = signal("尚未操作".to_string());

    let available = ui::ios_glass_available();
    let kind = move || GLASS_STYLES[style_idx.get().min(2)];
    let style_summary = move || {
        let style_label = GLASS_STYLE_LABELS[style_idx.get().min(2)];
        let interact = if interactive.get() {
            "可交互"
        } else {
            "静态"
        };
        let tint_label = if tint_idx.get() == 0 {
            "无 tint"
        } else {
            GLASS_TINT_LABELS[tint_idx.get().min(GLASS_TINT_LABELS.len() - 1)]
        };
        let radius_label = GLASS_RADIUS_LABELS[radius_idx.get().min(2)];
        format!("{style_label} · {interact} · {tint_label} · {radius_label}")
    };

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
                        .pt(move || {
                            if preview_mode.get().as_ref() == "top" {
                                px(92.)
                            } else {
                                px(12.)
                            }
                        })
                        .pb(move || {
                            if preview_mode.get().as_ref() == "hidden" {
                                px(32.)
                            } else {
                                px(132.)
                            }
                        })
                        .pl(move || cx.insets().left + px(16.))
                        .pr(move || cx.insets().right + px(16.))
                        .gap_4()
                        .child(note(
                            "切换预览模式、材质与 tintColor，并滚动下方高对比卡片观察液态玻璃折射效果。",
                        ))
                        .child(
                            section("预览与环境状态").child(
                                ui::card_content()
                                    .gap_3()
                                    .child(
                                        view()
                                            .flex_row()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_2()
                                            .child(
                                                ui::badge()
                                                    .variant(if available {
                                                        ui::BadgeVariant::Default
                                                    } else {
                                                        ui::BadgeVariant::Secondary
                                                    })
                                                    .child(if available {
                                                        "Liquid Glass 可用"
                                                    } else {
                                                        "降级卡片表面"
                                                    }),
                                            )
                                            .child(
                                                ui::badge()
                                                    .variant(ui::BadgeVariant::Outline)
                                                    .child(format!("平台：{}", platform_name())),
                                            )
                                            .child(
                                                ui::badge()
                                                    .variant(ui::BadgeVariant::Outline)
                                                    .child(if available {
                                                        "API：UIGlassEffect"
                                                    } else {
                                                        "API：Fallback"
                                                    }),
                                            ),
                                    )
                                    .child(
                                        ui::tabs()
                                            .value(move || Some(preview_mode.get()))
                                            .on_change(move |v: &SharedString| {
                                                preview_mode.set(v.clone())
                                            })
                                            .child(
                                                ui::tabs_list()
                                                    .child(
                                                        ui::tabs_trigger()
                                                            .value("bottom")
                                                            .child("底栏"),
                                                    )
                                                    .child(
                                                        ui::tabs_trigger()
                                                            .value("top")
                                                            .child("顶栏"),
                                                    )
                                                    .child(
                                                        ui::tabs_trigger()
                                                            .value("capsule")
                                                            .child("胶囊组"),
                                                    )
                                                    .child(
                                                        ui::tabs_trigger()
                                                            .value("hidden")
                                                            .child("隐藏"),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        view()
                                            .gap_1()
                                            .child(
                                                text(move || {
                                                    format!("当前配置：{}", style_summary())
                                                })
                                                .text_size(px(13.))
                                                .text_color(|| theme().muted_foreground),
                                            )
                                            .child(
                                                text(move || {
                                                    format!("最近操作：{}", last.get())
                                                })
                                                .text_size(px(13.))
                                                .font_weight(FontWeight::MEDIUM),
                                            ),
                                    ),
                            ),
                        )
                        .child(
                            section("材质与外观").child(
                                ui::card_content().gap_3().child(
                                    ui::tabs()
                                        .value(move || Some(control_tab.get()))
                                        .on_change(move |v: &SharedString| {
                                            control_tab.set(v.clone())
                                        })
                                        .child(
                                            ui::tabs_list()
                                                .variant(ui::TabsVariant::Line)
                                                .child(
                                                    ui::tabs_trigger()
                                                        .value("material")
                                                        .child("材质"),
                                                )
                                                .child(
                                                    ui::tabs_trigger()
                                                        .value("tint")
                                                        .child("着色"),
                                                )
                                                .child(
                                                    ui::tabs_trigger()
                                                        .value("shape")
                                                        .child("形状"),
                                                ),
                                        )
                                        .child(
                                            ui::tabs_content().value("material").child(
                                                view()
                                                    .pt_2()
                                                    .gap_3()
                                                    .child(
                                                        ui::toggle_group()
                                                            .variant(ui::ToggleVariant::Outline)
                                                            .size(ui::Size::Sm)
                                                            .value(move || {
                                                                Some(vec![SharedString::from(
                                                                    GLASS_STYLE_KEYS[style_idx
                                                                        .get()
                                                                        .min(2)],
                                                                )])
                                                            })
                                                            .on_change(
                                                                move |v: &Vec<SharedString>| {
                                                                    if let Some(first) = v.first()
                                                                        && let Some(idx) =
                                                                            GLASS_STYLE_KEYS
                                                                                .iter()
                                                                                .position(|k| {
                                                                                    *k == first
                                                                                        .as_ref()
                                                                                })
                                                                    {
                                                                        style_idx.set(idx);
                                                                    }
                                                                },
                                                            )
                                                            .accessibility_label("玻璃材质")
                                                            .child(
                                                                ui::toggle_group_item()
                                                                    .value("regular")
                                                                    .child("Regular"),
                                                            )
                                                            .child(
                                                                ui::toggle_group_item()
                                                                    .value("clear")
                                                                    .child("Clear"),
                                                            )
                                                            .child(
                                                                ui::toggle_group_item()
                                                                    .value("none")
                                                                    .child("None"),
                                                            ),
                                                    )
                                                    .child(
                                                        ui::switch()
                                                            .checked(interactive)
                                                            .on_change(move |v: &bool| {
                                                                interactive.set(*v)
                                                            })
                                                            .child("可交互玻璃（interactive）"),
                                                    )
                                                    .child(text(move || match style_idx.get() {
                                                        0 => "Regular：标准磨砂液态玻璃，兼顾透视与文本可读性。",
                                                        1 => "Clear：高透亮玻璃材质，更突出背景色彩与折射。",
                                                        _ => "None：关闭玻璃材质，仅保留普通透明容器。",
                                                    }).text_size(px(12.)).text_color(|| theme().muted_foreground)),
                                            ),
                                        )
                                        .child(
                                            ui::tabs_content().value("tint").child(
                                                view()
                                                    .pt_2()
                                                    .gap_3()
                                                    .child(
                                                        view()
                                                            .flex_row()
                                                            .flex_wrap()
                                                            .gap_2()
                                                            .children((0..GLASS_TINT_LABELS.len()).map(|idx| {
                                                                let label = GLASS_TINT_LABELS[idx];
                                                                let swatch = glass_tint_base(idx);
                                                                view()
                                                                    .flex_row()
                                                                    .items_center()
                                                                    .gap_1()
                                                                    .px_3()
                                                                    .py(px(6.))
                                                                    .rounded_full()
                                                                    .border_1()
                                                                    .border_color(move || {
                                                                        if tint_idx.get() == idx {
                                                                            theme().primary
                                                                        } else {
                                                                            theme().border
                                                                        }
                                                                    })
                                                                    .bg(move || {
                                                                        if tint_idx.get() == idx {
                                                                            theme().primary.opacity(0.12)
                                                                        } else {
                                                                            theme().background
                                                                        }
                                                                    })
                                                                    .on_press(move |_: &()| tint_idx.set(idx))
                                                                    .child(
                                                                        view()
                                                                            .size(px(12.))
                                                                            .rounded_full()
                                                                            .border_1()
                                                                            .border_color(|| theme().border)
                                                                            .bg(move || {
                                                                                swatch.unwrap_or_else(|| {
                                                                                    theme().background
                                                                                })
                                                                            }),
                                                                    )
                                                                    .child(text(label).text_size(px(13.)))
                                                            })),
                                                    )
                                                    .child(
                                                        ui::toggle_group()
                                                            .variant(ui::ToggleVariant::Outline)
                                                            .size(ui::Size::Sm)
                                                            .value(move || {
                                                                Some(vec![SharedString::from(
                                                                    match tint_alpha_idx.get() {
                                                                        0 => "light",
                                                                        1 => "medium",
                                                                        _ => "strong",
                                                                    },
                                                                )])
                                                            })
                                                            .on_change(
                                                                move |v: &Vec<SharedString>| {
                                                                    if let Some(first) = v.first() {
                                                                        tint_alpha_idx.set(
                                                                            match first.as_ref() {
                                                                                "light" => 0,
                                                                                "medium" => 1,
                                                                                _ => 2,
                                                                            },
                                                                        );
                                                                    }
                                                                },
                                                            )
                                                            .accessibility_label("着色浓度")
                                                            .child(
                                                                ui::toggle_group_item()
                                                                    .value("light")
                                                                    .child("浅 18%"),
                                                            )
                                                            .child(
                                                                ui::toggle_group_item()
                                                                    .value("medium")
                                                                    .child("中 32%"),
                                                            )
                                                            .child(
                                                                ui::toggle_group_item()
                                                                    .value("strong")
                                                                    .child("强 50%"),
                                                            ),
                                                    )
                                                    .child(note(
                                                        "tintColor 通过 NSH .glass_tint_color() 实时传入原生 UIGlassEffect；材质为 None 时不生效。",
                                                    )),
                                            ),
                                        )
                                        .child(
                                            ui::tabs_content().value("shape").child(
                                                view()
                                                    .pt_2()
                                                    .gap_3()
                                                    .child(
                                                        ui::toggle_group()
                                                            .variant(ui::ToggleVariant::Outline)
                                                            .size(ui::Size::Sm)
                                                            .value(move || {
                                                                Some(vec![SharedString::from(
                                                                    match radius_idx.get() {
                                                                        0 => "r16",
                                                                        1 => "r24",
                                                                        _ => "pill",
                                                                    },
                                                                )])
                                                            })
                                                            .on_change(
                                                                move |v: &Vec<SharedString>| {
                                                                    if let Some(first) = v.first() {
                                                                        radius_idx.set(
                                                                            match first.as_ref() {
                                                                                "r16" => 0,
                                                                                "r24" => 1,
                                                                                _ => 2,
                                                                            },
                                                                        );
                                                                    }
                                                                },
                                                            )
                                                            .accessibility_label("玻璃圆角")
                                                            .child(
                                                                ui::toggle_group_item()
                                                                    .value("r16")
                                                                    .child("16pt"),
                                                            )
                                                            .child(
                                                                ui::toggle_group_item()
                                                                    .value("r24")
                                                                    .child("24pt"),
                                                            )
                                                            .child(
                                                                ui::toggle_group_item()
                                                                    .value("pill")
                                                                    .child("胶囊"),
                                                            ),
                                                    )
                                                    .child(note(
                                                        "iOS 26 通过 UICornerConfiguration 同步玻璃圆角，按压交互形变时保持同心边缘。",
                                                    )),
                                            ),
                                        ),
                                ),
                            ),
                        )
                        .child(
                            section("内联材质预览").child(
                                view()
                                    .relative()
                                    .overflow_hidden()
                                    .rounded(px(18.))
                                    .h(px(148.))
                                    .items_center()
                                    .justify_center()
                                    .px_4()
                                    .child(glass_backdrop_layers())
                                    .child(dynamic(move || {
                                        apply_glass_surface(
                                            kind(),
                                            interactive.get(),
                                            tint_idx.get(),
                                            tint_alpha_idx.get(),
                                            radius_idx.get(),
                                            false,
                                        )
                                        .w_full()
                                        .px_4()
                                        .py_3()
                                        .gap_1()
                                        .child(
                                            text(format!(
                                                "内联 {} 玻璃预览",
                                                GLASS_STYLE_LABELS[style_idx.get().min(2)]
                                            ))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(if kind() == GlassEffect::None {
                                                AdaptiveColor::from(rgb(0xffffff))
                                            } else {
                                                theme().foreground
                                            }),
                                        )
                                        .child(
                                            text(style_summary())
                                                .text_size(px(12.))
                                                .text_color(if kind() == GlassEffect::None {
                                                    AdaptiveColor::from(rgb(0xffffff).opacity(0.85))
                                                } else {
                                                    theme().muted_foreground
                                                }),
                                        )
                                    })),
                            ),
                        )
                        .child(section("滚动背景对比内容").child(glass_contrast_cards())),
                ),
        )
        .child(dynamic(move || {
            let mode = preview_mode.get();
            if mode.as_ref() == "hidden" {
                return view();
            }
            let is_top = mode.as_ref() == "top";
            let is_capsule = mode.as_ref() == "capsule";

            let play_btn = ui::system_button_with_size(
                if playing.get() { "暂停" } else { "播放" },
                ui::SystemButtonStyle::Glass,
                false,
                (96., 40.),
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
            );
            let fav_btn = ui::system_button_with_size(
                "收藏",
                ui::SystemButtonStyle::ProminentGlass,
                false,
                (96., 40.),
                Some("heart.fill"),
                move || last.set("已收藏".into()),
            );

            let surface = apply_glass_surface(
                kind(),
                interactive.get(),
                tint_idx.get(),
                tint_alpha_idx.get(),
                radius_idx.get(),
                is_capsule,
            );

            let bar = if is_capsule {
                surface
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .px_3()
                    .py_2()
                    .gap_2()
                    .child(play_btn)
                    .child(fav_btn)
            } else {
                surface
                    .w_full()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px_4()
                    .py_3()
                    .gap_2()
                    .child(
                        view()
                            .flex_1()
                            .min_w_0()
                            .child(
                                text(if is_top { "顶部控制栏" } else { "悬浮控制栏" })
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_size(px(14.)),
                            )
                            .child(
                                text(GLASS_STYLE_LABELS[style_idx.get().min(2)])
                                    .text_size(px(11.))
                                    .text_color(|| theme().muted_foreground),
                            ),
                    )
                    .child(row().gap_2().child(play_btn).child(fav_btn))
            };

            let container = view().absolute().left(px(16.)).right(px(16.));
            let positioned = if is_top {
                container.top(move || cx.insets().top + px(8.))
            } else {
                container.bottom(move || cx.insets().bottom + px(16.))
            };
            if is_capsule {
                positioned.items_center().child(bar)
            } else {
                positioned.child(bar)
            }
        }))
}

pub(super) fn glass_effect() -> impl IntoElement {
    glass_effect_page().flex_1()
}

/// 嵌入在「组件总览」中的内联液态玻璃预览（不含外层 `scroll()` 与底部悬浮遮罩）。
pub(super) fn glass_effect_inline() -> impl IntoElement {
    let style_idx = signal(0usize);
    let interactive = signal(true);
    let kind = move || GLASS_STYLES[style_idx.get().min(2)];

    section("iOS 26 液态玻璃（UIGlassEffect）").child(
        ui::card_content()
            .gap_3()
            .child(note(if ui::ios_glass_available() {
                "当前设备支持 Liquid Glass 原生材质。"
            } else {
                "当前平台不支持 UIGlassEffect，已自动降级为卡片表面。"
            }))
            .child(
                ui::toggle_group()
                    .variant(ui::ToggleVariant::Outline)
                    .size(ui::Size::Sm)
                    .value(move || {
                        Some(vec![SharedString::from(
                            GLASS_STYLE_KEYS[style_idx.get().min(2)],
                        )])
                    })
                    .on_change(move |v: &Vec<SharedString>| {
                        if let Some(first) = v.first()
                            && let Some(idx) =
                                GLASS_STYLE_KEYS.iter().position(|k| *k == first.as_ref())
                        {
                            style_idx.set(idx);
                        }
                    })
                    .accessibility_label("玻璃材质")
                    .child(ui::toggle_group_item().value("regular").child("Regular"))
                    .child(ui::toggle_group_item().value("clear").child("Clear"))
                    .child(ui::toggle_group_item().value("none").child("None")),
            )
            .child(
                ui::switch()
                    .checked(interactive)
                    .on_change(move |v: &bool| interactive.set(*v))
                    .child("可交互玻璃（interactive）"),
            )
            .child(
                view()
                    .relative()
                    .overflow_hidden()
                    .rounded(px(16.))
                    .h(px(96.))
                    .items_center()
                    .justify_center()
                    .px_3()
                    .child(glass_backdrop_layers())
                    .child(dynamic(move || {
                        ui::glass_effect(kind(), interactive.get())
                            .w_full()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .px_4()
                            .py_3()
                            .child(text("内联液态玻璃表面预览").text_color(
                                if kind() == GlassEffect::None {
                                    AdaptiveColor::from(rgb(0xffffff))
                                } else {
                                    theme().foreground
                                },
                            ))
                    })),
            ),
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
