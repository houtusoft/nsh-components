use crate::gallery::{section, section_desc};
use crate::ui;
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let plan = signal(Some(SharedString::from("standard")));
    let layout = signal(Some(SharedString::from("grid")));

    view()
        .gap_4()
        .child(
            section_desc("配送方式（纵向）", "支持键盘上下切换与禁用项跳过。").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::radio_group()
                            .accessibility_label("配送方式")
                            .value(move || plan.get())
                            .on_change(move |v: &SharedString| plan.set(Some(v.clone())))
                            .child(
                                ui::radio_group_item()
                                    .value("standard")
                                    .child("标准配送（免费）"),
                            )
                            .child(
                                ui::radio_group_item()
                                    .value("express")
                                    .child("快速配送（次日达）"),
                            )
                            .child(
                                ui::radio_group_item()
                                    .value("overnight")
                                    .disabled(true)
                                    .child("次晨达（暂不可用）"),
                            ),
                    )
                    .child(text(move || match plan.get().as_deref() {
                        Some("express") => "已选择快速配送",
                        _ => "已选择标准配送",
                    })),
            ),
        )
        .child(
            section("横向排列与尺寸").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::radio_group()
                            .flex_row()
                            .flex_wrap()
                            .gap_4()
                            .accessibility_label("视图模式")
                            .value(move || layout.get())
                            .on_change(move |v: &SharedString| layout.set(Some(v.clone())))
                            .child(ui::radio_group_item().value("grid").child("网格"))
                            .child(ui::radio_group_item().value("list").child("列表"))
                            .child(ui::radio_group_item().value("board").child("看板")),
                    )
                    .child(text(move || {
                        format!("当前视图：{}", layout.get().as_deref().unwrap_or("-"))
                    })),
            ),
        )
}
