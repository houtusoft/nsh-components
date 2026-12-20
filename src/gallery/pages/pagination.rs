use crate::gallery::section;
use crate::ui::{self, Size};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let page = signal(2u32);
    view().gap_4().child(
        section("Pagination 分页器").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::pagination()
                        .size(Size::Sm)
                        .page(move || page.get())
                        .total_pages(10)
                        .on_change(move |next: &u32| page.set(*next))
                        .accessibility_label("结果分页"),
                )
                .child(text(move || format!("当前第 {} / 10 页", page.get()))),
        ),
    )
}
