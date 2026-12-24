use crate::gallery::{desktop_nav_header, page_bg};
use crate::theme::theme;
use crate::ui::{self, ListAction, ListModel, ListRow as Row, ListSection as Section};
use nsh_base::MenuButtonItem as OptionItem;
use nsh_core::prelude::*;
use ui::ListColorPresentation::{Auto, Popover, Sheet};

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
            Section::new("appearance", "外观与同步")
                .header_menu("取色方式", &["自动", "Sheet", "浮窗"], "自动")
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
                .dialog_title(false)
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

// 独立开关可以同时选中。手机用系统菜单，桌面和 Web 复用相同的分组与动作。
fn options_menu(
    settings: impl Fn() -> Vec<OptionItem> + Copy + 'static,
    toggle: impl Fn(&SharedString) + Copy + 'static,
) -> AnyElement {
    let trigger = view()
        .h(px(40.))
        .flex_row()
        .items_center()
        .gap_1()
        .text_color(|| theme().primary)
        .child(text("选项").text_size(px(16.)))
        .child(
            ui::icon()
                .name(ui::IconName::ChevronsUpDown)
                .size(ui::Size::Sm)
                .text_color(|| theme().primary),
        );
    if cfg!(any(target_os = "ios", target_os = "android")) {
        return nsh_base::menu_button()
            .accessibility_label("选项")
            .items(settings)
            .on_select(toggle)
            .child(trigger)
            .into_element();
    }
    ui::dropdown_menu()
        .trigger(trigger)
        .child(dynamic(move || {
            let mut items = view();
            for group in settings() {
                items = items.child(ui::dropdown_menu_label().child(group.label));
                for item in group.items {
                    items = items.child(
                        ui::dropdown_menu_checkbox_item()
                            .checked(item.checked.unwrap_or_default())
                            .on_change(move |_: &bool| toggle(&item.id))
                            .child(item.label),
                    );
                }
            }
            items
        }))
        .into_element()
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
                    if id == "appearance" {
                        m.color_presentation = match order.as_str() {
                            "Sheet" => Sheet,
                            "浮窗" => Popover,
                            _ => Auto,
                        };
                        menu.selected = order;
                        return;
                    }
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

    let editing = computed(move || model.with(|m| m.editing));
    let settings = move || {
        model.with(|m| {
            let mut layout = vec![OptionItem::new("plain", "通栏").checked(m.plain)];
            let mut interaction = Vec::new();
            if basic.get() {
                layout.push(OptionItem::new("flush", "分割线右侧贴边").checked(flush_right.get()));
                layout.push(OptionItem::new("square", "方形标记").checked(m.square_selection));
                if cfg!(any(target_os = "ios", target_os = "android")) {
                    interaction.push(
                        OptionItem::new("native", "优先原生控件").checked(native_controls.get()),
                    );
                }
            }
            let haptics = m
                .sections
                .iter()
                .flat_map(|s| &s.rows)
                .any(|r| r.id == "auto" && r.switch_haptics);
            interaction.push(OptionItem::new("haptics", "开关行震动").checked(haptics));
            if cfg!(target_os = "ios") {
                interaction.push(OptionItem::new("delays", "延迟触摸反馈").checked(delays.get()));
            }
            vec![
                OptionItem::section("显示", layout),
                OptionItem::section("交互", interaction),
                OptionItem::section(
                    "限制",
                    [
                        OptionItem::new("reject", "拒绝导航").checked(reject.get()),
                        OptionItem::new("disabled", "禁用列表").checked(m.disabled),
                    ],
                ),
            ]
        })
    };
    let toggle = move |id: &SharedString| match id.as_str() {
        "plain" => model.update(|m| m.plain = !m.plain),
        "flush" => flush_right.update(|v| *v = !*v),
        "square" => model.update(|m| m.square_selection = !m.square_selection),
        "native" => native_controls.update(|v| *v = !*v),
        "haptics" => model.update(|m| {
            if let Some(row) = m.row_mut("auto") {
                row.switch_haptics = !row.switch_haptics;
            }
        }),
        "delays" => delays.update(|v| *v = !*v),
        "reject" => reject.update(|v| *v = !*v),
        "disabled" => model.update(|m| m.disabled = !m.disabled),
        _ => {}
    };
    let options = options_menu(settings, toggle);
    let has_added = computed(move || {
        model.with(|m| {
            m.sections
                .iter()
                .flat_map(|s| &s.rows)
                .any(|r| r.id == "added")
        })
    });
    let modify_last = dynamic(move || {
        ui::system_controls::list_button(
            if has_added.get() {
                "删除末行"
            } else {
                "添加末行"
            },
            ui::SystemButtonStyle::Standard,
            false,
            (96., 36.),
            move || {
                model.update(|m| {
                    if let Some(section) = m.sections.iter_mut().find(|s| s.id == "single") {
                        if let Some(index) = section.rows.iter().position(|r| r.id == "added") {
                            section.rows.remove(index);
                            m.selected.remove("added");
                            last.set("已删除末行".into());
                        } else {
                            section.rows.push(Row::new("added", "新增行").navigation());
                            last.set("已添加末行".into());
                        }
                    }
                })
            },
        )
    });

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
        )
        .child(modify_last);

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
