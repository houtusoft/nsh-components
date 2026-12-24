//! 移动端原生单选选择器（支持 iOS Dropdown / Wheel / Native Sheet 与 Android Dropdown / Dialog）。
//! 桌面端或 `SelectMode::Basic` 直接委托 `nsh-longbridge::select()`；共享 Sheet 模式委托 `nsh-longbridge::sheet()`。

use crate::theme::theme;
use nsh_core::{
    overlay::{Align, Placement},
    prelude::*,
};
pub use nsh_longbridge::SelectItem;
use std::rc::Rc;

#[cfg(target_os = "ios")]
mod ios;
#[cfg(target_os = "ios")]
pub(crate) use ios::register_ios;
#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
pub(crate) use android::register_android;

/// 选择器弹出模式。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectMode {
    #[default]
    Auto,
    Basic,
    Dropdown,
    Sheet,
    /// 强制使用共享 Sheet，包括 iOS。
    CustomSheet,
    Wheel,
    Dialog,
}

impl SelectMode {
    pub fn resolved(self) -> Self {
        match self {
            Self::Sheet | Self::CustomSheet => self,
            Self::Auto | Self::Dropdown if cfg!(any(target_os = "ios", target_os = "android")) => {
                Self::Dropdown
            }
            Self::Wheel if cfg!(target_os = "ios") => Self::Wheel,
            Self::Dialog if cfg!(target_os = "android") => Self::Dialog,
            _ => Self::Basic,
        }
    }

    pub fn unsupported_reason(self) -> Option<&'static str> {
        if self == Self::Auto || self.resolved() == self {
            return None;
        }
        Some(match self {
            Self::Wheel => "Wheel 仅在 iOS 可用",
            Self::Dialog => "Dialog 仅在 Android 可用",
            _ => "原生下拉菜单仅在移动端可用",
        })
    }
}

/// 移动端原生增强选择器配置。
pub struct NativeSelect {
    items: Vec<SelectItem>,
    swatches: std::collections::BTreeMap<String, u32>,
    placeholder: SharedString,
    mode: SelectMode,
    disabled: bool,
    native_trigger: bool,
    actions_only: bool,
    dropdown_align: Option<Align>,
    dropdown_edge_offset: Option<Points>,
    android_dropdown_width: Points,
    sheet_max_height: Points,
    trigger: Option<AnyElement>,
}

/// 创建移动端原生增强选择器（桌面端与 Basic 模式自动委托给 `nsh-longbridge::select()`）。
pub fn native_select(items: Vec<SelectItem>) -> NativeSelect {
    NativeSelect {
        items,
        swatches: Default::default(),
        placeholder: "请选择".into(),
        mode: SelectMode::Auto,
        disabled: false,
        native_trigger: false,
        actions_only: false,
        dropdown_align: None,
        dropdown_edge_offset: None,
        android_dropdown_width: px(208.),
        sheet_max_height: px(360.),
        trigger: None,
    }
}

#[cfg(any(target_os = "ios", target_os = "android"))]
/// 分组标题或行尾的独立触发器，行正文也可请求它展开。
pub(super) struct ListSelectTrigger {
    #[cfg(target_os = "android")]
    pub content: AnyElement,
    pub target: nsh_core::element::ElementRef,
    pub label: String,
    pub header: bool,
    pub open: Signal<bool>,
    pub on_tap: Option<Box<dyn Fn()>>,
}

// 共享 Select 的轻点由内部触发器处理。观察同一触摸序列，滚动或多指时放弃，
// 识别长按后取消内层点击，防止松手又把已打开的菜单关掉。
fn hold_to_open(open: Signal<bool>, disabled: bool) -> View {
    use nsh_core::{TouchEvent, TouchPhase};
    let anchor = element_ref();
    let hold = stored(None::<(Point<Points>, Spawned<()>)>);
    view().w_full().element_ref(&anchor).when(!disabled, |v| {
        v.on_touch(move |e: &TouchEvent| {
            if let [p] = e.points.as_slice()
                && e.phase == TouchPhase::Move
                && hold.with(|task| {
                    task.as_ref().is_some_and(|(start, _)| {
                        let delta = p.page - *start;
                        delta.x.0.hypot(delta.y.0) <= 10.
                    })
                })
            {
                return;
            }
            if let Some((_, timer)) = hold.replace(None) {
                timer.cancel();
            }
            if e.phase == TouchPhase::Start
                && let [p] = e.points.as_slice()
                && !open.get_untracked()
            {
                let task = set_timeout(std::time::Duration::from_millis(400), move || {
                    hold.replace(None);
                    anchor.cancel_press();
                    open.set(true);
                });
                hold.replace(Some((p.page, task)));
            }
        })
    })
}

