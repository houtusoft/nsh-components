//! `NativeSheet`：iOS 使用原生 `UISheetPresentationController`，非 iOS 自动回退通用 `nsh_base::Sheet`。
//! 通用跨平台 Sheet 请直接使用 `ui::sheet`。

use nsh_core::{
    element::{StyleRefinement, os, safe_area, window},
    platform::Os,
    prelude::*,
};

use std::{cell::RefCell, rc::Rc};

#[derive(Clone, Default)]
struct SheetBackHandlers(Rc<RefCell<Vec<BackAction>>>);
type BackAction = Rc<dyn Fn()>;

impl SheetBackHandlers {
    fn pop_page(&self) -> bool {
        let last = self.0.borrow().last().cloned();
        if let Some(back) = last {
            back();
            return true;
        }
        false
    }
}

#[derive(Clone, Debug, PartialEq, Event)]
pub enum SheetPageEvent {
    Back,
}

/// 放在 Sheet 的子页面中，在 Android 系统返回时执行该页面的退出动作。
#[component]
pub fn SheetPageBack(cx: Scope<SheetPageEvent>) -> impl IntoElement {
    on_sheet_back(move || cx.emit(SheetPageEvent::Back));
    view().absolute().size(px(0.))
}

/// 页面卸载时自动移除。在 Sheet 外或其他平台调用无效果。
fn on_sheet_back(back: impl Fn() + 'static) {
    let Some(handlers) = use_context::<SheetBackHandlers>() else {
        return;
    };
    let back: Rc<dyn Fn()> = Rc::new(back);
    handlers.0.borrow_mut().push(back.clone());
    nsh_core::element::cleanup(move || {
        handlers.0.borrow_mut().retain(|f| !Rc::ptr_eq(f, &back));
    });
}

/// 当前运行平台是否支持系统原生 Sheet（iOS `UISheetPresentationController`）。
/// 返回 `false` 时，[`NativeSheet`] 会自动调用通用的 `nsh_base::Sheet` 底部抽屉实现。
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
    #[prop(lazy)]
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

// 共用 Base 的手势位移和退出时间线，松手后从当前偏移继续退出。
pub(super) fn bottom_sheet() -> nsh_base::SheetElement {
    nsh_base::sheet()
        .side(Placement::Bottom)
        .close_on_swipe(true)
        .backdrop_style(|s| s.bg(rgba(0x00000060)))
}

pub(super) fn panel_style(s: StyleRefinement) -> StyleRefinement {
    let safe = safe_area();
    let theme = crate::theme::theme();
    s.bg(theme.background)
        .text_color(theme.foreground)
        .rounded_t(theme.radius)
        .overflow_hidden()
        .pl(safe.left)
        .pr(safe.right)
        .pb(safe.bottom)
}

pub(super) fn handle() -> View {
    view()
        .h(px(24.))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .child(
            view()
                .w(px(48.))
                .h(px(5.))
                .rounded_full()
                .bg(|| crate::theme::theme().muted_foreground.opacity(0.52)),
        )
}

/// 跨平台原生底部表单组件：
/// - **iOS**：使用系统原生 `UISheetPresentationController`（`PageSheet` / `FormSheet`），支持 `detents`、系统抓手、手势缩放与内部 `nav_stack`。
/// - **Android / 桌面端 / Web**：自动回退为通用的 `nsh_base::Sheet`（底部弹出、背景遮罩、抓手与下滑关闭，并按 `detents` 映射面板高度）。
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
        let handlers = SheetBackHandlers::default();
        if os() == Os::Android {
            provide_context(handlers.clone());
        }
        bottom_sheet()
            .open(move || Some(open.get()))
            .close_on_swipe(move || close_on_swipe.get())
            .accessibility_label(move || accessibility_label.get())
            .on_open_change(move |e: &nsh_base::SheetEvent| {
                if let nsh_base::SheetEvent::OpenChange(next, reason) = *e {
                    use nsh_base::OpenChangeReason;
                    // 通用 Sheet 关闭按钮已隐藏，Cancel 只来自系统返回键或 Escape。
                    if !next && reason == OpenChangeReason::Cancel && handlers.pop_page() {
                        return;
                    }
                    if !next
                        && matches!(
                            reason,
                            OpenChangeReason::Cancel
                                | OpenChangeReason::BackdropPress
                                | OpenChangeReason::Swipe
                        )
                    {
                        cx.emit(NativeSheetEvent::Cancel);
                    }
                    cx.emit(NativeSheetEvent::OpenChange(next));
                }
            })
            .popup_style(move |s| {
                apply_fallback_sheet_style(
                    panel_style(s),
                    &detents.get(),
                    detent.get(),
                    default_detent.get(),
                )
            })
            .child(when(move || grabber.get() && close_on_swipe.get(), handle))
            .child(children)
            .into_element()
    }
}
