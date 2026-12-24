//! 移动端系统原生控件封装（Switch、Slider、Button / iOS 26 液态玻璃按钮）。
//! 通用跨平台按钮、开关、滑块请直接使用 `ui::button`、`ui::switch`、`ui::slider`（来自 `nsh-longbridge`）。

use crate::theme::theme;
use nsh_core::prelude::*;

#[cfg(target_os = "ios")]
mod ios;
#[cfg(target_os = "ios")]
pub(crate) use ios::register_ios;
#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
pub(crate) use android::register_android;

/// iOS 滚动容器的触摸选项。其他平台沿用原有交互。
pub trait ScrollTouchExt {
    /// 控制当前 UIScrollView 是否延迟向内容发送触摸。省略时保持系统默认值。
    /// 关闭后控件能更早收到按下事件，也可能优先于滚动手势响应拖动。
    fn delays_content_touches(self, delays: impl IntoReactive<bool>) -> Self;
}

impl ScrollTouchExt for Scroll {
    fn delays_content_touches(self, delays: impl IntoReactive<bool>) -> Self {
        #[cfg(target_os = "ios")]
        {
            self.child(
                native("nsh-components/scroll-touch")
                    .absolute()
                    .size(px(0.))
                    .prop(
                        "delaysContentTouches",
                        delays.into_reactive().map(nsh_core::JsonValue::from),
                    ),
            )
        }
        #[cfg(not(target_os = "ios"))]
        {
            let _ = delays;
            self
        }
    }
}

/// 移动端系统按钮外观：
/// - `Standard`（默认）：iOS 使用无背景纯文字 `plainButtonConfiguration`，按下变淡、松开渐显，
///   Android 使用系统默认按钮，桌面端回退 `ButtonVariant::Ghost`。
/// - `Glass`：iOS 26+ 使用 `glassButtonConfiguration`，iOS 26 以下默认回退为纯文字 `plainButtonConfiguration`，
///   桌面端回退 `ButtonVariant::Outline`。
/// - `ProminentGlass`：iOS 26+ 使用 `prominentGlassButtonConfiguration`，iOS 26 以下回退为实心 `filledButtonConfiguration`，
///   桌面端回退 `ButtonVariant::Default`。
/// - `Filled`：实心主色填充（iOS `filledButtonConfiguration`，桌面端回退 `ButtonVariant::Default`）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SystemButtonStyle {
    #[default]
    Standard,
    Glass,
    ProminentGlass,
    Filled,
}

#[cfg(any(target_os = "ios", target_os = "android"))]
fn control(kind: &str, label: &str, disabled: bool) -> nsh_core::element::NativeView {
    use nsh_core::JsonValue;
    native(&format!("nsh-components/{kind}"))
        .prop("label", JsonValue::from(label))
        .prop("disabled", JsonValue::from(disabled))
        .prop("color", || {
            JsonValue::from(nsh_core::Color::from(nsh_core::element::color(theme().primary)).0)
        })
}

pub(crate) fn list_button(
    label: &'static str,
    style: SystemButtonStyle,
    disabled: bool,
    size: (f32, f32),
    press: impl Fn() + 'static,
) -> impl IntoElement {
    #[cfg(target_os = "ios")]
    {
        system_button_with_size(label, style, disabled, size, None, press)
    }
    #[cfg(not(target_os = "ios"))]
    {
        let _ = style;
        nsh_longbridge::button()
            .variant(nsh_longbridge::ButtonVariant::Ghost)
            .w(px(size.0))
            .h(px(size.1))
            .px_1()
            .disabled(disabled)
            .text_color(|| theme().primary)
            .on_press(move |_: &_| press())
            .child(label)
    }
}

/// Android 系统 Switch 的轨道与滑块外观。其他平台保留默认控件。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AndroidSwitchStyle {
    #[default]
    Capsule,
    Compact,
}

/// 移动端原生开关（iOS `UISwitch` / Android `Switch`），桌面端回退为 `nsh-longbridge` 的 `switch()`。
/// 由宿主保存受控布尔值，开关与标签共用同一变更回调。
pub fn system_switch(
    label: &'static str,
    checked: impl Fn() -> bool + Copy + 'static,
    disabled: bool,
    change: impl Fn(bool) + Copy + 'static,
) -> impl IntoElement {
    system_switch_with_style(
        label,
        checked,
        disabled,
        AndroidSwitchStyle::default(),
        change,
    )
}

/// 选择 Android 开关外观，控件手势与状态仍由系统 Switch 处理。
pub fn system_switch_with_style(
    label: &'static str,
    checked: impl Fn() -> bool + Copy + 'static,
    disabled: bool,
    style: AndroidSwitchStyle,
    change: impl Fn(bool) + Copy + 'static,
) -> impl IntoElement {
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = style;
        nsh_longbridge::switch()
            .accessibility_label(label)
            .checked(checked)
            .disabled(disabled)
            .on_change(move |b: &bool| change(*b))
            .child(text(label))
    }
    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        view()
            .flex_row()
            .items_center()
            .gap(px(if cfg!(target_os = "ios") { 12. } else { 8. }))
            .child(switch_control(label, checked, disabled, style, change))
            .child(
                view()
                    .disabled(disabled)
                    .py_3()
                    .on_press(move || change(!checked()))
                    .child(text(label)),
            )
    }
}

