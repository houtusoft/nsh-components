use crate::gallery::{note, section, section_desc};
use crate::ui::{self, DropdownItem as Item};
use nsh_core::overlay::Align;
use nsh_core::prelude::*;

fn project() -> Vec<Item> {
    vec![
        Item::section(
            "",
            [
                Item::new("new", "新建文件")
                    .icon("doc.badge.plus")
                    .svg(ui::IconName::Plus.markup()),
                Item::new("recent", "打开最近文件"),
            ],
        ),
        Item::submenu(
            "显示方式",
            [
                Item::new("list", "列表"),
                Item::new("compact", "紧凑列表"),
                Item::new("settings", "显示设置")
                    .icon("gearshape")
                    .svg(ui::IconName::Settings.markup()),
            ],
        ),
        Item::new("cloud", "云端同步（不可用）").disabled(true),
        Item::section(
            "",
            [
                Item::new("export", "导出快照")
                    .icon("square.and.arrow.down")
                    .svg(ui::IconName::Download.markup()),
                Item::new("copy", "复制分享链接"),
            ],
        ),
        Item::section("", [Item::new("clear", "清空记录").destructive(true)]),
    ]
}

fn action_name(rows: &[Item], id: &str) -> Option<SharedString> {
    rows.iter().find_map(|row| {
        if row.id.as_str() == id {
            Some(row.label.clone())
        } else {
            action_name(&row.items, id)
        }
    })
}

fn pair(native: bool, disabled: bool, last: Signal<SharedString>) -> View {
    let make = move |minimal| {
        ui::dropdown()
            .label(if native {
                "原生菜单"
            } else {
                "打开菜单"
            })
            .native(native)
            .native_trigger(minimal)
            .disabled(disabled)
            .items(project())
            .on_select(move |id: &SharedString| {
                if let Some(label) = action_name(&project(), id) {
                    last.set(label);
                }
            })
    };
    view()
        .gap_2()
        .child(
            view()
                .flex_row()
                .gap_2()
                .child(view().flex_1().child(make(false)))
                .child(view().flex_1().child(make(true))),
        )
        .child(make(false))
        .child(make(true))
}

