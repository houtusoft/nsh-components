use crate::gallery::section_desc;
use crate::ui::{self, SelectItem, SelectMode, SelectValue};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let color = signal(Some(SharedString::from("ocean")));
    let mut variants = ui::card_content().gap_2();
    for (name, mode, system) in [
        ("跟随平台", SelectMode::Auto, false),
        ("系统按钮 · 居中菜单", SelectMode::Dropdown, true),
        ("Basic 分组菜单", SelectMode::Basic, false),
        ("iOS 原生 Sheet", SelectMode::Sheet, false),
        ("共享 Sheet", SelectMode::CustomSheet, false),
        ("iOS 滚轮", SelectMode::Wheel, false),
        ("Android 对话框", SelectMode::Dialog, false),
        ("系统按钮 · 共享 Sheet", SelectMode::CustomSheet, true),
        ("系统按钮 · iOS Sheet", SelectMode::Sheet, true),
        ("系统按钮 · iOS 滚轮", SelectMode::Wheel, true),
        ("系统按钮 · Android 对话框", SelectMode::Dialog, true),
    ] {
        if system && !cfg!(any(target_os = "ios", target_os = "android"))
            || mode.unsupported_reason().is_some()
            || mode == SelectMode::Sheet && !cfg!(target_os = "ios")
        {
            continue;
        }
        let items = crate::theme::PRESETS
            .iter()
            .enumerate()
            .map(|(index, (id, _))| {
                SelectItem::new(*id, *id).group(if index < 5 { "常用" } else { "更多" })
            })
            .chain([SelectItem::new("locked", "禁用颜色").disabled(true)])
            .collect();
        let mut select = ui::native_select(items)
            .mode(mode)
            .native_trigger(system)
            .placeholder("选择主题色");
        if system && mode == SelectMode::Dropdown {
            select = select
                .dropdown_align(nsh_core::overlay::Align::Center)
                .android_dropdown_width(px(248.));
        } else if system && mode == SelectMode::CustomSheet {
            select = select.sheet_max_height(px(260.));
        }
        for (id, hex) in crate::theme::PRESETS {
            select = select.swatch(id, hex);
        }
        variants = variants
            .child(text(name))
            .child(select.bind(move || color.get(), move |id| color.set(Some(id))));
    }
    let standard_val = signal(Some(SharedString::from("ocean")));
    let native_val = signal(Some(SharedString::from("system")));
    let sheet_val = signal(None::<SharedString>);

    let theme_items = vec![
        SelectItem::new("ocean", "海洋蓝").group("冷色调"),
        SelectItem::new("aqua", "青碧色").group("冷色调"),
        SelectItem::new("sakura", "樱花粉").group("暖色调"),
        SelectItem::new("sunset", "日落橙").group("暖色调"),
        SelectItem::new("locked", "锁定项").disabled(true),
    ];
    let mode_items = vec![
        SelectItem::new("light", "浅色"),
        SelectItem::new("dark", "深色"),
        SelectItem::new("system", "跟随系统"),
    ];

    view()
        .gap_4()
        .child(
            section_desc("Select（nsh-longbridge 标准选择器）", "支持分组、禁用项、搜索过滤与清除。").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::native_select::basic_select(
                            ui::select()
                                .searchable(true)
                                .cleanable(true)
                                .placeholder("选择配色方案")
                                .accessibility_label("配色方案")
                                .items(theme_items.clone())
                                .value(move || SelectValue::Controlled(standard_val.get()))
                                .on_change(move |v: &Option<SharedString>| standard_val.set(v.clone())),
                            false,
                        ),
                    )
                    .child(
                        ui::select()
                            .w_full()
                            .disabled(true)
                            .placeholder("禁用状态选择器")
                            .items(mode_items.clone()),
                    )
                    .child(text(move || {
                        format!(
                            "当前选择：{}",
                            standard_val.get().as_deref().unwrap_or("未选择")
                        )
                    })),
            ),
        )
        .child(
            section_desc(
                "NativeSelect（移动端系统菜单 / Wheel / Sheet / Dialog）",
                "iOS 支持 Dropdown、Wheel 与原生 Sheet，Android 支持 Dropdown 与 Dialog；桌面端自动回退 nsh-longbridge::Select。",
            )
            .child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::native_select(mode_items.clone())
                            .mode(SelectMode::Auto)
                            .placeholder("外观模式（Auto）")
                            .bind(
                                move || native_val.get(),
                                move |id| native_val.set(Some(id)),
                            ),
                    )
                    .child(
                        ui::native_select(mode_items.clone())
                            .mode(SelectMode::Sheet)
                            .placeholder("以 Sheet 弹出选择")
                            .bind(move || sheet_val.get(), move |id| sheet_val.set(Some(id))),
                    )
                    .child(
                        ui::native_select(mode_items.clone())
                            .mode(SelectMode::Wheel)
                            .native_trigger(true)
                            .placeholder("iOS Wheel 滚轮选择")
                            .bind(
                                move || native_val.get(),
                                move |id| native_val.set(Some(id)),
                            ),
                    )
                    .child(
                        ui::native_select(mode_items)
                            .disabled(true)
                            .placeholder("原生选择器（禁用）")
                            .bind(|| Some(SharedString::from("light")), |_| {}),
                    )
                    .child(text(move || {
                        format!(
                            "Auto/Wheel：{} · Sheet：{}",
                            native_val.get().as_deref().unwrap_or("未选择"),
                            sheet_val.get().as_deref().unwrap_or("未选择")
                        )
                    })),
            ),
        )
        .child(section_desc("带色点的选择器","不同模式共用同一个选中值，可对照触发器、分组和禁用项。").child(variants))
}
