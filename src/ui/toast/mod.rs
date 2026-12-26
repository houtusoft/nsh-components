//! 保留 nsh-ui 的队列、计时和面板出口，只定制图标与 iOS 的横滑交互。
use nsh_core::{element::ImageSrc, prelude::*};
use nsh_ui::{
    IconName, ToastIcon, ToastKind, ToasterElement,
    components::toast::TOAST_ICON_SIZE,
    theme::{
        semantic::{DESTRUCTIVE, INFO, SUCCESS, WARNING},
        theme,
    },
};

#[cfg(target_os = "ios")]
mod ios;
#[cfg(any(target_os = "ios", test))]
mod swipe;
#[cfg(not(target_os = "ios"))]
pub use nsh_ui::{ToastBuilder, toast};
#[cfg(target_os = "ios")]
pub use swipe::{ToastBuilder, toast};

/// 根部挂载一次。可通过 `.render_icon(...)` 覆盖默认的语义图标。
pub fn toaster() -> ToasterElement {
    let host = nsh_ui::toaster().render_icon(|icon: &ToastIcon| {
        let (glyph, token) = match icon.kind {
            ToastKind::Info => (IconName::Info, INFO),
            ToastKind::Success => (IconName::CircleCheck, SUCCESS),
            ToastKind::Warning => (IconName::TriangleAlert, WARNING),
            ToastKind::Error => (IconName::OctagonX, DESTRUCTIVE),
            // 普通消息和加载动画由上游处理。
            ToastKind::Default | ToastKind::Loading => return view().into_element(),
        };
        let t = theme();
        svg(ImageSrc::svg_markup(glyph.markup()))
            .size(move || t.length(TOAST_ICON_SIZE))
            .text_color(move || t.color(token))
            .accessibility_elements_hidden(true)
            .into_element()
    });
    #[cfg(target_os = "ios")]
    let host = ios::attach(host);
    host
}
