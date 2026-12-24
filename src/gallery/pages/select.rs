use crate::gallery::{section, section_desc};
use crate::theme::{PRESETS, theme};
use crate::ui::{self, NativeSelect, SelectItem, SelectMode, SelectValue};
use nsh_core::prelude::*;

type Selection = Signal<Option<SharedString>>;

fn modes() -> Vec<SelectItem> {
    vec![
        SelectItem::new("light", "浅色"),
        SelectItem::new("dark", "深色"),
        SelectItem::new("system", "跟随系统"),
    ]
}

fn colors() -> Vec<SelectItem> {
    PRESETS
        .iter()
        .map(|(key, _)| SelectItem::new(*key, *key))
        .collect()
}

fn sorting() -> Vec<SelectItem> {
    ["文件名", "修改时间", "创建时间"]
        .into_iter()
        .flat_map(|group| {
            ["升序", "降序"].map(move |order| {
                let label = format!("{group} · {order}");
                SelectItem::new(label.clone(), label).group(group)
            })
        })
        .collect()
}

fn bind(select: NativeSelect, state: Selection) -> AnyElement {
    select.bind(move || state.get(), move |id| state.set(Some(id)))
}

// 每组共用同一份受控值，切换任一入口都能同步比较两种样式。
fn comparison(label: &str, state: Selection, make: impl Fn() -> NativeSelect) -> View {
    let pair = |compact| {
        view()
            .flex_row()
            .items_center()
            .gap_2()
            .child(
                view()
                    .when(compact, |v| v.w(px(134.)))
                    .when(!compact, |v| v.flex_1())
                    .child(bind(make(), state)),
            )
            .when(compact, |v| {
                v.child(
                    view()
                        .flex_1()
                        .child(bind(make().native_trigger(true), state)),
                )
            })
    };
    view()
        .gap_2()
        .child(text(label.to_owned()).font_weight(FontWeight::MEDIUM))
        .child(pair(true))
        .child(pair(false))
        .child(bind(make().native_trigger(true), state))
}

pub fn render() -> impl IntoElement {
    let mode = signal(Some(SharedString::from("light")));
    let color = signal(Some(SharedString::from("ocean")));
    let order = signal(Some(SharedString::from("文件名 · 升序")));
    let empty = signal(None);
    let standard = signal(Some(SharedString::from("ocean")));
    let simple = |presentation| {
        ui::native_select(modes())
            .mode(presentation)
            .placeholder("选择外观")
    };
    let palette = |presentation| {
        let mut select = ui::native_select(colors())
            .mode(presentation)
            .placeholder("选择主题色");
        for (id, hex) in PRESETS {
            select = select.swatch(id, hex);
        }
        select
    };
    let grouped = || {
        ui::native_select(sorting())
            .mode(SelectMode::Sheet)
            .placeholder("排序方式")
    };
    let mut color_examples =
        ui::card_content()
            .gap_4()
            .child(comparison("主题色 · Sheet", color, || {
                palette(SelectMode::Sheet).sheet_title(false)
            }));
    let mut simple_examples =
        ui::card_content()
            .gap_4()
            .child(comparison("外观 · Sheet", mode, || {
                simple(SelectMode::Sheet).sheet_title(false)
            }));
    if cfg!(any(target_os = "ios", target_os = "android")) {
        color_examples = color_examples.child(comparison("原生菜单", color, || {
            palette(SelectMode::Dropdown)
        }));
        simple_examples = simple_examples.child(comparison("原生菜单", mode, || {
            simple(SelectMode::Dropdown)
        }));
    }
    if cfg!(target_os = "android") {
        color_examples = color_examples.child(comparison("Android 单选对话框", color, || {
            palette(SelectMode::Dialog)
        }));
    }
    if cfg!(target_os = "ios") {
        simple_examples =
            simple_examples.child(comparison("iOS 滚轮", mode, || simple(SelectMode::Wheel)));
        color_examples = color_examples.child(comparison("共享 Sheet", color, || {
            palette(SelectMode::CustomSheet).sheet_max_fraction(0.4)
        }));
    }
    let entries = vec![
        SelectItem::new("ocean", "海洋蓝").group("冷色调"),
        SelectItem::new("aqua", "青碧色").group("冷色调"),
        SelectItem::new("sakura", "樱花粉").group("暖色调"),
        SelectItem::new("sunset", "日落橙").group("暖色调"),
        SelectItem::new("locked", "锁定项")
            .group("暖色调")
            .disabled(true),
    ];
    view()
        .gap_4()
        .child(
            section_desc(
                "带色点的选择器",
                "对照普通触发器与 NativeTrigger，紧凑和通栏入口共用选中值。",
            )
            .child(color_examples),
        )
        .child(section("简单选择").child(simple_examples))
        .child(
            section("分组与高度").child(
                ui::card_content()
                    .gap_3()
                    .child(comparison("无标题分组", order, || {
                        grouped().sheet_title(false).sheet_group_titles(false)
                    }))
                    .child(text("分组标题 · 上限 260 pt"))
                    .child(bind(grouped().sheet_max_height(px(260.)), order))
                    .when(cfg!(target_os = "ios"), |v| {
                        v.child(text("可拖到全屏")).child(bind(
                            palette(SelectMode::Sheet).sheet_expandable(true),
                            color,
                        ))
                    })
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(text("隐藏箭头"))
                            .child(
                                view().w(px(128.)).child(bind(
                                    simple(SelectMode::Sheet)
                                        .native_trigger(true)
                                        .trigger_arrow(false),
                                    mode,
                                )),
                            ),
                    ),
            ),
        )
        .child(
            section("Basic 与表单状态").child(
                ui::card_content()
                    .gap_3()
                    .child(bind(palette(SelectMode::Basic), color))
                    .child(bind(
                        ui::native_select(modes()).placeholder("请选择外观"),
                        empty,
                    ))
                    .child(
                        ui::native_select(modes())
                            .disabled(true)
                            .placeholder("已禁用")
                            .bind(|| None, |_| {}),
                    )
                    .child(text("搜索与清除"))
                    .child(ui::native_select::basic_select(
                        ui::select()
                            .searchable(true)
                            .cleanable(true)
                            .placeholder("选择配色方案")
                            .accessibility_label("配色方案")
                            .items(entries)
                            .value(move || SelectValue::Controlled(standard.get()))
                            .on_change(move |v: &Option<SharedString>| standard.set(v.clone())),
                        false,
                    ))
                    .child(
                        text(move || {
                            format!(
                                "当前选择：{}",
                                standard.get().as_deref().unwrap_or("未选择")
                            )
                        })
                        .text_color(|| theme().muted_foreground),
                    ),
            ),
        )
}
