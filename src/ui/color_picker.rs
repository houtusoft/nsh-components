//! 颜色选择器封装。基于 `nsh_base::color_picker` 并遵循 `nsh-longbridge` 语义令牌，
//! 便于后续上游补充官方 ColorPicker 后平滑替换。

use crate::theme::theme;
use nsh_base::{self as base, ColorChannel, ColorFormat, ColorPickerEvent};
use nsh_core::prelude::*;

/// 默认色板预设（用于 ColorPicker 组合面板与 NativeList 颜色行）。
pub const DEFAULT_SWATCHES: [u32; 8] = [
    0xef4444, 0xf97316, 0xeab308, 0x22c55e, 0x06b6d4, 0x3b82f6, 0x8b5cf6, 0xec4899,
];

/// 受控颜色选择器根容器。
pub fn color_picker() -> base::ColorPickerElement {
    base::color_picker().gap_3().w_full()
}

/// 二维饱和度/亮度选色区。
pub fn color_area() -> base::ColorAreaElement {
    base::color_area()
        .w_full()
        .h(px(180.))
        .rounded(px(10.))
        .overflow_hidden()
        .border_1()
        .border_color(|| theme().border)
        .thumb_style(|s| {
            s.size(px(20.))
                .rounded_full()
                .border_2()
                .border_color(white())
        })
}

/// 单通道颜色滑块（色相、亮度、饱和度、透明度等）。
pub fn color_slider(channel: ColorChannel) -> base::ColorSliderElement {
    base::color_slider()
        .channel(channel)
        .w_full()
        .h(px(28.))
        .justify_center()
        .track_style(|s| {
            s.h(px(14.))
                .rounded_full()
                .overflow_hidden()
                .border_1()
                .border_color(|| theme().border)
        })
        .thumb_style(|s| {
            s.size(px(20.))
                .rounded_full()
                .border_2()
                .border_color(white())
        })
}

/// 单个颜色色板按钮。
pub fn color_swatch() -> base::ColorSwatchElement {
    base::color_swatch()
        .size(px(28.))
        .rounded(px(6.))
        .border_1()
        .border_color(|| theme().border)
        .selected_style(|s| s.border_2().border_color(|| theme().ring))
}

/// 颜色值输入框（遵循 `nsh-longbridge` 输入框外观）。
pub fn color_field(format: ColorFormat) -> base::ColorFieldElement {
    base::color_field()
        .format(format)
        .accessibility_label("颜色值")
        .h(px(36.))
        .px_3()
        .rounded(px(8.))
        .border_1()
        .border_color(|| theme().input)
        .bg(|| theme().background)
        .text_color(|| theme().foreground)
        .focus(|s| s.border_color(|| theme().ring))
}

/// 颜色预览圆点（常用于 `NativeList` 颜色行或按钮触发器）。
pub fn color_dot(hex: u32, size: f32) -> View {
    view()
        .size(px(size))
        .rounded_full()
        .border_1()
        .border_color(|| theme().border)
        .bg(rgb(hex & 0xffffff))
}

/// 24 位 RGB 转为 `Hsla`。
pub fn hex_to_hsla(hex: u32) -> Hsla {
    Hsla::from(rgb(hex & 0xffffff))
}

/// `Hsla` 转为 24 位 RGB 整数。
pub fn hsla_to_hex(value: Hsla) -> u32 {
    let rgba: Rgba = value.into();
    let r = (rgba.r.clamp(0., 1.) * 255.).round() as u32;
    let g = (rgba.g.clamp(0., 1.) * 255.).round() as u32;
    let b = (rgba.b.clamp(0., 1.) * 255.).round() as u32;
    (r << 16) | (g << 8) | b
}

/// 紧凑组合取色面板（选色区 + 色相滑块 + Hex 输入 + 预设色板），可直接嵌入 Popover、Sheet 或 `NativeList` 颜色行。
pub fn color_picker_panel(
    value: impl Fn() -> Hsla + 'static,
    on_change: impl Fn(Hsla) + 'static,
) -> base::ColorPickerElement {
    let mut swatches = view().flex_row().flex_wrap().gap_2();
    for hex in DEFAULT_SWATCHES {
        swatches = swatches.child(
            color_swatch()
                .color(Some(hex_to_hsla(hex)))
                .accessibility_label(format!("#{hex:06x}")),
        );
    }
    color_picker()
        .value(move || Some(value()))
        .on_change(move |event: &ColorPickerEvent| {
            if let ColorPickerEvent::Change(next, _) = event {
                on_change(*next);
            }
        })
        .child(color_area().h(px(160.)).accessibility_label("饱和度和亮度"))
        .child(color_slider(ColorChannel::Hue).accessibility_label("色相"))
        .child(color_field(ColorFormat::Hex))
        .child(swatches)
}