// 共享触发器的开关统一受控，继续由上游处理键盘、搜索和选值。
pub(crate) fn basic_select(select: nsh_longbridge::SelectElement, disabled: bool) -> AnyElement {
    let open = signal(false);
    #[cfg(target_os = "android")]
    let select = select.item_class("selected:bg-primary/20");
    let content = hold_to_open(open, disabled)
        .opacity(move || if open.get() { 0.6_f32 } else { 1. })
        .child(
            select
                .w_full()
                .disabled(disabled)
                .open(move || Some(open.get()))
                .on_open_change(move |event: &nsh_longbridge::SelectEvent| {
                    if let nsh_longbridge::SelectEvent::OpenChange(next, _) = event {
                        open.set(*next);
                    }
                }),
        )
        .into_element();
    #[cfg(target_os = "android")]
    return crate::theme::theme_scope()
        .w_full()
        .tokens(
            crate::theme::ScopeTokens::new()
                .set("menu-item-check-size-md", 0)
                .set("menu-item-check-size-xs", 0)
                .set("menu-item-check-size-sm", 0)
                .set("menu-item-check-size-lg", 0)
                .set("menu-list-presentation", 1),
        )
        .child(content)
        .into_element();
    #[cfg(not(target_os = "android"))]
    content
}

pub(super) fn swatch(hex: u32) -> View {
    view()
        .size(px(16.))
        .flex_shrink(0.)
        .rounded_full()
        .bg(rgb(hex & 0xffffff))
        .border_1()
        .border_color(|| theme().foreground.opacity(0.16))
}

impl NativeSelect {
    /// 按选项 value 设置圆形颜色标记，颜色为 24 位 RGB。
    pub fn swatch(mut self, value: impl Into<String>, rgb: u32) -> Self {
        self.swatches.insert(value.into(), rgb & 0xffffff);
        self
    }

    /// 下拉菜单的水平对齐方式。Android 独立原生菜单默认居中，列表配件和桌面默认贴尾端。
    pub fn dropdown_align(mut self, align: Align) -> Self {
        self.dropdown_align = Some(align);
        self
    }

    /// 原生下拉菜单锚点从首端或尾端向内偏移的距离，居中时忽略。
    pub fn dropdown_edge_offset(mut self, offset: Points) -> Self {
        self.dropdown_edge_offset = Some(px(offset.0.max(0.)));
        self
    }

    /// Android 原生下拉菜单的期望宽度，默认 208 dp，实际值受窗口宽度限制。
    pub fn android_dropdown_width(mut self, width: Points) -> Self {
        if width.0.is_finite() && width.0 > 0. {
            self.android_dropdown_width = width;
        }
        self
    }

    /// 共享 Sheet 选项滚动区的最大高度，默认 360 pt。
    pub fn sheet_max_height(mut self, height: Points) -> Self {
        if height.0.is_finite() && height.0 > 0. {
            self.sheet_max_height = height;
        }
        self
    }

    fn entry(&self, entry: &nsh_base::SelectEntry) -> View {
        view()
            .flex_row()
            .items_center()
            .gap_2()
            .when_some(self.swatches.get(entry.value.as_str()), |v, hex| {
                v.child(swatch(*hex))
            })
            .child(text(entry.title.clone()).flex_shrink(1.).truncate())
    }

    pub fn mode(mut self, m: SelectMode) -> Self {
        self.mode = m;
        self
    }

