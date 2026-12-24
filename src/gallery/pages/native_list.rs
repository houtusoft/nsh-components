use crate::gallery::{desktop_nav_header, page_bg};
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
    let actions = &["复制标题", "共享", "删除"];
    let model = ListModel::default()
        .menu(actions)
        .section(
            Section::new("name", "名称")
                .row(Row::new("input", "工作区名称").input("nsh-components", false))
                .row(
                    Row::new("alias", "别名")
                        .subtitle("与上方名称双向联动")
                        .input("nsh-components", false)
                        .menu(&["恢复默认名称", "清空名称"]),
                ),
        )
        .section(
            Section::new("workspace", "工作区")
                .header_menu(
                    "排序方式",
                    &["默认顺序", "成员优先", "详情优先"],
                    "默认顺序",
                )
                .menu(&["工作区菜单"])
                .footer("打开详情后保留导航行高亮，返回时取消。")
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
                .row(
                    Row::new("theme", "主题模式")
                        .picker(&modes, "跟随系统")
                        .menu(actions),
                )
                .row(
                    Row::new("favorites", "最爱的歌曲")
                        .subtitle("48 首歌")
                        .glyph("♥\u{fe0e}", 0xf43f69)
                        .trailing_menu("⋯", &["播放全部", "分享歌单", "编辑歌单"]),
                )
                .row(Row::new("auto", "自动同步").switch(true))
                .row(
                    Row::new("frequency", "同步频率")
                        .wheel(&["每 15 分钟", "每小时", "每天"], "每天")
                        .menu(actions),
                )
                .row(
                    Row::new("sync", "同步操作")
                        .dropdown(&["立即同步", "查看同步记录"])
                        .value("更多")
                        .menu(actions),
                ),
        )
        .section(
            Section::new("note", "备注")
                .row(Row::new("note", "工作区备注").input("", true).menu(actions)),
        )
        .section(backup)
        .section(Section::new("single", "动态行").row(Row::new("single", "仅一个 Item")));
    #[cfg(target_os = "android")]
    let model = {
        let mut model = model;
        let section = model
            .sections
            .iter_mut()
            .find(|s| s.id == "appearance")
            .unwrap();
        section.rows.push(
            Row::new("dialog", "单选对话框")
                .dialog_picker(&["蓝色", "绿色", "粉色"], "蓝色")
                .swatch("蓝色", 0x2563eb)
                .swatch("绿色", 0x16a34a)
                .swatch("粉色", 0xec4899)
                .menu(actions),
        );
        model
    };
    model
}

fn selectable_rows(model: &ListModel) -> impl Iterator<Item = &Row> {
    model
        .sections
        .iter()
        .flat_map(|s| &s.rows)
        .filter(|r| r.selectable && !r.disabled)
}

pub fn render() -> impl IntoElement {
    let root = nsh_base::nav_page().key("list").header_visible(false);
    nsh_base::nav_stack().flex_1().children(screens(root))
}