pub fn render() -> impl IntoElement {
    let last = signal(SharedString::from("尚未选择"));
    let recent = move || note(move || format!("最近动作：{}", last.get()));
    let align = signal(SharedString::from("左对齐"));
    let styles = signal(vec!["粗体".to_owned(), "斜体".to_owned()]);
    let source = signal(true);
    let mode = move |start| {
        ui::dropdown()
            .native(false)
            .native_trigger(true)
            .label(if start {
                "左侧勾选"
            } else {
                "右侧勾选"
            })
            .check_start(start)
            .items(move || {
                vec![
                    Item::new("source", "源码模式").checked(source.get()),
                    Item::new("preview", "预览模式").checked(!source.get()),
                ]
            })
            .on_select(move |id: &SharedString| source.set(id.as_str() == "source"))
    };
    let direction = move |label: &'static str, side| {
        ui::dropdown()
            .native(false)
            .label(label)
            .placement(side)
            .align(Align::Center)
            .items(project()[..1].to_vec())
            .on_select(move |id: &SharedString| last.set(action_name(&project(), id).unwrap()))
    };
    let editor = || {
        vec![
            Item::section(
                "工作区",
                [
                    Item::new("新建工作区", "新建工作区").subtitle("⌘ N"),
                    Item::new("专注模式", "专注模式"),
                ],
            ),
            Item::section(
                "排版",
                [
                    Item::new("一级标题", "一级标题").subtitle("⌘ 1"),
                    Item::new("项目列表", "项目列表").subtitle("⌘ L"),
                    Item::new("任务列表", "任务列表"),
                ],
            ),
            Item::section(
                "",
                [
                    Item::new("插入链接", "插入链接").subtitle("⌘ K"),
                    Item::new("菜单设置", "菜单设置"),
                ],
            ),
        ]
    };
    view()
        .gap_4()
        .child(
            section_desc(
                "项目菜单",
                "手机默认居中，桌面默认靠右。试试「显示方式」子菜单。",
            )
            .child(
                ui::card_content()
                    .gap_2()
                    .child(pair(false, false, last))
                    .child(recent()),
            ),
        )
        .when(cfg!(any(target_os = "android", target_os = "ios")), |v| {
            v.child(
                section("原生项目菜单").child(
                    ui::card_content()
                        .gap_2()
                        .child(pair(true, false, last))
                        .child(recent()),
                ),
            )
        })
        .child(
            section_desc("分区与快捷键", "按功能分组，右侧快捷键仅作提示。").child(
                ui::card_content()
                    .gap_2()
                    .child(
                        ui::dropdown()
                            .native(false)
                            .items(editor())
                            .label("编辑菜单")
                            .on_select(move |id: &SharedString| last.set(id.clone())),
                    )
                    .child(recent()),
            ),
        )
        .child(
            section_desc("单选与多选", "选择后保持展开，方便连续调整。").child(
                ui::card_content()
                    .gap_2()
                    .child(
                        view()
                            .flex_row()
                            .gap_2()
                            .child(
                                view().flex_1().child(
                                    ui::dropdown()
                                        .native(false)
                                        .label("段落对齐")
                                        .close_on_check(false)
                                        .items(move || {
                                            vec![
                                                Item::section(
                                                    "",
                                                    ["左对齐", "居中对齐", "右对齐"].map(|s| {
                                                        Item::new(s, s)
                                                            .checked(align.get().as_str() == s)
                                                    }),
                                                )
                                                .single_selection(true),
                                            ]
                                        })
                                        .on_select(move |id: &SharedString| align.set(id.clone())),
                                ),
                            )
                            .child(
                                view().flex_1().child(
                                    ui::dropdown()
                                        .native(false)
                                        .label("文字样式")
                                        .close_on_check(false)
                                        .items(move || {
                                            ["粗体", "斜体", "下划线"]
                                                .map(|s| {
                                                    Item::new(s, s).checked(
                                                        styles.with(|v| v.iter().any(|a| a == s)),
                                                    )
                                                })
                                                .to_vec()
                                        })
                                        .on_select(move |id: &SharedString| {
                                            styles.update(|v| {
                                                if v.iter().any(|s| s == id.as_str()) {
                                                    v.retain(|s| s != id.as_str());
                                                } else {
                                                    v.push(id.to_string());
                                                }
                                            })
                                        }),
                                ),
                            ),
                    )
                    .child(note(move || format!("当前对齐：{}", align.get())))
                    .child(note(move || {
                        format!(
                            "文字样式：{}",
                            styles.with(|v| if v.is_empty() {
                                "无".into()
                            } else {
                                v.join("、")
                            })
                        )
                    })),
            ),
        )
        .child(
            section_desc(
                "长菜单滚动",
                "上下滚动浏览 40 个文档，菜单高度最多 280 点。",
            )
            .child(
                ui::card_content()
                    .gap_2()
                    .child(
                        ui::dropdown()
                            .native(false)
                            .label("浏览全部文档")
                            .max_height(px(280.))
                            .items(
                                (1..=40)
                                    .map(|i| {
                                        Item::new(format!("doc-{i}"), format!("项目文档 {i:02}"))
                                    })
                                    .collect::<Vec<_>>(),
                            )
                            .on_select(move |id: &SharedString| {
                                last.set(format!("项目文档 {}", &id[4..]).into())
                            }),
                    )
                    .child(recent()),
            ),
        )
        .child(
            section_desc("弹出方向", "靠近屏幕边缘时自动避让。").child(
                ui::card_content()
                    .gap_2()
                    .child(
                        view()
                            .items_center()
                            .child(direction("向上", Placement::Top)),
                    )
                    .child(
                        view()
                            .flex_row()
                            .justify_between()
                            .child(direction("向右", Placement::Right))
                            .child(direction("向左", Placement::Left)),
                    )
                    .child(
                        view()
                            .items_center()
                            .child(direction("向下", Placement::Bottom)),
                    )
                    .child(recent()),
            ),
        )
        .child(
            section("勾选标记位置").child(
                ui::card_content()
                    .gap_2()
                    .child(mode(true))
                    .child(mode(false)),
            ),
        )
        .child(
            section("禁用").child(
                ui::card_content()
                    .gap_2()
                    .child(pair(false, true, last))
                    .when(cfg!(any(target_os = "ios", target_os = "android")), |v| {
                        v.child(pair(true, true, last))
                    }),
            ),
        )
}
