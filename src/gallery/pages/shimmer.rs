use crate::gallery::section;
use crate::ui;
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    view().gap_4().child(
        section("Shimmer 流光加载文字").child(
            ui::card_content()
                .gap_2()
                .child(ui::shimmer().children("正在思考与检索上下文…"))
                .child(ui::shimmer().children("Generating response…")),
        ),
    )
}
