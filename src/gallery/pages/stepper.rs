use crate::gallery::{row, section};
use crate::ui::{self, ButtonVariant, Size};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let step = signal(2u32);
    view().gap_4().child(
        section("Stepper 步骤向导").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::stepper()
                        .step(move || step.get())
                        .selectable(true)
                        .on_change(move |next: &u32| step.set(*next))
                        .accessibility_label("配置步骤")
                        .child(
                            ui::stepper_item()
                                .step(1)
                                .description(Some("连接仓库".into()))
                                .child("准备"),
                        )
                        .child(
                            ui::stepper_item()
                                .step(2)
                                .description(Some("选择主题".into()))
                                .child("定制"),
                        )
                        .child(
                            ui::stepper_item()
                                .step(3)
                                .description(Some("构建打包".into()))
                                .child("发布"),
                        ),
                )
                .child(
                    row()
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .size(Size::Sm)
                                .on_press(move |_: &_| {
                                    step.update(|s| *s = (*s).saturating_sub(1).max(1))
                                })
                                .child("上一步"),
                        )
                        .child(
                            ui::button()
                                .size(Size::Sm)
                                .on_press(move |_: &_| step.update(|s| *s = (*s + 1).min(3)))
                                .child("下一步"),
                        ),
                ),
        ),
    )
}
