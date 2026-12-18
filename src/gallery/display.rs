//! 展示、导航、数据与布局组件示例（全部来自 `nsh-longbridge`，对标 `rn-ui-kit` 示例丰富度）：
//! `Accordion`、`Alert`、`Avatar`、`Badge`、`Breadcrumb`、`Card`、`DescriptionList`、`Empty`、
//! `FilterChip`、`Item`、`Kbd`、`Pagination`、`Separator`、`Stepper`、`Tabs`、`Tree`、
//! `DataTable`、`Table`、`ResizablePanelGroup`、`ScrollArea`、`SelectionBar`。

use super::{note, page_bg, row, section, section_desc};
use crate::theme::theme;
use crate::ui::{
    self, AlertVariant, BadgeVariant, ButtonVariant, DataTableAlign, DataTableColumn,
    DataTableRows, EmptyMediaVariant, IconName, ItemMediaVariant, ItemVariant,
    SelectionBarPlacement, Size, TabsVariant, TreeItem,
};
use nsh_core::{element::key_label, geometry::Axis, prelude::*};

pub(super) fn accordion() -> impl IntoElement {
    let single = signal(vec![SharedString::from("a")]);
    let multi = signal(vec![SharedString::from("m1"), SharedString::from("m3")]);

    view()
        .gap_4()
        .child(
            section_desc("单选折叠（默认展开第一项）", "一次仅展开一项，打开新项自动收起旧项。").child(
                ui::card_content().child(
                    ui::accordion()
                        .value(move || single.get())
                        .on_change(move |v: &Vec<SharedString>| single.set(v.clone()))
                        .child(
                            ui::accordion_item()
                                .value("a")
                                .child(ui::accordion_trigger().child("设计体系来自哪里？"))
                                .child(ui::accordion_panel().child(
                                    "基础样式与动效完全复用 nsh-longbridge，三层 Design Tokens 统一驱动。",
                                )),
                        )
                        .child(
                            ui::accordion_item()
                                .value("b")
                                .child(ui::accordion_trigger().child("移动端原生组件如何接入？"))
                                .child(ui::accordion_panel().child(
                                    "NativeList、液态玻璃按钮、原生 Select 等在 iOS/Android 自动走平台原生控件。",
                                )),
                        )
                        .child(
                            ui::accordion_item()
                                .value("c")
                                .disabled(true)
                                .child(ui::accordion_trigger().child("禁用条目（不可展开）"))
                                .child(ui::accordion_panel().child("禁用状态的内容。")),
                        ),
                ),
            ),
        )
        .child(
            section_desc("多项展开", "启用 multiple(true) 可同时展开多项，彼此状态互不干扰。").child(
                ui::card_content().child(
                    ui::accordion()
                        .multiple(true)
                        .value(move || multi.get())
                        .on_change(move |v: &Vec<SharedString>| multi.set(v.clone()))
                        .child(
                            ui::accordion_item()
                                .value("m1")
                                .child(ui::accordion_trigger().child("同时展开第一项"))
                                .child(
                                    ui::accordion_panel()
                                        .child("多项模式下点按其他条目不会收起已展开项。"),
                                ),
                        )
                        .child(
                            ui::accordion_item()
                                .value("m2")
                                .child(ui::accordion_trigger().child("独立切换第二项"))
                                .child(
                                    ui::accordion_panel().child("每项状态互不干扰，支持键盘导航。"),
                                ),
                        )
                        .child(
                            ui::accordion_item()
                                .value("m3")
                                .child(ui::accordion_trigger().child("默认同时展开第三项"))
                                .child(
                                    ui::accordion_panel().child("初始值包含 m1 与 m3 两项。"),
                                ),
                        ),
                ),
            ),
        )
}

