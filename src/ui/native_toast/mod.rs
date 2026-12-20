//! 面向后续对标 Burnt 的移动端原生 Toast 扩展口子。
//! 跨平台自绘通知请优先使用 `ui::toast(...)` + `ui::toaster()`（来自 `nsh-longbridge`）。

use nsh_core::prelude::*;

#[cfg(target_os = "ios")]
mod ios;
#[cfg(target_os = "ios")]
pub(crate) use ios::register_ios;
#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
pub(crate) use android::register_android;

/// 预留的移动端原生 Toast 类型（后续对标 Burnt 实现系统级顶部提示与 HUD）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NativeToastKind {
    #[default]
    Plain,
    Success,
    Error,
    Loading,
}

/// 预留的移动端原生 Toast 展示参数。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeToastOptions {
    pub title: String,
    pub subtitle: String,
    pub kind: NativeToastKind,
}

impl NativeToastOptions {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            subtitle: String::new(),
            kind: NativeToastKind::Plain,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    pub fn kind(mut self, kind: NativeToastKind) -> Self {
        self.kind = kind;
        self
    }

    fn formatted(&self) -> String {
        if self.subtitle.is_empty() {
            self.title.clone()
        } else {
            format!("{}\n{}", self.title, self.subtitle)
        }
    }
}

/// 原生 Toast 宿主视图入口（当前为 iOS/Android 桥接占位实现，桌面端回退 `nsh-longbridge` 卡片提示）。
/// 跨平台自绘通知请优先使用 `ui::toast(...)` + `ui::toaster()`。
pub fn native_toast_banner(options: NativeToastOptions) -> AnyElement {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        native("nsh-components/toast")
            .prop(
                "message",
                serde_json::json!({
                    "loading": options.kind == NativeToastKind::Loading,
                    "text": options.formatted(),
                }),
            )
            .w_full()
            .h(px(80.))
            .pointer_events(PointerEvents::None)
            .into_element()
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        use crate::theme::theme;
        view()
            .pointer_events(PointerEvents::None)
            .p_3()
            .rounded(px(12.))
            .bg(|| theme().popover)
            .border_1()
            .border_color(|| theme().border)
            .text_color(|| theme().popover_foreground)
            .child(text(options.formatted()))
            .into_element()
    }
}
