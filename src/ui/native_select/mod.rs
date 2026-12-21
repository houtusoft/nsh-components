//! 移动端原生单选选择器（支持 iOS Dropdown / Wheel / Native Sheet 与 Android Dropdown / Dialog）。
//! 桌面端或 `SelectMode::Basic` 直接委托 `nsh-longbridge::select()`；共享 Sheet 模式委托 `nsh-longbridge::sheet()`。

use crate::theme::theme;
use nsh_core::{overlay::Placement, prelude::*};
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
    Wheel,
    Dialog,
}

impl SelectMode {
    pub fn resolved(self) -> Self {
        match self {
            Self::Sheet => Self::Sheet,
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
    placeholder: SharedString,
    mode: SelectMode,
    disabled: bool,
    native_trigger: bool,
    trigger: Option<AnyElement>,
}

/// 创建移动端原生增强选择器（桌面端与 Basic 模式自动委托给 `nsh-longbridge::select()`）。
pub fn native_select(items: Vec<SelectItem>) -> NativeSelect {
    NativeSelect {
        items,
        placeholder: "请选择".into(),
        mode: SelectMode::Auto,
        disabled: false,
        native_trigger: false,
        trigger: None,
    }
}

impl NativeSelect {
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
        self.bind_content(None, value, change)
    }

    // 列表已提供完整的标题、值和边距，复用同一原生点击层。
    pub(super) fn bind_content(
        mut self,
        row: Option<AnyElement>,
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

        // 桌面端与 Basic 模式直接使用 nsh-longbridge::select()
        if mode == SelectMode::Basic {
            let choose = choose.clone();
            return nsh_longbridge::select()
                .w_full()
                .items(data.items.clone())
                .placeholder(data.placeholder.clone())
                .disabled(disabled)
                .accessibility_label(data.placeholder.clone())
                .value(move || nsh_longbridge::SelectValue::Controlled(value()))
                .on_change(move |v: &Option<SharedString>| {
                    if let Some(id) = v {
                        choose(id.clone());
                    }
                })
                .into_element();
        }

        let open = signal(false);
        let display = data.clone();
        let trigger = row.unwrap_or_else(|| {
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
                .opacity(if disabled { 0.5_f32 } else { 1. })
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
        });

        #[cfg(any(target_os = "android", target_os = "ios"))]
        if !matches!(mode, SelectMode::Basic | SelectMode::Sheet)
            || (mode == SelectMode::Sheet && cfg!(target_os = "ios"))
        {
            let snapshot = data.clone();
            let system = data.native_trigger;
            let items: Vec<_> = snapshot
                .items
                .iter()
                .map(|item| {
                    serde_json::json!({
                        "id": item.value.as_ref() as &str,
                        "label": item.title.as_ref() as &str,
                        "disabled": item.disabled,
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
                        "title": snapshot.label(id.as_deref()),
                        "value": id.as_deref(),
                        "prompt": snapshot.placeholder.as_ref() as &str,
                        "mode": format!("{mode:?}"),
                        "disabled": disabled,
                        "system": system,
                        "color": nsh_core::Color::from(nsh_core::element::color(theme().primary)).0,
                    })
                })
                .on_native_event(move |e: &nsh_core::element::NativeEvent| {
                    if let Some(id) = e.data.as_str() {
                        choose(id.to_owned().into());
                    }
                });
            return if system {
                anchor.into_element()
            } else {
                view()
                    .w_full()
                    .child(trigger)
                    .child(anchor.absolute().inset_0().h_full())
                    .into_element()
            };
        }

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
            let choose = choose.clone();
            list = list.child(
                nsh_longbridge::button()
                    .variant(nsh_longbridge::ButtonVariant::Ghost)
                    .w_full()
                    .justify_between()
                    .disabled(item.disabled)
                    .on_press(move |_: &_| {
                        open.set(false);
                        choose(id.clone());
                    })
                    .child(text(item.title.clone()).flex_1())
                    .child(when(
                        move || value().as_ref() == Some(&check),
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
            native("nsh-components/button")
                .w_full()
                .h(px(44.))
                .prop("disabled", nsh_core::JsonValue::from(disabled))
                .prop("label", move || {
                    nsh_core::JsonValue::from(display.label(value().as_deref()))
                })
                .prop("color", || {
                    nsh_core::JsonValue::from(
                        nsh_core::Color::from(nsh_core::element::color(theme().primary)).0,
                    )
                })
                .on_native_event(move |_: &nsh_core::element::NativeEvent| {
                    if !disabled {
                        open.set(!open.get());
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
            .trigger(trigger_el)
            .child(
                nsh_longbridge::sheet_content()
                    .side(Placement::Bottom)
                    .grabber(true)
                    .child(
                        nsh_longbridge::sheet_header()
                            .child(nsh_longbridge::sheet_title().child(data.placeholder.clone())),
                    )
                    .child(nsh_longbridge::scroll_area().max_h(px(360.)).child(list)),
            )
            .into_element()
    }
}
