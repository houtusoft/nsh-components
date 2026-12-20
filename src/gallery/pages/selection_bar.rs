use crate::gallery::{row, section};
use crate::ui::{self, ButtonVariant, IconName, SelectionBarPlacement, Size};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let count = signal(2u32);
    let last = signal("尚未执行批量动作");

    view().gap_4().child(
        section("SelectionBar 浮动批量操作栏").child(
            ui::card_content()
                .gap_3()
                .child(
                    row()
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .size(Size::Sm)
                                .on_press(move |_: &_| count.update(|n| *n += 1))
                                .child("选中 +1"),
                        )
                        .child(text(move || {
                            format!("已选 {} 项 · {}", count.get(), last.get())
                        })),
                )
                .child(
                    view().relative().h(px(96.)).child(
                        ui::selection_bar()
                            .placement(SelectionBarPlacement::Container)
                            .count(move || count.get())
                            .on_clear(move || count.set(0))
                            .child(
                                ui::selection_bar_action()
                                    .icon(IconName::Archive)
                                    .label("归档")
                                    .on_press(move |_: &_| last.set("已归档所选项")),
                            )
                            .child(ui::selection_bar_separator())
                            .child(
                                ui::selection_bar_action()
                                    .icon(IconName::Trash2)
                                    .label("删除")
                                    .on_press(move |_: &_| {
                                        count.set(0);
                                        last.set("已删除所选项");
                                    }),
                            ),
                    ),
                ),
        ),
    )
}
