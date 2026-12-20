//! 补充基础展示组件。常规展示组件（Card、Badge、Avatar、Alert、Icon 等）直接复用 `nsh-longbridge`。

use crate::theme::theme;
use nsh_core::prelude::*;

/// 遵循 `nsh-longbridge` 令牌的轻量文本超链接，底层使用 `nsh_base::link()` 以保留系统链接与读屏语义。
pub fn link() -> nsh_base::LinkElement {
    nsh_base::link()
        .self_start()
        .text_color(|| theme().primary)
        .underline()
        .py_1()
        .ring_color(|| theme().ring)
        .focus_visible(|s| s.ring(px(2.)))
        .hover(|s| s.opacity(0.8))
        .active(|s| s.opacity(0.6))
        .disabled_style(|s| s.opacity(0.5))
}
