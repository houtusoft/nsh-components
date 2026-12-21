use crate::gallery::section_desc;
use crate::ui::{self, SelectItem, SelectMode, SelectValue};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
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
}
