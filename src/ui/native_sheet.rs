//! `NativeSheet`：iOS 使用原生 `UISheetPresentationController`，非 iOS 自动回退通用 `nsh_base::Sheet`。
//! 通用跨平台 Sheet 请直接使用 `ui::sheet`。

use nsh_core::{
    element::{StyleRefinement, os, safe_area, window},
    platform::Os,
    prelude::*,
};

use std::{cell::RefCell, rc::Rc};

#[cfg(target_os = "ios")]
pub(crate) fn register_ios(components: &nsh_platform_ios::Components) {
    use objc2::{MainThreadMarker, rc::Retained};
    use objc2_ui_kit::UIView;

    unsafe extern "C" {
        fn NSHSheetAnchor() -> *mut UIView;
    }
    struct Anchor(Retained<UIView>);
    impl nsh_platform_ios::NativeComponent for Anchor {
        fn view(&self) -> &UIView {
            &self.0
        }
        fn set_prop(&mut self, _: &str, _: Option<&nsh_core::JsonValue>) {}
    }
    components.register(
        "nsh-components/sheet-anchor",
        Rc::new(|_| {
            MainThreadMarker::new().expect("UIKit 主线程");
            // 工厂按 NS_RETURNS_RETAINED 返回，由 Anchor 接管所有权。
            let view = unsafe { Retained::from_raw(NSHSheetAnchor()) }.expect("创建 Sheet 锚点");
            Box::new(Anchor(view))
        }),
    );
}

#[cfg(target_os = "android")]
mod android;
#[cfg(any(target_os = "android", test))]
mod back;
#[cfg(target_os = "android")]
pub(crate) use android::register_android;

#[derive(Clone)]
struct SheetBackHandlers {
    actions: Rc<RefCell<Vec<BackAction>>>,
    page: Signal<bool>,
}
type BackAction = Rc<dyn Fn()>;

