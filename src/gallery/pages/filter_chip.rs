use crate::gallery::{row, section_desc};
use crate::ui::{self, ButtonVariant, Size};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let status = signal(Some(SharedString::from("进行中")));
    let priority = signal(Some(SharedString::from("高")));

    view().gap_4().child(
        section_desc(
            "FilterChip 筛选胶囊",
            "点击弹出选项面板，点右侧 × 快速清空当前条件。",
        )
        .child(
            ui::card_content()
                .gap_3()
                .child(
                    row()
                        .child(
                            ui::popover()
                                .trigger(
                                    ui::filter_chip()
                                        .label("状态")
                                        .value_text(move || status.get())
                                        .on_clear(move || status.set(None)),
                                )
                                .child(
                                    view()
                                        .gap_1()
                                        .child(
                                            ui::button()
                                                .variant(ButtonVariant::Ghost)
                                                .size(Size::Sm)
                                                .on_press(move |_: &_| {
                                                    status.set(Some("进行中".into()))
                                                })
                                                .child("进行中"),
                                        )
                                        .child(
                                            ui::button()
                                                .variant(ButtonVariant::Ghost)
                                                .size(Size::Sm)
                                                .on_press(move |_: &_| {
                                                    status.set(Some("已完成".into()))
                                                })
                                                .child("已完成"),
                                        ),
                                ),
                        )
                        .child(
                            ui::popover()
                                .trigger(
                                    ui::filter_chip()
                                        .label("优先级")
                                        .value_text(move || priority.get())
                                        .on_clear(move || priority.set(None)),
                                )
                                .child(
                                    view()
                                        .gap_1()
                                        .child(
                                            ui::button()
                                                .variant(ButtonVariant::Ghost)
                                                .size(Size::Sm)
                                                .on_press(move |_: &_| {
                                                    priority.set(Some("高".into()))
                                                })
                                                .child("高"),
                                        )
                                        .child(
                                            ui::button()
                                                .variant(ButtonVariant::Ghost)
                                                .size(Size::Sm)
                                                .on_press(move |_: &_| {
                                                    priority.set(Some("普通".into()))
                                                })
                                                .child("普通"),
                                        ),
                                ),
                        ),
                )
                .child(text(move || {
                    format!(
                        "筛选：状态={} · 优先级={}",
                        status.get().as_deref().unwrap_or("全部"),
                        priority.get().as_deref().unwrap_or("全部")
                    )
                })),
        ),
    )
}