pub(super) fn alert() -> impl IntoElement {
    let refreshed = signal(false);
    let retried = signal(false);
    let visible = signal(true);

    view()
        .gap_4()
        .child(
            section("基础与错误变体").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::alert()
                            .child(ui::icon().name(IconName::Info))
                            .child(ui::alert_title().child("提示信息"))
                            .child(
                                ui::alert_description()
                                    .child("当前已启用 nsh-longbridge 统一视觉规范。"),
                            ),
                    )
                    .child(
                        ui::alert()
                            .variant(AlertVariant::Destructive)
                            .child(ui::icon().name(IconName::TriangleAlert))
                            .child(ui::alert_title().child("同步失败"))
                            .child(ui::alert_description().child("请检查网络连接后重试。")),
                    ),
            ),
        )
        .child(
            section_desc(
                "附带交互操作与可关闭提示",
                "支持右侧操作按钮与独立状态更新。",
            )
            .child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::alert()
                            .child(ui::icon().name(IconName::Activity))
                            .child(ui::alert_title().child(text(move || {
                                if refreshed.get() {
                                    "内容已刷新"
                                } else {
                                    "有新内容"
                                }
                            })))
                            .child(
                                ui::alert_description().child("操作按钮可通过 alert_action 传入。"),
                            )
                            .child(
                                ui::alert_action().child(
                                    ui::button()
                                        .size(Size::Sm)
                                        .on_press(move |_: &_| refreshed.set(true))
                                        .child(text(move || {
                                            if refreshed.get() {
                                                "已刷新"
                                            } else {
                                                "刷新"
                                            }
                                        })),
                                ),
                            ),
                    )
                    .child(dynamic(move || {
                        if retried.get() {
                            ui::alert()
                                .child(ui::icon().name(IconName::CircleCheck))
                                .child(ui::alert_title().child("重试成功"))
                                .child(ui::alert_description().child("连接已恢复正常。"))
                                .child(
                                    ui::alert_action().child(
                                        ui::button()
                                            .variant(ButtonVariant::Outline)
                                            .size(Size::Sm)
                                            .on_press(move |_: &_| retried.set(false))
                                            .child("重试"),
                                    ),
                                )
                                .into_element()
                        } else {
                            ui::alert()
                                .variant(AlertVariant::Destructive)
                                .child(ui::icon().name(IconName::OctagonX))
                                .child(ui::alert_title().child("加载失败"))
                                .child(ui::alert_description().child("点按右侧按钮切换状态。"))
                                .child(
                                    ui::alert_action().child(
                                        ui::button()
                                            .size(Size::Sm)
                                            .on_press(move |_: &_| retried.set(true))
                                            .child("重试"),
                                    ),
                                )
                                .into_element()
                        }
                    }))
                    .child(dynamic(move || {
                        if visible.get() {
                            ui::alert()
                                .child(ui::icon().name(IconName::Check))
                                .child(ui::alert_title().child("这条提示可以关闭"))
                                .child(
                                    ui::alert_action().child(
                                        ui::button()
                                            .variant(ButtonVariant::Ghost)
                                            .size(Size::Sm)
                                            .on_press(move |_: &_| visible.set(false))
                                            .child("关闭"),
                                    ),
                                )
                                .into_element()
                        } else {
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .size(Size::Sm)
                                .on_press(move |_: &_| visible.set(true))
                                .child("重新显示提示")
                                .into_element()
                        }
                    }))
                    .child(
                        ui::alert()
                            .child(ui::spinner().size(Size::Sm))
                            .child(ui::alert_title().child("正在后台索引"))
                            .child(
                                ui::alert_description()
                                    .child("可将 Spinner 作为前置指示器传入 Alert。"),
                            ),
                    ),
            ),
        )
}

pub(super) fn avatar() -> impl IntoElement {
    view()
        .gap_4()
        .child(
            section("四档尺寸与在线角标").child(
                ui::card_content().child(
                    row()
                        .gap_4()
                        .child(ui::avatar().size(Size::Xs).name("XS"))
                        .child(ui::avatar().size(Size::Sm).name("Alice"))
                        .child(
                            ui::avatar()
                                .size(Size::Md)
                                .name("Ada Lovelace")
                                .child(ui::avatar_badge()),
                        )
                        .child(ui::avatar().size(Size::Lg).name("Linus Torvalds")),
                ),
            ),
        )
        .child(
            section_desc("重叠头像组", "支持任意头像与末尾剩余计数徽章。").child(
                ui::card_content().child(
                    ui::avatar_group()
                        .child(ui::avatar().name("Alice"))
                        .child(ui::avatar().name("Bob"))
                        .child(ui::avatar().name("Charlie"))
                        .child(ui::avatar().name("Diana"))
                        .child(ui::avatar_group_count().child("+5")),
                ),
            ),
        )
}