impl SheetBackHandlers {
    fn pop_page(&self) -> bool {
        let last = self.actions.borrow().last().cloned();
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
    handlers.actions.borrow_mut().push(back.clone());
    handlers.page.set(true);
    nsh_core::element::cleanup(move || {
        handlers
            .actions
            .borrow_mut()
            .retain(|f| !Rc::ptr_eq(f, &back));
        handlers.page.try_set(!handlers.actions.borrow().is_empty());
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
    /// 可拖动切换的停靠高度档位。未指定初始档位时从最小档开始。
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
    /// 通用 Sheet 由滚动内容自行处理底部安全区，让视口延伸至屏幕底部。
    #[prop(default)]
    pub edge_to_edge: Prop<bool>,
    /// 通用面板的背景色，覆盖抓手和安全区。iOS 原生 Sheet 沿用系统材质。
    pub panel_background: Prop<Option<Hsla>>,
    /// Android 面板上拉回弹时底边延展的颜色。省略时跟随面板背景。
    pub stretch_background: Prop<Option<Hsla>>,
    /// 通用面板顶部抓手区域的背景色。省略时透出面板底色，iOS 原生 Sheet 忽略此项。
    pub grabber_background: Prop<Option<Hsla>>,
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
    /// 用户拖动或操作抓手切换了停靠档位。
    DetentChange(SheetDetent),
}

// 只让面板中负责导航栏的主滚动区报告状态，内嵌列表和菜单不参与。
#[derive(Clone, Copy)]
pub(crate) struct SheetHeaderScroll(pub Signal<bool>);

pub(crate) fn follow_sheet_header(scroll: Scroll) -> Scroll {
    let Some(SheetHeaderScroll(scrolled)) = use_context::<SheetHeaderScroll>() else {
        return scroll;
    };
    // 与 Android HeaderScroll.isScrolled 的判定一致。
    scroll.on_scroll(move |event: &nsh_core::element::ScrollEvent| {
        scrolled.set(event.offset.y > px(0.));
    })
}

// 共用 Base 的手势位移和退出时间线，松手后从当前偏移继续退出。
pub(super) fn bottom_sheet() -> nsh_base::SheetElement {
    nsh_base::sheet()
        .side(Placement::Bottom)
        .close_on_swipe(true)
        .backdrop_style(|s| s.bg(rgba(0x00000060)))
}

#[cfg(target_os = "android")]
pub(super) fn back_anchor(
    open: impl Fn() -> bool + Copy + 'static,
    page: impl Fn() -> bool + 'static,
    on_back: impl Fn() + 'static,
) -> impl IntoElement {
    let anchor = element_ref();
    native("nsh-components/sheet-back")
        .absolute()
        .size(px(0.))
        .element_ref(&anchor)
        .prop("page", move || nsh_core::JsonValue::Bool(page()))
        .prop("open", move || nsh_core::JsonValue::Bool(open()))
        .on_native_event(move |e: &nsh_core::element::NativeEvent| {
            if e.name.as_ref() == "back" && open() {
                on_back();
                // 受控面板可以拒绝关闭。等上层处理完请求，再决定是否复位。
                nsh_core::element::request_animation_frame(move |_| {
                    if open() {
                        anchor.command("restore", nsh_core::JsonValue::Null);
                    }
                });
            }
        })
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
/// - **Android / 桌面端 / Web**：自动回退为通用的 `nsh_base::Sheet`（底部弹出、背景遮罩、抓手与下滑关闭，支持拖动切换 `detents`）。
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
                    .child(children)
                    .child(nsh_ui::toaster_outlet());
                #[cfg(target_os = "ios")]
                {
                    modal = modal.child(
                        native("nsh-components/sheet-anchor")
                            .absolute()
                            .size(px(0.)),
                    );
                }
                if let Some(label) = accessibility_label.get_untracked() {
                    modal = modal.label(label);
                }
                modal
            },
        )
        .into_element()
    } else {
        let handlers = SheetBackHandlers {
            actions: Default::default(),
            page: signal(false),
        };
        if os() == Os::Android {
            provide_context(handlers.clone());
        }
        #[cfg(target_os = "android")]
        let back = {
            let page = handlers.page;
            let handlers = handlers.clone();
            back_anchor(
                move || open.get(),
                move || page.get(),
                move || {
                    if !handlers.pop_page() {
                        cx.emit(NativeSheetEvent::Cancel);
                        cx.emit(NativeSheetEvent::OpenChange(false));
                    }
                },
            )
        };
        let sheet = bottom_sheet();
        #[cfg(target_os = "android")]
        let sheet = sheet.child(back);
        sheet
            .open(move || Some(open.get()))
            .close_on_swipe(move || close_on_swipe.get())
            .detents(move || detents.get())
            .detent(move || detent.get())
            .default_detent(move || default_detent.get())
            .on_detent_change(move |next: &SheetDetent| {
                cx.emit(NativeSheetEvent::DetentChange(*next));
            })
            .grabber(move || {
                grabber.get() && (close_on_swipe.get() || detents.with(|d| d.len() > 1))
            })
            .grabber_content(
                handle()
                    .bg(move || {
                        props
                            .grabber_background
                            .get()
                            .unwrap_or_else(Hsla::transparent_black)
                    })
                    // 与 Android 导航栏 150 ms 的淡入淡出保持一致。
                    .when(os() == Os::Android, |v| {
                        v.transition_colors()
                            .duration(150.)
                            .ease_bezier(0.42, 0., 0.58, 1.)
                    }),
            )
            .grabber_accessibility_label("调节面板高度")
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
                let s = panel_style(s).gap_0().style_with(move |s| {
                    let background = props.panel_background.get().unwrap_or_else(|| {
                        nsh_core::element::color(crate::theme::theme().background)
                    });
                    let s = s.bg(background);
                    if os() == Os::Android && !detents.with(Vec::is_empty) {
                        // nsh-base 0.11 在最高档上拉时整张面板最多上移 41.9 dp。
                        // 无模糊的外阴影只延长底边，不占布局空间，也不参与触摸。
                        s.shadow([nsh_core::BoxShadow {
                            offset_y: px(48.),
                            color: props.stretch_background.get().unwrap_or(background).into(),
                            ..Default::default()
                        }])
                    } else {
                        s
                    }
                });
                let s = if props.edge_to_edge.get() {
                    s.pb_0()
                } else {
                    s
                };
                if detents.with(Vec::is_empty) {
                    s.max_h((window().height - safe_area().top) * 0.85)
                } else {
                    s
                }
            })
            .child(children)
            // 只在弹层内容挂载期间接管全局提示，嵌套时由最上层面板显示。
            .child(nsh_ui::toaster_outlet())
            .child(super::native_toaster())
            .into_element()
    }
}
