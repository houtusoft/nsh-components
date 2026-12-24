use crate::gallery::{note, row, section, section_desc};
use crate::ui::{self, ButtonVariant, Size};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let value = signal(35.0_f32);
    view()
        .gap_4()
        .child(
            section_desc("可控进度条", "点击下方按钮调节上传进度。").child(
                ui::card_content()
                    .gap_3()
                    .child(text(move || format!("{:.0}%", value.get())))
                    .child(
                        ui::progress()
                            .value(move || value.get())
                            .accessibility_label("上传进度"),
                    )
                    .child(
                        row()
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Outline)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| {
                                        value.update(|v| *v = (*v - 15.).max(0.))
                                    })
                                    .child("-15"),
                            )
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Outline)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| {
                                        value.update(|v| *v = (*v + 15.).min(100.))
                                    })
                                    .child("+15"),
                            )
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Secondary)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| value.set(100.))
                                    .child("完成"),
                            )
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Ghost)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| value.set(0.))
                                    .child("重置"),
                            ),
                    ),
            ),
        )
        .child(
            section("不确定进度（Indeterminate）").child(
                ui::card_content()
                    .gap_3()
                    .child(note("总进度未知时循环播放，开启减少动态效果时静止。"))
                    .child(
                        ui::progress()
                            .indeterminate(true)
                            .accessibility_label("加载中"),
                    ),
            ),
        )
}
