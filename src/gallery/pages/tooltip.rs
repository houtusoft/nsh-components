use crate::gallery::{row, section};
use crate::ui::{self, ButtonVariant, IconName};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    view().gap_4().child(
        section("Tooltip 悬停与焦点提示").child(
            ui::card_content().child(
                row()
                    .child(
                        view().tooltip(ui::tooltip().child("保存当前修改")).child(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .child("悬停或聚焦"),
                        ),
                    )
                    .child(
                        view().tooltip(ui::tooltip().child("新建文档")).child(
                            ui::button()
                                .variant(ButtonVariant::Ghost)
                                .icon_only(true)
                                .icon(IconName::Plus)
                                .accessibility_label("新建文档"),
                        ),
                    ),
            ),
        ),
    )
}
