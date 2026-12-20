use crate::gallery::{section, section_desc};
use crate::ui;
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let content = signal(String::new());
    view()
        .gap_4()
        .child(
            section_desc("多行输入与字数统计", "自动随输入实时更新字数。").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::textarea()
                            .placeholder("写下本周的项目进展…")
                            .accessibility_label("项目进展")
                            .value(move || Some(SharedString::from(content.get())))
                            .on_change(move |v: &String| content.set(v.clone())),
                    )
                    .child(text(move || {
                        format!("已输入 {} 字", content.get().chars().count())
                    })),
            ),
        )
        .child(
            section("状态对比").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::textarea()
                            .disabled(true)
                            .default_value("已归档的备注内容不可编辑。"),
                    )
                    .child(
                        ui::textarea()
                            .invalid(true)
                            .default_value("内容长度不足 20 字。"),
                    ),
            ),
        )
}
