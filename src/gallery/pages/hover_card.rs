use crate::gallery::{note, section};
use crate::ui::{self, ButtonVariant};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    view().gap_4().child(
        section("HoverCard 悬停预览卡片").child(
            ui::card_content().child(
                ui::hover_card()
                    .trigger(
                        ui::button()
                            .variant(ButtonVariant::Link)
                            .child("@nsh-longbridge"),
                    )
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(ui::avatar().name("NSH"))
                            .child(
                                view()
                                    .gap_1()
                                    .child(text("nsh-longbridge").font_weight(FontWeight::SEMIBOLD))
                                    .child(note("长桥官方 NSH 标准样式组件库")),
                            ),
                    ),
            ),
        ),
    )
}
