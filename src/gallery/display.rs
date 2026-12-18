//! 展示、导航、数据与布局组件示例（全部来自 `nsh-longbridge`）：
//! `Accordion`、`Alert`、`Avatar`、`Badge`、`Breadcrumb`、`Card`、`DescriptionList`、`Empty`、
//! `FilterChip`、`Item`、`Kbd`、`Pagination`、`Separator`、`Stepper`、`Tabs`、`Tree`、
//! `DataTable`、`Table`、`ResizablePanelGroup`、`ScrollArea`、`SelectionBar`。

use super::{note, row, section};
use crate::theme::theme;
use crate::ui::{
    self, AlertVariant, BadgeVariant, ButtonVariant, DataTableAlign, DataTableColumn,
    DataTableRows, EmptyMediaVariant, IconName, ItemMediaVariant, ItemVariant,
    SelectionBarPlacement, Size, TabsVariant, TreeItem,
};
use nsh_core::{element::key_label, geometry::Axis, prelude::*};

pub(super) fn accordion() -> impl IntoElement {
    let open = signal(vec![SharedString::from("a")]);
    view().gap_4().child(
        section("Accordion 手风琴").child(
            ui::card_content().child(
                ui::accordion()
                    .value(move || open.get())
                    .on_change(move |v: &Vec<SharedString>| open.set(v.clone()))
                    .child(
                        ui::accordion_item()
                            .value("a")
                            .child(ui::accordion_trigger().child("设计体系来自哪里？"))
                            .child(
                                ui::accordion_panel()
                                    .child("基础样式与动效完全复用 nsh-longbridge，三层 Design Tokens 统一驱动。"),
                            ),
                    )
                    .child(
                        ui::accordion_item()
                            .value("b")
                            .child(ui::accordion_trigger().child("移动端原生组件如何接入？"))
                            .child(
                                ui::accordion_panel()
                                    .child("NativeList、液态玻璃按钮、原生 Select 等在 iOS/Android 自动走平台原生控件。"),
                            ),
                    ),
            ),
        ),
    )
}

pub(super) fn alert() -> impl IntoElement {
    view()
        .gap_4()
        .child(
            ui::alert()
                .child(ui::icon().name(IconName::Info))
                .child(ui::alert_title().child("提示信息"))
                .child(ui::alert_description().child("当前已启用 nsh-longbridge 统一视觉规范。")),
        )
        .child(
            ui::alert()
                .variant(AlertVariant::Destructive)
                .child(ui::icon().name(IconName::TriangleAlert))
                .child(ui::alert_title().child("同步失败"))
                .child(ui::alert_description().child("请检查网络连接后重试。")),
        )
}

pub(super) fn avatar() -> impl IntoElement {
    view().gap_4().child(
        section("Avatar 头像与分组").child(
            ui::card_content()
                .gap_3()
                .child(
                    row()
                        .child(ui::avatar().name("Ada Lovelace").child(ui::avatar_badge()))
                        .child(ui::avatar().size(Size::Lg).name("Linus Torvalds")),
                )
                .child(
                    ui::avatar_group()
                        .child(ui::avatar().name("Alice"))
                        .child(ui::avatar().name("Bob"))
                        .child(ui::avatar().name("Charlie"))
                        .child(ui::avatar_group_count().child("+3")),
                ),
        ),
    )
}

pub(super) fn badge() -> impl IntoElement {
    view().gap_4().child(
        section("Badge 状态标签").child(
            ui::card_content().child(
                row()
                    .child(ui::badge().child("Default"))
                    .child(
                        ui::badge()
                            .variant(BadgeVariant::Secondary)
                            .child("Secondary"),
                    )
                    .child(ui::badge().variant(BadgeVariant::Outline).child("Outline"))
                    .child(
                        ui::badge()
                            .variant(BadgeVariant::Destructive)
                            .child("Destructive"),
                    ),
            ),
        ),
    )
}