    pub fn placeholder(mut self, s: impl Into<SharedString>) -> Self {
        self.placeholder = s.into();
        self
    }

    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self
    }

    pub fn native_trigger(mut self, n: bool) -> Self {
        self.native_trigger = n;
        self
    }

    /// 自定义触发器内容由外层承接按压；启用 `native_trigger` 时优先使用系统按钮标题。
    pub fn trigger(mut self, t: impl IntoElement) -> Self {
        self.trigger = Some(t.into_element());
        self
    }

    pub fn label(&self, id: Option<&str>) -> &str {
        self.items
            .iter()
            .find(|i| Some(i.value.as_ref()) == id)
            .map_or(&self.placeholder, |i| &i.title)
    }

    pub fn can_choose(&self, id: &str) -> bool {
        !self.disabled
            && self
                .items
                .iter()
                .any(|i| !i.disabled && i.value.as_ref() == id)
    }

    pub fn bind(
        self,
        value: impl Fn() -> Option<SharedString> + Copy + 'static,
        change: impl Fn(SharedString) + 'static,
    ) -> AnyElement {
        self.bind_content(
            #[cfg(any(target_os = "ios", target_os = "android"))]
            None,
            value,
            change,
        )
    }

    pub(super) fn actions_only(mut self, actions: bool) -> Self {
        self.actions_only = actions;
        self
    }

    // 列表已提供完整的标题、值和边距，使用行自身的点击事件。
    pub(super) fn bind_content(
        mut self,
        #[cfg(any(target_os = "ios", target_os = "android"))] mut row: Option<ListSelectTrigger>,
        value: impl Fn() -> Option<SharedString> + Copy + 'static,
        change: impl Fn(SharedString) + 'static,
    ) -> AnyElement {
        let mode = self.mode.resolved();
        let custom = self.trigger.take();
        let data = Rc::new(self);
        let disabled = data.disabled || !data.items.iter().any(|i| !i.disabled);
        let lookup = data.clone();
        let choose = Rc::new(move |id: SharedString| {
            if lookup.can_choose(&id) && value().as_ref() != Some(&id) {
                change(id);
            }
        });

        if mode == SelectMode::Basic {
            let item_data = data.clone();
            let value_data = data.clone();
            let mut select = nsh_longbridge::select().align(data.dropdown_align.unwrap_or(
                if cfg!(any(target_os = "android", target_os = "ios")) {
                    Align::Start
                } else {
                    Align::End
                },
            ));
            if !data.swatches.is_empty() {
                select = select
                    .render_item(move |e| item_data.entry(e))
                    .render_value(move |e| value_data.entry(e));
            }
            return basic_select(
                select
                    .items(data.items.clone())
                    .placeholder(data.placeholder.clone())
                    .accessibility_label(data.placeholder.clone())
                    .value(move || nsh_longbridge::SelectValue::Controlled(value()))
                    .on_change(move |v: &Option<SharedString>| {
                        if let Some(id) = v {
                            choose(id.clone());
                        }
                    }),
                disabled,
            );
        }

        let open = signal(false);
        let display = data.clone();
        #[cfg(target_os = "ios")]
        let plain = !data.native_trigger && custom.is_none() && mode == SelectMode::Dropdown;
        let trigger = || {
            view()
                .w_full()
                .min_h(px(40.))
                .px_3()
                .py_2()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_2()
                .rounded(px(10.))
                .border_1()
                .border_color(|| theme().input)
                .bg(|| theme().background)
                .text_color(|| theme().foreground)
                .focus_visible(|s| s.border_color(|| theme().ring))
                .opacity(move || {
                    if disabled {
                        0.5_f32
                    } else if open.get() {
                        0.6
                    } else {
                        1.
                    }
                })
                .when(!data.swatches.is_empty(), |v| {
                    let colors = data.clone();
                    v.child(dynamic(move || {
                        value()
                            .and_then(|id| colors.swatches.get(id.as_str()).copied())
                            .map(swatch)
                    }))
                })
                .child(custom.unwrap_or_else(|| {
                    text(move || display.label(value().as_deref()).to_owned())
                        .flex_1()
                        .into_element()
                }))
                .child(
                    nsh_longbridge::icon()
                        .name(nsh_longbridge::IconName::ChevronsUpDown)
                        .text_color(|| theme().muted_foreground),
                )
                .into_element()
        };

        #[cfg(any(target_os = "android", target_os = "ios"))]
        if !matches!(
            mode,
            SelectMode::Basic | SelectMode::Sheet | SelectMode::CustomSheet
        ) || (mode == SelectMode::Sheet && cfg!(target_os = "ios"))
        {
            let snapshot = data.clone();
            let system = data.native_trigger;
            #[cfg(not(target_os = "ios"))]
            let plain = false;
            let on_tap = row.as_mut().and_then(|r| r.on_tap.take());
            let row_open = row.as_ref().map(|r| r.open);
            let label = row.as_ref().map(|r| r.label.clone());
            let align = snapshot.dropdown_align.unwrap_or(
                if cfg!(target_os = "android") && row.is_none() {
                    Align::Center
                } else {
                    Align::End
                },
            );
            let header = row.as_ref().is_some_and(|r| r.header);
            let items: Vec<_> = snapshot
                .items
                .iter()
                .map(|item| {
                    serde_json::json!({
                        "id": item.value.as_ref() as &str,
                        "label": item.title.as_ref() as &str,
                        "disabled": item.disabled,
                        "swatch": snapshot.swatches.get(item.value.as_str()),
                        "group": item.group.as_deref().unwrap_or(""),
                    })
                })
                .collect();
            let anchor = native("nsh-components/select")
                .w_full()
                .h(px(44.))
                .prop("state", move || {
                    let id = value();
                    serde_json::json!({
                        "items": items,
                        "swatch": id.as_deref().and_then(|id|snapshot.swatches.get(id)),
                        "background": nsh_core::Color::from(nsh_core::element::color(theme().card)).0,
                        "foreground": nsh_core::Color::from(nsh_core::element::color(theme().card_foreground)).0,
                        "title": label.as_deref().unwrap_or_else(|| snapshot.label(id.as_deref())),
                        "plain": plain || label.is_some(),
                        "header": header,
                        "value": id.as_deref(),
                        "prompt": snapshot.placeholder.as_ref() as &str,
                        "mode": format!("{mode:?}"),
                        "disabled": disabled,
                        "system": system,
                        "align": match align {
                            Align::Start => "start", Align::Center => "center", Align::End => "end",
                        },
                        "edgeOffset": snapshot.dropdown_edge_offset.map(|p| p.0),
                        "width": snapshot.android_dropdown_width.0,
                        "actionsOnly": snapshot.actions_only,
                        "color": nsh_core::Color::from(nsh_core::element::color(theme().primary)).0,
                    })
                })
                .on_native_event(
                    move |e: &nsh_core::element::NativeEvent| match e.name.as_ref() {
                        "change" => {
                            if let Some(id) = e.data.as_str() {
                                choose(id.to_owned().into());
                            }
                        }
                        "tap" => {
                            if let Some(tap) = &on_tap {
                                tap();
                            }
                        }
                        "open" => {
                            if let Some(next) = e.data.as_bool() {
                                row_open.unwrap_or(open).set(next);
                            }
                        }
                        _ => {}
                    },
                );
            return if let Some(row) = row {
                let anchor = anchor
                    .accessibility_elements_hidden(!header)
                    .element_ref(&row.target);
                #[cfg(target_os = "ios")]
                {
                    let font = if header {
                        "15px sans-serif"
                    } else {
                        "17px sans-serif"
                    };
                    anchor
                        .w(nsh_core::element::measure_text(font, &row.label)
                            + px(if data.swatches.contains_key(&row.label) {
                                50.
                            } else {
                                26.
                            }))
                        .max_w(relative(1.))
                        .h(px(if header { 41. } else { 28. }))
                        .into_element()
                }
                #[cfg(target_os = "android")]
                {
                    view()
                        .child(row.content)
                        .child(anchor.absolute().inset_0().h_full())
                        .into_element()
                }
            } else if system || plain {
                view()
                    .w_full()
                    .opacity(move || if open.get() { 0.6_f32 } else { 1. })
                    .child(anchor)
                    .into_element()
            } else {
                view()
                    .w_full()
                    .child(trigger())
                    .child(anchor.absolute().inset_0().h_full())
                    .into_element()
            };
        }

        let trigger = trigger();
        // 共享 Sheet 模式（Android / 桌面端显式 SelectMode::Sheet）委托给 nsh-longbridge::sheet()
        let mut list = view().p_3().gap_1();
        let mut group = None;
        for item in &data.items {
            if group != item.group {
                group = item.group.clone();
                if let Some(name) = &group {
                    list = list.child(
                        text(name.clone())
                            .px_2()
                            .py_1()
                            .text_size(px(12.))
                            .text_color(|| theme().muted_foreground),
                    );
                }
            }
            let id = item.value.clone();
            let check = id.clone();
            let selected = computed(move || value().as_ref() == Some(&check));
            let choose = choose.clone();
            list = list.child(
                nsh_longbridge::button()
                    .variant(nsh_longbridge::ButtonVariant::Ghost)
                    .w_full()
                    .justify_between()
                    .disabled(item.disabled)
                    .when(cfg!(target_os = "android"), |v| {
                        v.bg(move || {
                            if selected.get() {
                                theme().primary.opacity(0.18)
                            } else {
                                AdaptiveColor::TRANSPARENT
                            }
                        })
                    })
                    .on_press(move |_: &_| {
                        open.set(false);
                        choose(id.clone());
                    })
                    .child(
                        view()
                            .flex_1()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .when_some(data.swatches.get(item.value.as_str()), |v, hex| {
                                v.child(swatch(*hex))
                            })
                            .child(text(item.title.clone()).flex_shrink(1.).truncate()),
                    )
                    .child(when(
                        move || !cfg!(target_os = "android") && selected.get(),
                        || {
                            nsh_longbridge::icon()
                                .name(nsh_longbridge::IconName::Check)
                                .text_color(|| theme().primary)
                        },
                    )),
            );
        }

        #[cfg(any(target_os = "android", target_os = "ios"))]
        let trigger_el: AnyElement = if data.native_trigger {
            let display = data.clone();
            // 与原生菜单复用同一个按钮，颜色标记、长按和无障碍描述保持一致。
            native("nsh-components/select")
                .opacity(move || if open.get() { 0.6_f32 } else { 1. })
                .w_full()
                .h(px(44.))
                .prop("state", move || {
                    let id = value();
                    serde_json::json!({
                        "mode": "CustomSheet", "system": true, "disabled": disabled,
                        "title": display.label(id.as_deref()),
                        "prompt": display.placeholder.as_ref() as &str,
                        "swatch": id.as_deref().and_then(|key| display.swatches.get(key)),
                        "color": nsh_core::Color::from(nsh_core::element::color(theme().primary)).0,
                    })
                })
                .on_native_event(move |event: &nsh_core::element::NativeEvent| {
                    if !disabled && event.name.as_ref() == "tap" {
                        open.set(true);
                    }
                })
                .into_element()
        } else {
            nsh_base::button()
                .w_full()
                .disabled(disabled)
                .accessibility_label(data.placeholder.clone())
                .on_press(move || open.set(true))
                .child(trigger)
                .into_element()
        };
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        let trigger_el: AnyElement = nsh_base::button()
            .w_full()
            .disabled(disabled)
            .accessibility_label(data.placeholder.clone())
            .on_press(move || open.set(true))
            .child(trigger)
            .into_element();

        nsh_longbridge::sheet()
            .open(move || Some(open.get()))
            .close_on_swipe(true)
            .on_open_change(move |e: &nsh_longbridge::SheetEvent| {
                if let nsh_longbridge::SheetEvent::OpenChange(next, _) = e {
                    open.set(*next);
                }
            })
            .trigger(hold_to_open(open, disabled).child(trigger_el))
            .child(
                nsh_longbridge::sheet_content()
                    .side(Placement::Bottom)
                    .grabber(true)
                    .child(
                        nsh_longbridge::sheet_header()
                            .child(nsh_longbridge::sheet_title().child(data.placeholder.clone())),
                    )
                    .child(
                        nsh_longbridge::scroll_area()
                            .max_h(data.sheet_max_height)
                            .child(list),
                    ),
            )
            .into_element()
    }
}
