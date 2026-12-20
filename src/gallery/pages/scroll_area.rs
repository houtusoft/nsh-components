use crate::gallery::section;
use crate::theme::theme;
use crate::ui;
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    view().gap_4().child(
        section("ScrollArea 滚动区域").child(
            ui::card_content().child(
                ui::scroll_area()
                    .h(px(180.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(|| theme().border)
                    .child(
                        view()
                            .p_3()
                            .gap_2()
                            .children((1..=14).map(|i| text(format!("滚动条目 #{i:02}")))),
                    ),
            ),
        ),
    )
}