pub(super) fn breadcrumb() -> impl IntoElement {
    let last = signal("当前页：外观设置".to_string());
    view().gap_4().child(
        section("Breadcrumb 面包屑").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::breadcrumb().child(
                        ui::breadcrumb_list()
                            .child(
                                ui::breadcrumb_item().child(
                                    ui::breadcrumb_link()
                                        .href("/")
                                        .on_open(move |h: &SharedString| {
                                            last.set(format!("跳转到 {h}"));
                                        })
                                        .child("首页"),
                                ),
                            )
                            .child(ui::breadcrumb_separator())
                            .child(
                                ui::breadcrumb_item().child(
                                    ui::breadcrumb_link()
                                        .href("/settings")
                                        .on_open(move |h: &SharedString| {
                                            last.set(format!("跳转到 {h}"));
                                        })
                                        .child("设置"),
                                ),
                            )
                            .child(ui::breadcrumb_separator())
                            .child(
                                ui::breadcrumb_item().child(ui::breadcrumb_page().child("外观")),
                            ),
                    ),
                )
                .child(text(move || last.get())),
        ),
    )
}

pub(super) fn card() -> impl IntoElement {
    let status = signal("未执行");
    view().gap_4().child(
        ui::card()
            .child(
                ui::card_header()
                    .child(ui::card_title().child("工作区同步"))
                    .child(
                        ui::card_description()
                            .child("通过 nsh-longbridge 卡片组件组织结构化信息。"),
                    )
                    .child(
                        ui::card_action().child(
                            ui::button()
                                .variant(ButtonVariant::Link)
                                .on_press(move |_: &_| status.set("查看详情"))
                                .child("详情"),
                        ),
                    ),
            )
            .child(ui::card_content().child(text(move || format!("当前状态：{}", status.get()))))
            .child(
                ui::card_footer()
                    .gap_2()
                    .child(
                        ui::button()
                            .variant(ButtonVariant::Outline)
                            .on_press(move |_: &_| status.set("已取消"))
                            .child("取消"),
                    )
                    .child(
                        ui::button()
                            .on_press(move |_: &_| status.set("已同步"))
                            .child("立即同步"),
                    ),
            ),
    )
}

pub(super) fn description_list() -> impl IntoElement {
    view().gap_4().child(
        section("DescriptionList 属性列表").child(
            ui::card_content().child(
                ui::description_list()
                    .accessibility_label("项目元数据")
                    .child(
                        ui::description_item()
                            .child(ui::description_term().child("库名称"))
                            .child(ui::description_details().child("nsh-components")),
                    )
                    .child(
                        ui::description_item()
                            .child(ui::description_term().child("底层框架"))
                            .child(ui::description_details().child("NSH 0.10.1")),
                    )
                    .child(
                        ui::description_item()
                            .child(ui::description_term().child("样式底座"))
                            .child(
                                ui::description_details().child(
                                    ui::badge()
                                        .variant(BadgeVariant::Secondary)
                                        .child("nsh-longbridge"),
                                ),
                            ),
                    ),
            ),
        ),
    )
}

pub(super) fn empty() -> impl IntoElement {
    let created = signal(0u32);
    view().gap_4().child(
        ui::empty()
            .child(
                ui::empty_header()
                    .child(
                        ui::empty_media()
                            .variant(EmptyMediaVariant::Icon)
                            .child(ui::icon().name(IconName::Archive)),
                    )
                    .child(ui::empty_title().child("暂无笔记"))
                    .child(ui::empty_description().child("点击下方按钮创建你的第一篇文档。")),
            )
            .child(
                ui::empty_content().child(
                    ui::button()
                        .icon(IconName::Plus)
                        .on_press(move |_: &_| created.update(|n| *n += 1))
                        .child(text(move || {
                            if created.get() == 0 {
                                "新建笔记".into()
                            } else {
                                format!("已创建 {} 次", created.get())
                            }
                        })),
                ),
            ),
    )
}

