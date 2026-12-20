use crate::gallery::note;
use crate::ui::{self, ButtonVariant, Size};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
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
