use crate::gallery::section_desc;
use crate::ui::{self, Size};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let quantity = signal(Some(2.0_f64));
    let percent = signal(Some(25.0_f64));

    view().gap_4().child(
        section_desc("NumberInput 数值步进", "支持范围限制、步长与禁用态。").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::number_input()
                        .value(move || quantity.get())
                        .on_change(move |v: &Option<f64>| quantity.set(*v))
                        .min(1.0)
                        .max(99.0)
                        .accessibility_label("数量"),
                )
                .child(text(move || format!("当前数量：{:?}", quantity.get())))
                .child(
                    ui::number_input()
                        .size(Size::Sm)
                        .step(5.0)
                        .min(0.0)
                        .max(100.0)
                        .value(move || percent.get())
                        .on_change(move |v: &Option<f64>| percent.set(*v))
                        .accessibility_label("步进 5"),
                )
                .child(
                    ui::number_input()
                        .disabled(true)
                        .default_value(Some(10.0))
                        .accessibility_label("禁用数值"),
                ),
        ),
    )
}
