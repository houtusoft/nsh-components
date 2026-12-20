use crate::gallery::{row, section};
use crate::ui;
use nsh_base::{ColorChannel, ColorFormat, ColorPickerEvent};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let value = signal(ui::hex_to_hsla(0x3b82f6));

    let mut swatches = row();
    for hex in ui::DEFAULT_SWATCHES {
        swatches = swatches.child(
            ui::color_swatch()
                .color(Some(ui::hex_to_hsla(hex)))
                .accessibility_label(format!("#{hex:06x}")),
        );
    }

    view()
        .gap_4()
        .child(
            section("ColorPicker（遵循 nsh-longbridge 令牌）").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        row()
                            .child(dynamic(move || {
                                ui::color_dot(ui::hsla_to_hex(value.get()), 24.)
                            }))
                            .child(text(move || {
                                format!("当前颜色：#{:06x}", ui::hsla_to_hex(value.get()))
                            })),
                    )
                    .child(
                        ui::color_picker()
                            .value(move || Some(value.get()))
                            .on_change(move |event: &ColorPickerEvent| {
                                if let ColorPickerEvent::Change(v, _) = event {
                                    value.set(*v);
                                }
                            })
                            .child(
                                ui::color_area()
                                    .h(px(220.))
                                    .accessibility_label("饱和度和亮度"),
                            )
                            .child(ui::color_slider(ColorChannel::Hue).accessibility_label("色相"))
                            .child(
                                ui::color_slider(ColorChannel::Brightness)
                                    .accessibility_label("亮度"),
                            )
                            .child(
                                ui::color_slider(ColorChannel::Alpha).accessibility_label("透明度"),
                            )
                            .child(ui::color_field(ColorFormat::Hex))
                            .child(swatches),
                    ),
            ),
        )
        .child(
            section("紧凑 Popover 取色（可嵌入 NativeList）").child(
                ui::card_content().gap_3().child(
                    ui::popover()
                        .trigger(
                            ui::button().variant(ui::ButtonVariant::Outline).child(
                                row()
                                    .child(dynamic(move || {
                                        ui::color_dot(ui::hsla_to_hex(value.get()), 14.)
                                    }))
                                    .child(text(move || {
                                        format!("选择颜色 #{:06x}", ui::hsla_to_hex(value.get()))
                                    })),
                            ),
                        )
                        .child(view().w(px(260.)).child(ui::color_picker_panel(
                            move || value.get(),
                            move |next| value.set(next),
                        ))),
                ),
            ),
        )
}
