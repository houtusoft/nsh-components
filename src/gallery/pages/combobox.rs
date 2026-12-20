use crate::gallery::section_desc;
use crate::ui::{self, SelectItem};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let selected = signal(vec![SharedString::from("rust")]);
    let items = vec![
        SelectItem::new("rust", "Rust").group("系统与原生"),
        SelectItem::new("swift", "Swift").group("系统与原生"),
        SelectItem::new("kotlin", "Kotlin").group("系统与原生"),
        SelectItem::new("ts", "TypeScript").group("前端与脚本"),
        SelectItem::new("python", "Python").group("前端与脚本"),
    ];

    view().gap_4().child(
        section_desc(
            "Combobox 可搜索多选",
            "输入关键词过滤选项，支持多选标签与一键清空。",
        )
        .child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::combobox()
                        .w_full()
                        .multiple(true)
                        .cleanable(true)
                        .items(items)
                        .value(move || Some(selected.get()))
                        .on_change(move |v: &Vec<SharedString>| selected.set(v.clone()))
                        .placeholder("搜索并选择技术栈")
                        .accessibility_label("技术栈"),
                )
                .child(text(move || format!("已选 {} 项", selected.get().len()))),
        ),
    )
}
