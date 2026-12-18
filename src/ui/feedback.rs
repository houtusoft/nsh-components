//! 平台专属反馈容器：iOS 26 液态玻璃（`UIGlassEffect`）与跨平台表面降级。
//! Progress、Skeleton、Shimmer、Spinner 均直接复用 `nsh-longbridge`。

use crate::theme::theme;
pub use nsh_core::GlassEffect;
use nsh_core::{element::View, prelude::*};

/// 查询当前运行环境是否提供 UIKit `UIGlassEffect`（iOS 26+）。其他平台返回 `false`。
pub fn ios_glass_available() -> bool {
    #[cfg(target_os = "ios")]
    {
        objc2::runtime::AnyClass::get(c"UIGlassEffect").is_some()
    }
    #[cfg(not(target_os = "ios"))]
    {
        false
    }
}

/// 液态玻璃材质容器：iOS 26+ 使用 NSH 原生 `glass_effect`，其余平台按 `nsh-longbridge` 卡片表面降级。
pub fn glass_effect(style: GlassEffect, interactive: bool) -> View {
    let root = view().rounded(px(24.)).overflow_hidden();
    if style == GlassEffect::None {
        return root;
    }
    if ios_glass_available() {
        root.glass_effect(if interactive {
            style.interactive()
        } else {
            style.into()
        })
    } else {
        root.bg(|| theme().card)
            .text_color(|| theme().card_foreground)
            .border_1()
            .border_color(|| theme().border)
    }
}