pub(super) fn badge() -> impl IntoElement {
    let unread = signal(5u32);

    view()
        .gap_4()
        .child(
            section("四种语义变体").child(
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
        .child(
            section("附带图标与动态计数").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        row()
                            .child(
                                ui::badge()
                                    .variant(BadgeVariant::Secondary)
                                    .child(ui::icon().name(IconName::CircleCheck).size(Size::Xs))
                                    .child("已验证"),
                            )
                            .child(
                                ui::badge()
                                    .variant(BadgeVariant::Outline)
                                    .child(text(move || format!("通知 {}", unread.get()))),
                            )
                            .child(
                                ui::badge()
                                    .variant(BadgeVariant::Destructive)
                                    .child(text(move || unread.get().to_string())),
                            ),
                    )
                    .child(
                        row()
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Outline)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| unread.update(|n| *n += 1))
                                    .child("通知 +1"),
                            )
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Ghost)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| unread.set(0))
                                    .child("清零"),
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
                            .child(ui::breadcrumb_item().child(ui::breadcrumb_ellipsis()))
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
    let picked = signal("尚未选择");

    view()
        .gap_4()
        .child(
            ui::card()
                .child(
                    ui::card_header()
                        .child(ui::card_title().child("工作区同步"))
                        .child(
                            ui::card_description()
                                .child("通过 header、action、content 与 footer 组织完整卡片。"),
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
                .child(
                    ui::card_content().child(text(move || format!("当前状态：{}", status.get()))),
                )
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
        .child(
            view()
                .flex_row()
                .gap_3()
                .child(
                    ui::card()
                        .flex_1()
                        .child(
                            ui::card_header()
                                .child(ui::card_title().child("并排卡片 A"))
                                .child(
                                    ui::card_description().child("两张卡片平分宽度，自动换行。"),
                                ),
                        )
                        .child(
                            ui::card_footer().child(
                                ui::button()
                                    .variant(ButtonVariant::Secondary)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| picked.set("选择了卡片 A"))
                                    .child("选择 A"),
                            ),
                        ),
                )
                .child(
                    ui::card()
                        .flex_1()
                        .child(
                            ui::card_header()
                                .child(ui::card_title().child("并排卡片 B"))
                                .child(ui::card_description().child("在深浅模式下保持清晰层级。")),
                        )
                        .child(
                            ui::card_footer().child(
                                ui::button()
                                    .variant(ButtonVariant::Secondary)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| picked.set("选择了卡片 B"))
                                    .child("选择 B"),
                            ),
                        ),
                ),
        )
        .child(note(move || format!("并排卡片状态：{}", picked.get())))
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
        ui::card().child(
            ui::card_content().child(
                ui::empty()
                    .child(
                        ui::empty_header()
                            .child(
                                ui::empty_media()
                                    .variant(EmptyMediaVariant::Icon)
                                    .child(ui::icon().name(IconName::Archive)),
                            )
                            .child(ui::empty_title().child("暂无笔记"))
                            .child(
                                ui::empty_description().child("点击下方按钮创建你的第一篇文档。"),
                            ),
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
            ),
        ),
    )
}

