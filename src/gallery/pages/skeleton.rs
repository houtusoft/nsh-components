use crate::gallery::{note, section, section_desc};
use crate::ui::{self, ButtonVariant, Size};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let loading = signal(true);
    view()
        .gap_4()
        .child(
            section_desc(
                "切换骨架与真实内容",
                "点击按钮在加载态与已加载卡片之间切换。",
            )
            .child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::button()
                            .variant(ButtonVariant::Outline)
                            .size(Size::Sm)
                            .on_press(move |_: &_| loading.update(|v| *v = !*v))
                            .child(text(move || {
                                if loading.get() {
                                    "显示内容"
                                } else {
                                    "重新加载"
                                }
                            })),
                    )
                    .child(dynamic(move || {
                        if loading.get() {
                            view()
                                .flex_row()
                                .items_center()
                                .gap_3()
                                .child(ui::skeleton().size(px(44.)).rounded_full())
                                .child(
                                    view()
                                        .flex_1()
                                        .gap_2()
                                        .child(ui::skeleton().h(px(14.)).w(relative(0.6)))
                                        .child(ui::skeleton().h(px(12.)).w(relative(0.85))),
                                )
                                .into_element()
                        } else {
                            view()
                                .flex_row()
                                .items_center()
                                .gap_3()
                                .child(ui::avatar().name("设计团队"))
                                .child(
                                    view()
                                        .gap_1()
                                        .child(text("设计团队").font_weight(FontWeight::SEMIBOLD))
                                        .child(note("内容加载完成")),
                                )
                                .into_element()
                        }
                    })),
            ),
        )
        .child(
            section("文章段落骨架").child(
                ui::card_content()
                    .gap_2()
                    .child(ui::skeleton().h(px(120.)).w_full().rounded(px(10.)))
                    .child(ui::skeleton().h(px(16.)).w(relative(0.75)))
                    .child(ui::skeleton().h(px(12.)).w_full())
                    .child(ui::skeleton().h(px(12.)).w(relative(0.5))),
            ),
        )
}