/// 列表已有标题，单独挂载开关以保留系统手势和受控值回写。
#[cfg(any(target_os = "ios", target_os = "android"))]
pub(super) fn switch_control(
    label: &str,
    checked: impl Fn() -> bool + 'static,
    disabled: bool,
    style: AndroidSwitchStyle,
    change: impl Fn(bool) + 'static,
) -> impl IntoElement {
    use nsh_core::JsonValue;
    #[cfg(target_os = "ios")]
    let width = if objc2::available!(ios = 26.0) {
        63.
    } else {
        51.
    };
    #[cfg(target_os = "android")]
    let width = 54.;
    let revision = signal(0u32);
    let control = control("switch", label, disabled);
    #[cfg(target_os = "android")]
    let control = control.prop(
        "capsule",
        JsonValue::from(style == AndroidSwitchStyle::Capsule),
    );
    #[cfg(target_os = "ios")]
    let _ = style;
    control
        .w(px(width))
        .h(px(32.))
        .prop("value", move || {
            JsonValue::Array(vec![checked().into(), revision.get().into()])
        })
        .on_native_event(move |e: &nsh_core::element::NativeEvent| {
            if !disabled && let Some(b) = e.data.as_bool() {
                revision.update(|n| *n = n.wrapping_add(1));
                change(b)
            }
        })
}

/// 移动端原生单值横向滑块（iOS `UISlider` / Android `SeekBar`，范围 0..=100，步长 0 表示连续）。
/// 桌面端回退为 `nsh-longbridge` 的 `slider()`。
pub fn system_slider(
    label: &'static str,
    value: impl Fn() -> f64 + Copy + 'static,
    step: f64,
    disabled: bool,
    change: impl Fn(f64) + 'static,
) -> impl IntoElement {
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        nsh_longbridge::slider()
            .accessibility_label(label)
            .value(move || Some(nsh_longbridge::SliderValue::Single(value())))
            .disabled(disabled)
            .step(step)
            .on_change(move |v: &nsh_longbridge::SliderValue| change(v.end()))
    }
    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        let revision = signal(0u32);
        control("slider", label, disabled)
            .w_full()
            .h(px(44.))
            .prop("value", move || {
                nsh_core::JsonValue::Array(vec![
                    value().clamp(0., 100.).into(),
                    revision.get().into(),
                ])
            })
            .on_native_event(move |e: &nsh_core::element::NativeEvent| {
                if !disabled && let Some(v) = e.data.as_f64() {
                    revision.update(|n| *n = n.wrapping_add(1));
                    let next = if step > 0. && v < 100. {
                        (v / step).round() * step
                    } else {
                        v
                    };
                    let next = next.clamp(0., 100.);
                    if next != value() {
                        change(next)
                    }
                }
            })
    }
}

/// 移动端原生按钮（iOS `UIButton` / 液态玻璃按钮，Android `Button`），桌面端回退 `nsh-longbridge` 的 `button()`。
pub fn system_button(
    label: &'static str,
    style: SystemButtonStyle,
    disabled: bool,
    press: impl Fn() + 'static,
) -> impl IntoElement {
    system_button_with_size(label, style, disabled, (150., 48.), None, press)
}

/// 指定宽高与可选 SF Symbol（仅 iOS）的系统原生按钮。
pub fn system_button_with_size(
    label: &'static str,
    style: SystemButtonStyle,
    disabled: bool,
    size: (f32, f32),
    symbol: Option<&'static str>,
    press: impl Fn() + 'static,
) -> impl IntoElement {
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = symbol;
        let variant = match style {
            SystemButtonStyle::Standard => nsh_longbridge::ButtonVariant::Ghost,
            SystemButtonStyle::Glass => nsh_longbridge::ButtonVariant::Outline,
            SystemButtonStyle::Filled | SystemButtonStyle::ProminentGlass => {
                nsh_longbridge::ButtonVariant::Default
            }
        };
        nsh_longbridge::button()
            .variant(variant)
            .w(px(size.0))
            .h(px(size.1))
            .disabled(disabled)
            .on_press(move |_: &_| press())
            .child(label)
    }
    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        control("button", label, disabled)
            .w(px(size.0))
            .h(px(size.1))
            .prop("style", nsh_core::JsonValue::from(style as u32))
            .prop("symbol", nsh_core::JsonValue::from(symbol))
            .prop("foreground", || {
                nsh_core::JsonValue::from(
                    nsh_core::Color::from(nsh_core::element::color(theme().primary_foreground)).0,
                )
            })
            .on_native_event(move |_: &nsh_core::element::NativeEvent| {
                if !disabled {
                    press()
                }
            })
    }
}
