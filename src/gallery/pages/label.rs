use crate::gallery::section_desc;
use crate::ui;
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let field_ref = component_ref::<ui::Input>();
    let bio_ref = component_ref::<ui::Textarea>();
    view().gap_4().child(
        section_desc("Label 聚焦绑定", "点击标签自动将焦点移至关联输入控件。").child(
            ui::card_content()
                .gap_3()
                .child(
                    view()
                        .gap_1()
                        .child(ui::label().html_for(field_ref).child("工作区名称"))
                        .child(
                            ui::input()
                                .component_ref(&field_ref)
                                .placeholder("点击上方标签可聚焦此处")
                                .accessibility_label("工作区名称"),
                        ),
                )
                .child(
                    view()
                        .gap_1()
                        .child(ui::label().html_for(bio_ref).child("简介"))
                        .child(
                            ui::textarea()
                                .component_ref(&bio_ref)
                                .placeholder("点击「简介」标签同样聚焦多行输入框")
                                .accessibility_label("简介"),
                        ),
                ),
        ),
    )
}
