//! 系统原生弹窗、`NativeSheet`（iOS 原生 Sheet，非 iOS 自动回退通用 `Sheet`）与面向后续对标 Burnt 的原生 Toast 扩展口子。
//! 通用跨平台 Dialog、AlertDialog、Sheet、Toaster 请直接使用 `ui::dialog`、`ui::alert_dialog`、`ui::sheet`、`ui::toaster` / `ui::toast`（来自 `nsh-longbridge`）。

use nsh_core::{
    element::{StyleRefinement, os, safe_area, window},
    platform::Os,
    prelude::*,
};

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

/// 当前运行平台是否支持系统原生 Sheet（iOS `UISheetPresentationController`）。
/// 返回 `false` 时，[`NativeSheet`] 会自动调用通用的 `nsh-longbridge::Sheet` 底部抽屉实现。
pub fn native_sheet_uses_platform_modal() -> bool {
    os() == Os::Ios
}

/// [`NativeSheet`] 组件属性。
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NativeSheetProps {
    /// 是否打开（受控状态）。
    #[prop(default)]
    pub open: Prop<bool>,
    /// iOS 模态形态：`false` 为 `PageSheet`（默认），`true` 为 `FormSheet`（iPad 居中表单）。
    #[prop(default)]
    pub form: Prop<bool>,
    /// 停靠高度档位（iOS 透传给 `UISheetPresentationController`；其他平台按目标档位映射通用 `Sheet` 高度）。
    #[prop(default)]
    pub detents: Prop<Vec<SheetDetent>>,
    /// 当前受控停靠档位（可选）。
    pub detent: Prop<Option<SheetDetent>>,
    /// 初始默认停靠档位（可选）。
    pub default_detent: Prop<Option<SheetDetent>>,
    /// 允许在此档位及以下保持背后页面不变暗（仅 iOS 生效）。
    pub largest_undimmed_detent: Prop<Option<SheetDetent>>,
    /// 是否显示顶部抓手（默认 `true`）。
    #[prop(default = true)]
    pub grabber: Prop<bool>,
    /// 非 iOS 回退通用 `Sheet` 时是否允许下滑手势关闭（默认 `true`）。
    #[prop(default = true)]
    pub close_on_swipe: Prop<bool>,
    /// 无障碍名称。
    pub accessibility_label: Prop<Option<SharedString>>,
    /// 面板内容。
    pub children: Prop<Children>,
}

/// [`NativeSheet`] 组件事件。
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NativeSheetEvent {
    /// 打开状态变化请求（用户下拉关闭、点击遮罩、按 Escape / 返回键关闭）。
    OpenChange(bool),
    /// 用户取消关闭。
    Cancel,
    /// iOS 停靠档位变化。
    DetentChange(SheetDetent),
}

fn target_fallback_detent(
    detents: &[SheetDetent],
    detent: Option<SheetDetent>,
    default_detent: Option<SheetDetent>,
) -> Option<SheetDetent> {
    if detent.is_some() {
        return detent;
    }
    if default_detent.is_some() {
        return default_detent;
    }
    detents.iter().copied().max_by(|a, b| {
        let rank = |d: SheetDetent| match d {
            SheetDetent::Large => 1.0_f32,
            SheetDetent::Medium => 0.55_f32,
            SheetDetent::Fraction(f) => f.0.clamp(0.0, 1.0),
            SheetDetent::Height(h) => (h.0 / 900.0).clamp(0.0, 1.0),
        };
        rank(*a)
            .partial_cmp(&rank(*b))
            .unwrap_or(std::cmp::Ordering::Equal)
    })
}

fn apply_fallback_sheet_style(
    s: StyleRefinement,
    detents: &[SheetDetent],
    detent: Option<SheetDetent>,
    default_detent: Option<SheetDetent>,
) -> StyleRefinement {
    let available = (window().height - safe_area().top).max(px(280.));
    let base = s.gap_0().overflow_hidden();
    match target_fallback_detent(detents, detent, default_detent) {
        Some(SheetDetent::Medium) => base.h(available * 0.55),
        Some(SheetDetent::Large) => base.h(available * 0.90),
        Some(SheetDetent::Fraction(f)) => base.h(available * f.0.clamp(0.2, 0.96)),
        Some(SheetDetent::Height(h)) => base.h(h.min(available)),
        None => base.max_h(available * 0.85),
    }
}

/// 跨平台原生底部表单组件：
/// - **iOS**：使用系统原生 `UISheetPresentationController`（`PageSheet` / `FormSheet`），支持 `detents`、系统抓手、手势缩放与内部 `nav_stack`。
/// - **Android / 桌面端 / Web**：自动回退为通用的 `nsh-longbridge::Sheet`（底部弹出、背景遮罩、抓手与下滑关闭，并按 `detents` 映射面板高度）。
#[component]
pub fn NativeSheet(props: NativeSheetProps, cx: Scope<NativeSheetEvent>) -> impl IntoElement {
    let open = props.open;
    let form = props.form;
    let detents = props.detents;
    let detent = props.detent;
    let default_detent = props.default_detent;
    let largest_undimmed = props.largest_undimmed_detent;
    let grabber = props.grabber;
    let close_on_swipe = props.close_on_swipe;
    let accessibility_label = props.accessibility_label;
    let children = props.children;

    if native_sheet_uses_platform_modal() {
        when(
            move || open.get(),
            move || {
                let mut modal = nsh_base::dialog()
                    .presentation(move || {
                        if form.get() {
                            ModalPresentation::FormSheet
                        } else {
                            ModalPresentation::PageSheet
                        }
                    })
                    .grabber(move || grabber.get())
                    .detents(move || detents.get())
                    .detent(move || detent.get())
                    .default_detent(move || default_detent.get())
                    .largest_undimmed_detent(move || largest_undimmed.get())
                    .on_detent_change(move |next: &SheetDetent| {
                        cx.emit(NativeSheetEvent::DetentChange(*next));
                    })
                    .on_cancel(move || {
                        cx.emit(NativeSheetEvent::Cancel);
                        cx.emit(NativeSheetEvent::OpenChange(false));
                    })
                    .on_close(move || {
                        cx.emit(NativeSheetEvent::OpenChange(false));
                    })
                    .child(children);
                if let Some(label) = accessibility_label.get_untracked() {
                    modal = modal.label(label);
                }
                modal
            },
        )
        .into_element()
    } else {
        nsh_longbridge::sheet()
            .open(move || Some(open.get()))
            .close_on_swipe(move || close_on_swipe.get())
            .accessibility_label(move || accessibility_label.get())
            .on_open_change(move |e: &nsh_longbridge::SheetEvent| {
                if let nsh_longbridge::SheetEvent::OpenChange(next, _) = *e {
                    cx.emit(NativeSheetEvent::OpenChange(next));
                }
            })
            .on_cancel(move || {
                cx.emit(NativeSheetEvent::Cancel);
            })
            .child(
                nsh_longbridge::sheet_content()
                    .side(Placement::Bottom)
                    .grabber(move || grabber.get())
                    .show_close_button(false)
                    .style(move |s| {
                        apply_fallback_sheet_style(
                            s,
                            &detents.get(),
                            detent.get(),
                            default_detent.get(),
                        )
                    })
                    .child(children),
            )
            .into_element()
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
