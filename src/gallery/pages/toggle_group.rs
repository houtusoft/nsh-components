use crate::gallery::section_desc;
use crate::ui::{self, Size, ToggleVariant};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let formats = signal(vec![SharedString::from("bold")]);
    let align = signal(SharedString::from("left"));

    view()
        .gap_4()
        .child(
            section_desc("多选 ToggleGroup", "允许同时激活多项格式，按状态回显。").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::toggle_group()
                            .multiple(true)
                            .variant(ToggleVariant::Outline)
                            .value(move || Some(formats.get()))
                            .on_change(move |v: &Vec<SharedString>| formats.set(v.clone()))
                            .accessibility_label("文本格式")
                            .child(ui::toggle_group_item().value("bold").child("粗体"))
                            .child(ui::toggle_group_item().value("italic").child("斜体"))
                            .child(ui::toggle_group_item().value("underline").child("下划线")),
                    )
                    .child(text(move || {
                        let list = formats.get();
                        if list.is_empty() {
                            "已选：无".into()
                        } else {
                            format!(
                                "已选：{}",
                                list.iter()
                                    .map(AsRef::as_ref)
                                    .collect::<Vec<_>>()
                                    .join("、")
                            )
                        }
                    })),
            ),
        )
        .child(
            section_desc("单选 ToggleGroup", "用于对齐方式等互斥选择。").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::toggle_group()
                            .variant(ToggleVariant::Outline)
                            .size(Size::Sm)
                            .value(move || Some(vec![align.get()]))
                            .on_change(move |v: &Vec<SharedString>| {
                                if let Some(first) = v.first() {
                                    align.set(first.clone());
                                }
                            })
                            .accessibility_label("对齐方式")
                            .child(ui::toggle_group_item().value("left").child("左对齐"))
                            .child(ui::toggle_group_item().value("center").child("居中"))
                            .child(ui::toggle_group_item().value("right").child("右对齐")),
                    )
                    .child(text(move || format!("当前对齐：{}", align.get()))),
            ),
        )
}
