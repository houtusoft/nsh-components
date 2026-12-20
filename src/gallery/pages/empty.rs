use crate::ui::{self, EmptyMediaVariant, IconName};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let created = signal(0u32);
    view().gap_4().child(
        ui::card().child(
            ui::card_content().child(
                ui::empty()
                    .child(
                        ui::empty_header()
                            .child(
                                ui::empty_media()
                                    .variant(EmptyMediaVariant::Icon)
                                    .child(ui::icon().name(IconName::Archive)),
                            )
                            .child(ui::empty_title().child("暂无笔记"))
                            .child(
                                ui::empty_description().child("点击下方按钮创建你的第一篇文档。"),
                            ),
                    )
                    .child(
                        ui::empty_content().child(
                            ui::button()
                                .icon(IconName::Plus)
                                .on_press(move |_: &_| created.update(|n| *n += 1))
                                .child(text(move || {
                                    if created.get() == 0 {
                                        "新建笔记".into()
                                    } else {
                                        format!("已创建 {} 次", created.get())
                                    }
                                })),
                        ),
                    ),
            ),
        ),
    )
}