pub(super) fn filter_chip() -> impl IntoElement {
    let status = signal(Some(SharedString::from("进行中")));
    view().gap_4().child(
        section("FilterChip 筛选胶囊").child(
            ui::card_content().child(
                row()
                    .child(
                        ui::popover()
                            .trigger(
                                ui::filter_chip()
                                    .label("状态")
                                    .value_text(move || status.get())
                                    .on_clear(move || status.set(None)),
                            )
                            .child(
                                view()
                                    .gap_1()
                                    .child(
                                        ui::button()
                                            .variant(ButtonVariant::Ghost)
                                            .size(Size::Sm)
                                            .on_press(move |_: &_| {
                                                status.set(Some("进行中".into()))
                                            })
                                            .child("进行中"),
                                    )
                                    .child(
                                        ui::button()
                                            .variant(ButtonVariant::Ghost)
                                            .size(Size::Sm)
                                            .on_press(move |_: &_| {
                                                status.set(Some("已完成".into()))
                                            })
                                            .child("已完成"),
                                    ),
                            ),
                    )
                    .child(text(move || {
                        format!("筛选：{}", status.get().as_deref().unwrap_or("全部"))
                    })),
            ),
        ),
    )
}

pub(super) fn item() -> impl IntoElement {
    let enabled = signal(true);
    view().gap_4().child(
        section("Item 列表项与分组").child(
            ui::card_content().child(
                ui::item_group()
                    .gap_2()
                    .child(
                        ui::item()
                            .variant(ItemVariant::Outline)
                            .child(
                                ui::item_media()
                                    .variant(ItemMediaVariant::Icon)
                                    .child(ui::icon().name(IconName::User)),
                            )
                            .child(
                                ui::item_content()
                                    .child(ui::item_title().child("账户安全"))
                                    .child(
                                        ui::item_description().child("已开启二次验证与设备信任。"),
                                    ),
                            )
                            .child(
                                ui::item_actions().child(
                                    ui::switch()
                                        .checked(enabled)
                                        .on_change(move |v: &bool| enabled.set(*v))
                                        .accessibility_label("账户安全开关"),
                                ),
                            ),
                    )
                    .child(
                        ui::item()
                            .variant(ItemVariant::Muted)
                            .child(
                                ui::item_media()
                                    .variant(ItemMediaVariant::Icon)
                                    .child(ui::icon().name(IconName::Settings)),
                            )
                            .child(
                                ui::item_content()
                                    .child(ui::item_title().child("同步频率"))
                                    .child(
                                        ui::item_description().child("每 15 分钟自动增量同步。"),
                                    ),
                            ),
                    ),
            ),
        ),
    )
}

pub(super) fn kbd() -> impl IntoElement {
    view().gap_4().child(
        section("Kbd 快捷键提示").child(
            ui::card_content().child(
                row()
                    .gap_3()
                    .child(ui::kbd().child(key_label("mod+k")))
                    .child(ui::kbd().child(key_label("mod+shift+p")))
                    .child(
                        ui::kbd_group()
                            .child(ui::kbd().child("Esc"))
                            .child(ui::kbd().child("Enter")),
                    ),
            ),
        ),
    )
}

pub(super) fn pagination() -> impl IntoElement {
    let page = signal(2u32);
    view().gap_4().child(
        section("Pagination 分页器").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::pagination()
                        .size(Size::Sm)
                        .page(move || page.get())
                        .total_pages(10)
                        .on_change(move |next: &u32| page.set(*next))
                        .accessibility_label("结果分页"),
                )
                .child(text(move || format!("当前第 {} / 10 页", page.get()))),
        ),
    )
}

pub(super) fn separator() -> impl IntoElement {
    view().gap_4().child(
        section("Separator 分割线").child(
            ui::card_content()
                .gap_3()
                .child(text("上方内容"))
                .child(ui::separator())
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .h(px(20.))
                        .gap_3()
                        .child(text("左侧"))
                        .child(ui::separator().orientation(Axis::Vertical))
                        .child(text("右侧")),
                ),
        ),
    )
}

