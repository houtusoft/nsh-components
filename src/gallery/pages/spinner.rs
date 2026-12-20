use crate::gallery::{row, section};
use crate::ui::{self, ButtonVariant, Size};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let running = signal(true);
    view().gap_4().child(
        section("Spinner 加载指示器").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::button()
                        .variant(ButtonVariant::Outline)
                        .size(Size::Sm)
                        .on_press(move |_: &_| running.update(|v| *v = !*v))
                        .child(text(move || {
                            if running.get() {
                                "停止加载"
                            } else {
                                "开始加载"
                            }
                        })),
                )
                .child(when(running, || {
                    row()
                        .gap_4()
                        .child(ui::spinner().size(Size::Xs))
                        .child(ui::spinner().size(Size::Sm).accessibility_label("正在保存"))
                        .child(ui::spinner().size(Size::Md))
                        .child(ui::spinner().size(Size::Lg))
                })),
        ),
    )
}
