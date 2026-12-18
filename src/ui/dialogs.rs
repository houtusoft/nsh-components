//! 系统原生弹窗、iOS 原生 Sheet 与面向后续对标 Burnt 的原生 Toast 扩展口子。
//! 通用跨平台 Dialog、AlertDialog、Sheet、Toaster 请直接使用 `ui::dialog`、`ui::alert_dialog`、`ui::sheet`、`ui::toaster` / `ui::toast`（来自 `nsh-longbridge`）。

use nsh_core::prelude::*;

#[cfg(target_os = "ios")]
mod ios;
#[cfg(target_os = "ios")]
pub(crate) use ios::register_ios;
#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
pub(crate) use android::register_android;

/// 系统原生弹窗 / ActionSheet（iOS `UIAlertController` / Android `AlertDialog`），直接透传 `nsh_base::alert_dialog`。
pub use nsh_base::alert_dialog as native_dialog;

/// iOS 原生模态 Sheet（`PageSheet` / `FormSheet`，支持 `detents`、系统抓手与内部导航栈）。
/// 非 iOS 目标返回普通 `nsh_base::dialog()` 以便跨平台代码无需条件编译即可复用。
pub fn native_sheet(form: bool) -> nsh_core::element::Dialog {
    let dialog = nsh_base::dialog();
    #[cfg(target_os = "ios")]
    {
        dialog
            .presentation(if form {
                ModalPresentation::FormSheet
            } else {
                ModalPresentation::PageSheet
            })
            .grabber(true)
    }
    #[cfg(not(target_os = "ios"))]
    {
        let _ = form;
        dialog.animation(ModalAnimation::Fade)
    }
}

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