pub(super) fn stepper() -> impl IntoElement {
    let step = signal(2u32);
    view().gap_4().child(
        section("Stepper 步骤向导").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::stepper()
                        .step(move || step.get())
                        .selectable(true)
                        .on_change(move |next: &u32| step.set(*next))
                        .accessibility_label("配置步骤")
                        .child(
                            ui::stepper_item()
                                .step(1)
                                .description(Some("连接仓库".into()))
                                .child("准备"),
                        )
                        .child(
                            ui::stepper_item()
                                .step(2)
                                .description(Some("选择主题".into()))
                                .child("定制"),
                        )
                        .child(
                            ui::stepper_item()
                                .step(3)
                                .description(Some("构建打包".into()))
                                .child("发布"),
                        ),
                )
                .child(
                    row()
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .size(Size::Sm)
                                .on_press(move |_: &_| {
                                    step.update(|s| *s = (*s).saturating_sub(1).max(1))
                                })
                                .child("上一步"),
                        )
                        .child(
                            ui::button()
                                .size(Size::Sm)
                                .on_press(move |_: &_| step.update(|s| *s = (*s + 1).min(3)))
                                .child("下一步"),
                        ),
                ),
        ),
    )
}

pub(super) fn tabs() -> impl IntoElement {
    let current = signal(SharedString::from("overview"));
    view().gap_4().child(
        section("Tabs 标签页").child(
            ui::card_content().child(
                ui::tabs()
                    .value(move || Some(current.get()))
                    .on_change(move |v: &SharedString| current.set(v.clone()))
                    .child(
                        ui::tabs_list()
                            .variant(TabsVariant::Line)
                            .child(ui::tabs_trigger().value("overview").child("概览"))
                            .child(ui::tabs_trigger().value("settings").child("设置"))
                            .child(
                                ui::tabs_trigger()
                                    .value("locked")
                                    .disabled(true)
                                    .child("禁用"),
                            ),
                    )
                    .child(
                        ui::tabs_content()
                            .value("overview")
                            .child(note("项目整体状态与最近活动。")),
                    )
                    .child(
                        ui::tabs_content()
                            .value("settings")
                            .child(note("管理项目偏好与成员权限。")),
                    ),
            ),
        ),
    )
}

pub(super) fn tree() -> impl IntoElement {
    let selected = signal(Some(SharedString::from("src/lib.rs")));
    view().gap_4().child(
        section("Tree 文件树").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::tree()
                        .h(px(220.))
                        .size(Size::Sm)
                        .items(vec![
                            TreeItem::new("src", "src")
                                .child(TreeItem::new("src/lib.rs", "lib.rs"))
                                .child(
                                    TreeItem::new("src/ui", "ui")
                                        .child(TreeItem::new("src/ui/lists.rs", "lists.rs")),
                                ),
                            TreeItem::new("Cargo.toml", "Cargo.toml"),
                        ])
                        .default_expanded(vec![
                            SharedString::from("src"),
                            SharedString::from("src/ui"),
                        ])
                        .selected(move || selected.get())
                        .on_selected_change(move |id: &SharedString| selected.set(Some(id.clone())))
                        .accessibility_label("文件树"),
                )
                .child(text(move || {
                    format!("选中节点：{}", selected.get().as_deref().unwrap_or("无"))
                })),
        ),
    )
}

pub(super) fn data_table() -> impl IntoElement {
    let column = |key: &'static str, title: &'static str, align: DataTableAlign| {
        let mut c = DataTableColumn::default();
        c.key = key.into();
        c.title = Some(title.into());
        c.sortable = true;
        c.align = align;
        c
    };

    let rows = DataTableRows::new(3)
        .texts("name", ["nsh-components", "nsh-longbridge", "nsh-core"])
        .texts("version", ["0.1.0", "0.1.0", "0.10.1"])
        .texts("status", ["就绪", "已接入", "最新"]);

    view().gap_4().child(
        section("DataTable 虚拟化数据表格").child(
            ui::card_content().child(
                ui::data_table()
                    .h(px(200.))
                    .size(Size::Sm)
                    .accessibility_label("包清单")
                    .columns(vec![
                        column("name", "名称", DataTableAlign::Start),
                        column("version", "版本", DataTableAlign::Start),
                        column("status", "状态", DataTableAlign::End),
                    ])
                    .data(rows),
            ),
        ),
    )
}

