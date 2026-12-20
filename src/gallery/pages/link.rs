use crate::gallery::{note, row, section};
use crate::ui;
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let count = signal(0u32);
    view().gap_4().child(
        section("Link 文本超链接").child(
            ui::card_content()
                .gap_3()
                .child(note(
                    "基于 `nsh_base::link()` 保留系统链接与无障碍语义，使用主题主色。",
                ))
                .child(
                    row()
                        .child(
                            ui::link()
                                .on_press(move || count.update(|n| *n += 1))
                                .child(text("查看文档")),
                        )
                        .child(
                            ui::link()
                                .text_size(px(13.))
                                .on_press(move || count.update(|n| *n += 1))
                                .child(text("小号链接")),
                        )
                        .child(
                            ui::link()
                                .disabled(true)
                                .on_press(move || count.update(|n| *n += 1))
                                .child(text("禁用链接")),
                        ),
                )
                .child(text(move || format!("已触发 {} 次", count.get()))),
        ),
    )
}
