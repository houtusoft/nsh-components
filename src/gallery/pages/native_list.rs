use crate::theme::theme;
use crate::ui::{self, ListAction, ListModel, ListRow as Row, ListSection as Section};
use nsh_core::prelude::*;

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

pub fn render() -> impl IntoElement {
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