pub(super) fn filter_chip() -> impl IntoElement {
    let status = signal(Some(SharedString::from("进行中")));
    let priority = signal(Some(SharedString::from("高")));

    view().gap_4().child(
        section_desc(
            "FilterChip 筛选胶囊",
            "点击弹出选项面板，点右侧 × 快速清空当前条件。",
        )
        .child(
            ui::card_content()
                .gap_3()
                .child(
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
                        .child(
                            ui::popover()
                                .trigger(
                                    ui::filter_chip()
                                        .label("优先级")
                                        .value_text(move || priority.get())
                                        .on_clear(move || priority.set(None)),
                                )
                                .child(
                                    view()
                                        .gap_1()
                                        .child(
                                            ui::button()
                                                .variant(ButtonVariant::Ghost)
                                                .size(Size::Sm)
                                                .on_press(move |_: &_| {
                                                    priority.set(Some("高".into()))
                                                })
                                                .child("高"),
                                        )
                                        .child(
                                            ui::button()
                                                .variant(ButtonVariant::Ghost)
                                                .size(Size::Sm)
                                                .on_press(move |_: &_| {
                                                    priority.set(Some("普通".into()))
                                                })
                                                .child("普通"),
                                        ),
                                ),
                        ),
                )
                .child(text(move || {
                    format!(
                        "筛选：状态={} · 优先级={}",
                        status.get().as_deref().unwrap_or("全部"),
                        priority.get().as_deref().unwrap_or("全部")
                    )
                })),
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
                            )
                            .child(
                                ui::item_actions().child(
                                    ui::badge().variant(BadgeVariant::Secondary).child("自动"),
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
                    .child(ui::kbd().child(key_label("mod+s")))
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
                        .child(text("中间"))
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
    let pill = signal(SharedString::from("overview"));
    let line = signal(SharedString::from("activity"));

    view()
        .gap_4()
        .child(
            section("胶囊样式（Default）").child(
                ui::card_content().child(
                    ui::tabs()
                        .value(move || Some(pill.get()))
                        .on_change(move |v: &SharedString| pill.set(v.clone()))
                        .child(
                            ui::tabs_list()
                                .child(ui::tabs_trigger().value("overview").child("概览"))
                                .child(ui::tabs_trigger().value("activity").child("动态"))
                                .child(ui::tabs_trigger().value("settings").child("设置")),
                        )
                        .child(
                            ui::tabs_content()
                                .value("overview")
                                .child(note("项目整体状态与最近活动。")),
                        )
                        .child(
                            ui::tabs_content()
                                .value("activity")
                                .child(note("团队的最新操作记录会显示在这里。")),
                        )
                        .child(
                            ui::tabs_content()
                                .value("settings")
                                .child(note("管理项目偏好与成员权限。")),
                        ),
                ),
            ),
        )
        .child(
            section("下划线样式（Line）与禁用项").child(
                ui::card_content().child(
                    ui::tabs()
                        .value(move || Some(line.get()))
                        .on_change(move |v: &SharedString| line.set(v.clone()))
                        .child(
                            ui::tabs_list()
                                .variant(TabsVariant::Line)
                                .child(ui::tabs_trigger().value("overview").child("概览"))
                                .child(ui::tabs_trigger().value("activity").child("动态"))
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
                                .child(note("下划线风格适合内容分区导航。")),
                        )
                        .child(
                            ui::tabs_content()
                                .value("activity")
                                .child(note("带底部滑动指示条与禁用选项卡跳过。")),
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
                                        .child(TreeItem::new("src/ui/lists.rs", "lists.rs"))
                                        .child(TreeItem::new("src/ui/choices.rs", "choices.rs")),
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

    let rows = DataTableRows::new(4)
        .texts(
            "name",
            ["nsh-components", "nsh-longbridge", "nsh-core", "nsh-base"],
        )
        .texts("version", ["0.1.0", "0.1.0", "0.10.1", "0.10.1"])
        .texts("status", ["就绪", "已接入", "最新", "最新"]);

    view().gap_4().child(
        section("DataTable 虚拟化数据表格").child(
            ui::card_content().child(
                ui::data_table()
                    .h(px(220.))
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
        .bg(page_bg)
        .p_4()
        .gap_3()
        .child(note("拖动中间分割线可调整侧栏与主区宽度。"))
        .child(
            ui::resizable_panel_group()
                .flex_1()
                .min_h(px(280.))
                .rounded(px(12.))
                .bg(|| theme().card)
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
