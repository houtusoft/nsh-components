use crate::gallery::{row, section};
use crate::ui::{self, Size, ToggleVariant};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let bold = signal(false);
    let pinned = signal(true);

    view()
        .gap_4()
        .child(
            section("基础切换按钮").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        row()
                            .child(
                                ui::toggle()
                                    .variant(ToggleVariant::Outline)
                                    .pressed(bold)
                                    .on_change(move |v: &bool| bold.set(*v))
                                    .accessibility_label("粗体")
                                    .child("粗体"),
                            )
                            .child(
                                ui::toggle()
                                    .variant(ToggleVariant::Default)
                                    .pressed(pinned)
                                    .on_change(move |v: &bool| pinned.set(*v))
                                    .child("置顶"),
                            )
                            .child(
                                ui::toggle()
                                    .variant(ToggleVariant::Outline)
                                    .disabled(true)
                                    .pressed(true)
                                    .child("禁用保持"),
                            ),
                    )
                    .child(text(move || if bold.get() { "已启用" } else { "未启用" })),
            ),
        )
        .child(
            section("四档尺寸").child(
                ui::card_content().child(
                    row()
                        .child(
                            ui::toggle()
                                .variant(ToggleVariant::Outline)
                                .size(Size::Xs)
                                .child("XS"),
                        )
                        .child(
                            ui::toggle()
                                .variant(ToggleVariant::Outline)
                                .size(Size::Sm)
                                .child("SM"),
                        )
                        .child(
                            ui::toggle()
                                .variant(ToggleVariant::Outline)
                                .size(Size::Md)
                                .child("MD"),
                        )
                        .child(
                            ui::toggle()
                                .variant(ToggleVariant::Outline)
                                .size(Size::Lg)
                                .child("LG"),
                        ),
                ),
            ),
        )
}
