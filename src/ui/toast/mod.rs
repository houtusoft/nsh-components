//! 保留 nsh-ui 的队列、计时和面板出口，只定制图标与移动端的横滑交互。
use nsh_core::{element::ImageSrc, prelude::*};
use nsh_ui::{
    IconName, ToastIcon, ToastKind, ToasterElement,
    components::toast::TOAST_ICON_SIZE,
    foundation::class::Classes,
    theme::{
        semantic::{DESTRUCTIVE, INFO, PRIMARY, SUCCESS, WARNING},
        theme,
    },
};

#[cfg(target_os = "android")]
mod android;
#[cfg(any(target_os = "android", test))]
mod drag;
#[cfg(target_os = "ios")]
mod ios;
#[cfg(any(target_os = "ios", target_os = "android", test))]
mod swipe;
#[cfg(not(any(target_os = "ios", target_os = "android")))]
pub use nsh_ui::{ToastBuilder, toast};
#[cfg(any(target_os = "ios", target_os = "android"))]
pub use swipe::{ToastBuilder, toast};

/// 根部挂载一次。可通过 `.render_icon(...)` 覆盖默认的语义图标。
pub fn toaster() -> ToasterElement {
    // 加载圆环继承图标颜色，其他状态由下方的 SVG 指定语义色。
    let t = theme();
    let host = nsh_ui::toaster()
        .icon_class(move || Some(Classes::new().color("", "text", t.color(PRIMARY)).build()))
        .render_icon(|icon: &ToastIcon| {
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
    // iOS 对带偏移的缩放矩阵插值时会漂移。横条加倍，中心放在起始边，
    // 超出的一半由上游的圆角容器裁剪，仍由原倒计时控制暂停和继续。
    let host = host.timer_style(|s| s.origin_center().min_w(relative(2.)).ms(relative(-1.)));
    #[cfg(any(target_os = "ios", target_os = "android"))]
    let host = swipe::attach(host);
    host
}