pub(super) fn table() -> impl IntoElement {
    view().gap_4().child(
        section("Table 静态表格").child(
            ui::card_content().child(
                ui::table()
                    .size(Size::Sm)
                    .accessibility_label("平台支持")
                    .child(
                        ui::table_header().child(
                            ui::table_row()
                                .child(ui::table_head().child("平台"))
                                .child(ui::table_head().child("原生列表"))
                                .child(ui::table_head().child("样式底座")),
                        ),
                    )
                    .child(
                        ui::table_body()
                            .child(
                                ui::table_row()
                                    .child(ui::table_cell().child("iOS"))
                                    .child(ui::table_cell().child("UIKit"))
                                    .child(ui::table_cell().child("nsh-longbridge")),
                            )
                            .child(
                                ui::table_row()
                                    .child(ui::table_cell().child("Android / Desktop"))
                                    .child(ui::table_cell().child("共享分组"))
                                    .child(ui::table_cell().child("nsh-longbridge")),
                            ),
                    ),
            ),
        ),
    )
}

pub(super) fn resizable_panel_group() -> impl IntoElement {
    let sidebar = signal(px(160.));
    view()
        .flex_1()
        .p_4()
        .gap_3()
        .child(note("拖动中间分割线可调整侧栏与主区宽度。"))
        .child(
            ui::resizable_panel_group()
                .flex_1()
                .min_h(px(280.))
                .rounded(px(12.))
                .border_1()
                .border_color(|| theme().border)
                .handle_thumb(true)
                .handle_accessibility_label("调整侧栏宽度")
                .child(
                    ui::resizable_panel()
                        .preferred_size(move || Some(sidebar.get()))
                        .min_size(px(110.))
                        .max_size(Some(px(260.)))
                        .on_resize(move |s: &Points| sidebar.set(*s))
                        .child(view().p_3().child(text("侧边导航栏"))),
                )
                .child(
                    ui::resizable_panel().child(
                        view()
                            .p_3()
                            .gap_2()
                            .child(text("主内容区"))
                            .child(text(move || {
                                format!("当前侧栏宽：{:.0} pt", f32::from(sidebar.get()))
                            })),
                    ),
                ),
        )
}

pub(super) fn scroll_area() -> impl IntoElement {
    view().gap_4().child(
        section("ScrollArea 滚动区域").child(
            ui::card_content().child(
                ui::scroll_area()
                    .h(px(180.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(|| theme().border)
                    .child(
                        view()
                            .p_3()
                            .gap_2()
                            .children((1..=14).map(|i| text(format!("滚动条目 #{i:02}")))),
                    ),
            ),
        ),
    )
}

pub(super) fn selection_bar() -> impl IntoElement {
    let count = signal(2u32);
    let last = signal("尚未执行批量动作");

    view().gap_4().child(
        section("SelectionBar 浮动批量操作栏").child(
            ui::card_content()
                .gap_3()
                .child(
                    row()
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .size(Size::Sm)
                                .on_press(move |_: &_| count.update(|n| *n += 1))
                                .child("选中 +1"),
                        )
                        .child(text(move || {
                            format!("已选 {} 项 · {}", count.get(), last.get())
                        })),
                )
                .child(
                    view().relative().h(px(96.)).child(
                        ui::selection_bar()
                            .placement(SelectionBarPlacement::Container)
                            .count(move || count.get())
                            .on_clear(move || count.set(0))
                            .child(
                                ui::selection_bar_action()
                                    .icon(IconName::Archive)
                                    .label("归档")
                                    .on_press(move |_: &_| last.set("已归档所选项")),
                            )
                            .child(ui::selection_bar_separator())
                            .child(
                                ui::selection_bar_action()
                                    .icon(IconName::Trash2)
                                    .label("删除")
                                    .on_press(move |_: &_| {
                                        count.set(0);
                                        last.set("已删除所选项");
                                    }),
                            ),
                    ),
                ),
        ),
    )
}
