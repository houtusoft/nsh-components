//! 可嵌入的示例内容。窗口和导航由宿主创建。

use crate::{theme::theme, ui};
use nsh_core::prelude::*;

/// 展示主题绑定和本地交互，用于验证示例应用与嵌入入口。
pub fn home() -> impl IntoElement {
    let count = signal(0_u32);
    ui::view()
        .flex_1()
        .p_safe_area()
        .items_center()
        .justify_center()
        .gap_4()
        .bg(move || theme().background)
        .text_color(move || theme().foreground)
        .child(ui::text("nsh-components").text_size(px(30.0)))
        .child(ui::text("组件示例").text_color(move || theme().muted_foreground))
        .child(
            ui::button()
                .px_5()
                .py_3()
                .rounded(px(10.0))
                .bg(move || theme().primary)
                .text_color(move || theme().primary_foreground)
                .on_press(move || count.update(|n| *n += 1))
                .child(ui::text(move || format!("点击次数 · {}", count.get()))),
        )
}
