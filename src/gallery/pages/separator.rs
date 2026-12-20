use crate::gallery::section;
use crate::ui;
use nsh_core::{geometry::Axis, prelude::*};

pub fn render() -> impl IntoElement {
    view().gap_4().child(
        section("Separator 分割线").child(
            ui::card_content()
                .gap_3()
                .child(text("上方内容"))
                .child(ui::separator())
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .h(px(20.))
                        .gap_3()
                        .child(text("左侧"))
                        .child(ui::separator().orientation(Axis::Vertical))
                        .child(text("中间"))
                        .child(ui::separator().orientation(Axis::Vertical))
                        .child(text("右侧")),
                ),
        ),
    )
}
