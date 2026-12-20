use crate::gallery::section;
use crate::ui::{self, ButtonVariant, Size};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let width = signal("100%".to_string());
    view().gap_4().child(
        section("Popover 弹出面板").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::popover()
                        .trigger(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .child("打开 Popover"),
                        )
                        .child(
                            view()
                                .w(px(240.))
                                .gap_3()
                                .child(
                                    ui::popover_header()
                                        .child(ui::popover_title().child("图层尺寸"))
                                        .child(
                                            ui::popover_description()
                                                .child("调整当前面板的显示宽度。"),
                                        ),
                                )
                                .child(
                                    ui::input()
                                        .size(Size::Sm)
                                        .accessibility_label("宽度")
                                        .value(move || Some(SharedString::from(width.get())))
                                        .on_change(move |v: &String| width.set(v.clone())),
                                ),
                        ),
                )
                .child(text(move || format!("当前宽度：{}", width.get()))),
        ),
    )
}