pub(in crate::gallery) fn screens(root: nsh_core::element::NavPage) -> Vec<AnyElement> {
    let model = signal(initial_list_model());
    let basic = signal(!cfg!(target_os = "ios"));
    let native_controls = signal(true);
    let flush_right = signal(false);
    let reject = signal(false);
    let delays = signal(true);
    let refresh_count = signal(0u32);
    let last = signal(String::new());

    let handle = move |id: &str, a: ListAction| {
        model.update(|m| {
            let title = m.row_mut(id).map(|r| r.title.clone()).unwrap_or_default();
            match a {
                ListAction::HeaderMenu(order) => {
                    let Some(section) = m.sections.iter_mut().find(|s| s.id == id) else {
                        return;
                    };
                    let Some(menu) = &mut section.header_menu else {
                        return;
                    };
                    let priority = match order.as_str() {
                        "成员优先" => ["members", "nav", "detail"],
                        "详情优先" => ["detail", "nav", "members"],
                        _ => ["nav", "detail", "members"],
                    };
                    section.rows.sort_by_key(|r| {
                        priority
                            .iter()
                            .position(|&key| key == r.id)
                            .unwrap_or(priority.len())
                    });
                    last.set(format!("工作区 · {order}"));
                    menu.selected = order;
                }
                ListAction::Open => {
                    if reject.get() {
                        last.set("已拒绝导航".into());
                    } else {
                        last.set(format!("打开{title}"));
                        m.opened = Some(id.into());
                    }
                }
                ListAction::Select(v) => {
                    last.set(format!("{}{title}", if v { "选中" } else { "取消选中" }));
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
                ListAction::Menu(v) if id == "alias" => {
                    let name = if v == "恢复默认名称" {
                        "nsh-components"
                    } else {
                        ""
                    };
                    for key in ["input", "alias"] {
                        if let Some(r) = m.row_mut(key) {
                            r.value = name.into();
                        }
                    }
                    last.set(format!("{title} · {v}"));
                }
                ListAction::Menu(v) | ListAction::Dropdown(v) => last.set(format!("{title} · {v}")),
                ListAction::Switch(v) => {
                    last.set(format!("{title} · {}", if v { "开启" } else { "关闭" }));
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
                    last.set(format!("已更新{title}"));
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

    use ui::ListColorPresentation::{Auto, Popover, Sheet};
    let editing = computed(move || model.with(|m| m.editing));
    let color_option = move |key: &'static str, title: &'static str, mode| {
        ui::dropdown_menu_radio_item()
            .value(key)
            .when(cfg!(target_os = "android"), |item| {
                item.indicator_class("hidden").bg(move || {
                    if model.with(|m| m.color_presentation == mode) {
                        crate::theme::theme().primary.opacity(0.18)
                    } else {
                        AdaptiveColor::TRANSPARENT
                    }
                })
            })
            .child(title)
    };
    let options = ui::dropdown_menu()
        .trigger(
            ui::button()
                .size(ui::Size::Sm)
                .variant(ui::ButtonVariant::Outline)
                .icon_end(ui::IconName::ChevronDown)
                .child("选项"),
        )
        .child(
            ui::dropdown_menu_checkbox_item()
                .checked(move || model.with(|m| m.plain))
                .on_change(move |v: &bool| model.update(|m| m.plain = *v))
                .child("通栏"),
        )
        .child(
            ui::dropdown_menu_checkbox_item()
                .checked(move || {
                    model.with(|m| {
                        m.sections
                            .iter()
                            .flat_map(|s| &s.rows)
                            .any(|r| r.id == "auto" && r.switch_haptics)
                    })
                })
                .on_change(move |v: &bool| {
                    model.update(|m| {
                        if let Some(r) = m.row_mut("auto") {
                            r.switch_haptics = *v;
                        }
                    })
                })
                .child("开关行震动"),
        )
        .when(cfg!(target_os = "ios"), |v| {
            v.child(
                ui::dropdown_menu_checkbox_item()
                    .checked(delays)
                    .on_change(move |v: &bool| delays.set(*v))
                    .child("延迟触摸反馈"),
            )
        })
        .when(cfg!(any(target_os = "ios", target_os = "android")), |v| {
            v.child(when(basic, move || {
                ui::dropdown_menu_checkbox_item()
                    .checked(native_controls)
                    .on_change(move |v: &bool| native_controls.set(*v))
                    .child("优先原生控件")
            }))
        })
        .child(when(basic, move || {
            ui::dropdown_menu_checkbox_item()
                .checked(flush_right)
                .on_change(move |v: &bool| flush_right.set(*v))
                .child("分割线右侧贴边")
        }))
        .child(when(basic, move || {
            ui::dropdown_menu_checkbox_item()
                .checked(move || model.with(|m| m.square_selection))
                .on_change(move |v: &bool| model.update(|m| m.square_selection = *v))
                .child("方形标记")
        }))
        .child(
            ui::dropdown_menu_sub()
                .trigger(ui::dropdown_menu_sub_trigger().child("取色方式"))
                .child(
                    ui::dropdown_menu_radio_group()
                        .value(move || {
                            Some(SharedString::from(model.with(
                                |m| match m.color_presentation {
                                    Auto => "auto",
                                    Sheet => "sheet",
                                    Popover => "popover",
                                },
                            )))
                        })
                        .on_change(move |item: &SharedString| {
                            model.update(|m| {
                                m.color_presentation = match item.as_str() {
                                    "sheet" => Sheet,
                                    "popover" => Popover,
                                    _ => Auto,
                                }
                            })
                        })
                        .child(color_option("auto", "自动", Auto))
                        .child(color_option("sheet", "Sheet", Sheet))
                        .child(color_option("popover", "浮窗", Popover)),
                ),
        )
        .child(ui::dropdown_menu_separator())
        .child(
            ui::dropdown_menu_checkbox_item()
                .checked(reject)
                .on_change(move |v: &bool| reject.set(*v))
                .child("拒绝导航"),
        )
        .child(
            ui::dropdown_menu_checkbox_item()
                .checked(move || model.with(|m| m.disabled))
                .on_change(move |v: &bool| model.update(|m| m.disabled = *v))
                .child("禁用列表"),
        )
        .child(ui::dropdown_menu_separator())
        .child(
            ui::dropdown_menu_item()
                .on_select(move || {
                    model.update(|m| {
                        if let Some(s) = m.sections.last_mut() {
                            if s.rows.len() > 1 {
                                s.rows.pop();
                                m.selected.remove("added");
                                last.set("已删除末行".into());
                            } else {
                                s.rows.push(Row::new("added", "新增行").navigation());
                                last.set("已添加末行".into());
                            }
                        }
                    })
                })
                .child(text(move || {
                    if model.with(|m| m.sections.last().is_some_and(|s| s.rows.len() > 1)) {
                        "删除末行"
                    } else {
                        "添加末行"
                    }
                })),
        );

    let controls = view()
        .flex_row()
        .items_center()
        .gap_2()
        .px_4()
        .py_2()
        .bg(|| theme().background)
        .child(dynamic(move || {
            if editing.get() {
                let (all, disabled) = model.with(|m| {
                    let mut rows = selectable_rows(m).peekable();
                    let empty = rows.peek().is_none();
                    (
                        !empty && rows.all(|r| m.selected.contains(&r.id)),
                        m.disabled || empty,
                    )
                });
                return ui::system_controls::list_button(
                    if all { "取消全选" } else { "全选" },
                    ui::SystemButtonStyle::Standard,
                    disabled,
                    (100., 36.),
                    move || {
                        model.update(|m| {
                            if !m.editing || m.disabled {
                                return;
                            }
                            if all {
                                m.selected.clear();
                            } else {
                                m.selected = selectable_rows(m).map(|r| r.id.clone()).collect();
                            }
                            last.set(if all { "已取消全选" } else { "已全选" }.into());
                        })
                    },
                )
                .into_element();
            }
            view()
                .when(cfg!(target_os = "ios"), |v| {
                    v.child(
                        ui::tabs()
                            .value(move || Some(if basic.get() { "basic" } else { "ios" }.into()))
                            .on_change(move |mode: &SharedString| {
                                basic.set(mode.as_str() == "basic")
                            })
                            .child(
                                ui::tabs_list()
                                    .size(ui::Size::Sm)
                                    .accessibility_label("列表实现")
                                    .child(ui::tabs_trigger().value("ios").child("原生"))
                                    .child(ui::tabs_trigger().value("basic").child("Basic")),
                            ),
                    )
                })
                .when(!cfg!(target_os = "ios"), |v| {
                    v.child(crate::gallery::note("Basic 列表"))
                })
                .into_element()
        }))
        .child(view().flex_1())
        .child(dynamic(move || {
            ui::system_controls::list_button(
                if editing.get() { "完成" } else { "编辑" },
                ui::SystemButtonStyle::Standard,
                false,
                (64., 36.),
                move || {
                    model.update(|m| {
                        m.editing = !m.editing;
                        m.selected.clear();
                    })
                },
            )
        }))
        .child(options);

    let status = view()
        .flex_row()
        .items_center()
        .gap_3()
        .px_4()
        .pt_2()
        .pb_safe_area_plus(px(8.))
        .bg(|| theme().background)
        .border_t_1()
        .border_color(|| theme().border)
        .child(
            ui::badge()
                .variant(ui::BadgeVariant::Secondary)
                .child(text(move || {
                    model.with(|m| {
                        if m.disabled {
                            "已禁用".to_owned()
                        } else if m.editing {
                            format!("已选 {} 项", m.selected.len())
                        } else if reject.get() {
                            "拒绝导航".to_owned()
                        } else if m.plain {
                            "通栏".to_owned()
                        } else {
                            "圆角分组".to_owned()
                        }
                    })
                })),
        )
        .child(
            text(move || {
                last.with(|value| {
                    if value.is_empty() {
                        "下拉刷新，长按行打开菜单".to_owned()
                    } else {
                        format!("最近动作：{value}")
                    }
                })
            })
            .flex_1()
            .min_w(px(0.))
            .truncate()
            .text_size(px(12.))
            .text_color(|| theme().muted_foreground),
        );

    let close = move || model.update(|m| m.opened = None);
    let list = view()
        .flex_1()
        .bg(page_bg)
        .child(controls)
        .child(dynamic(move || {
            let options = ui::NativeListOptions::default()
                .native_controls(native_controls)
                .separator_inset_right(move || px(if flush_right.get() { 0. } else { 16. }))
                .delays_content_touches(delays)
                .on_refresh(move || async move {
                    last.set("正在刷新…".into());
                    timer(std::time::Duration::from_millis(1200)).await;
                    refresh_count.update(|n| *n += 1);
                    last.set(format!("已刷新 {} 次", refresh_count.get_untracked()));
                });
            ui::native_list_with_options(model, basic.get(), options, handle)
        }))
        .child(status);

    let details = when(
        move || model.with(|m| m.opened.is_some()),
        move || {
            let (id, name) = model.with_untracked(|m| {
                let name = m
                    .sections
                    .iter()
                    .flat_map(|s| &s.rows)
                    .find(|r| r.id == "input" && !r.value.is_empty())
                    .map(|r| r.value.clone())
                    .unwrap_or_else(|| "未命名工作区".into());
                (m.opened.clone().unwrap_or_default(), name)
            });
            let title = match id.as_str() {
                "members" => "工作区成员",
                "added" => "新增行",
                _ => "工作区详情",
            };
            nsh_base::nav_page()
                .key(format!("native-list-{id}"))
                .title(title)
                .header_transparent(false)
                .header_style_with(crate::gallery::header_style)
                .on_dismiss(close)
                .child(ui::sheet_page_back().on_back(close))
                .header(desktop_nav_header(title, Some(close), None))
                .child(
                    view().flex_1().p_4().bg(page_bg).child(
                        crate::gallery::section(&name).child(
                            ui::card_content()
                                .gap_2()
                                .child(text(last.get_untracked()))
                                .child(crate::gallery::note("返回列表时，观察所选行的高亮变化。")),
                        ),
                    ),
                )
        },
    );
    vec![root.child(list).into_element(), details.into_element()]
}
