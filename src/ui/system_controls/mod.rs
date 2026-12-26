//! 移动端系统原生控件封装（Switch、Slider、Button / iOS 26 液态玻璃按钮）。
//! 通用跨平台按钮、开关、滑块请直接使用 `ui::button`、`ui::switch`、`ui::slider`（来自 `nsh-ui`）。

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

pub(crate) fn page_scroll(scroll: Scroll) -> Scroll {
    themed_scroll(scroll, false)
}

pub(crate) fn menu_scroll() -> Scroll {
    themed_scroll(scroll(), true)
}

// Android 系统滚动条跟随 Activity，而应用可以独立切换明暗。挂载后只更新滑块，
// 沿用系统对滚动进度、淡出时间和触摸的处理。
fn themed_scroll(scroll: Scroll, menu: bool) -> Scroll {
    #[cfg(target_os = "android")]
    {
        let anchor = element_ref();
        let mounted = signal(None);
        effect(move || {
            let Some(node) = mounted.get() else { return };
            let dark = nsh_core::element::dark();
            spawn(async move {
                let _ = run_on_main_thread(move || {
                    nsh::with_env(|env| android::configure_scroll(env, node, dark, menu))
                })
                .await;
            });
        });
        scroll
            .element_ref(&anchor)
            .on_layout(move |_: &Bounds<Points>| {
                mounted.set(anchor.node());
            })
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = menu;
        scroll
    }
}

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
/// - `Glass`：iOS 26+ 使用 `glassButtonConfiguration`，iOS 26 以下回退为 `Standard` 并沿用其按压动画，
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
        nsh_ui::button()
            .variant(nsh_ui::ButtonVariant::Ghost)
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

// 与 Switch 一样只监听变更请求，受控值回写、初始化和禁用状态均不触发。
macro_rules! selection_control {
    ($builder:ident, $configured:ident, $element:ident, $value:ty) => {
        selection_control!($builder, $configured, $element, $value, $builder);
    };
    ($builder:ident, $configured:ident, $element:ident, $value:ty, $upstream:ident) => {
        /// 移动端在用户更改选择时提供一次系统触感。
        pub fn $builder() -> nsh_ui::$element {
            $configured(true)
        }

        /// 选择是否在移动端更改选择时提供触感。
        pub fn $configured(enabled: bool) -> nsh_ui::$element {
            let control = nsh_ui::$upstream();
            if enabled && cfg!(any(target_os = "ios", target_os = "android")) {
                control.on_change(|_: &$value| crate::ui::haptics::play(Haptic::Selection))
            } else {
                control
            }
        }
    };
}

selection_control!(checkbox, checkbox_with_haptics, CheckboxElement, bool);
selection_control!(
    radio_group,
    radio_group_with_haptics,
    RadioGroupElement,
    SharedString
);
selection_control!(toggle, toggle_with_haptics, ToggleElement, bool);
selection_control!(
    toggle_group,
    toggle_group_with_haptics,
    ToggleGroupElement,
    Vec<SharedString>
);
selection_control!(
    nsh_tabs,
    nsh_tabs_with_haptics,
    TabsElement,
    SharedString,
    tabs
);
selection_control!(switch, switch_with_haptics, SwitchElement, bool);

/// 普通按钮默认无触感。调用此入口可在确认点击时提供一次系统触感。
pub fn button_with_haptics(enabled: bool) -> nsh_ui::ButtonElement {
    let button = nsh_ui::button();
    if enabled && cfg!(any(target_os = "ios", target_os = "android")) {
        button.on_press(|_: &_| crate::ui::haptics::play(Haptic::Selection))
    } else {
        button
    }
}

/// 移动端原生开关（iOS `UISwitch` / Android `Switch`），桌面端回退为 `nsh-ui` 的 `switch()`。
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
    system_switch_with_haptics(label, checked, disabled, style, true, change)
}

/// 控制标签和原生开关的附加触感，包括旧款 iPhone 的降级反馈。UISwitch 自带触感由 iOS 管理。
pub fn system_switch_with_haptics(
    label: &'static str,
    checked: impl Fn() -> bool + Copy + 'static,
    disabled: bool,
    style: AndroidSwitchStyle,
    haptics: bool,
    change: impl Fn(bool) + Copy + 'static,
) -> impl IntoElement {
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = (style, haptics);
        nsh_ui::switch()
            .accessibility_label(label)
            .checked(checked)
            .disabled(disabled)
            .on_change(move |b: &bool| change(*b))
            .child(text(label))
    }
    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        let with_feedback = move |next| {
            if haptics {
                crate::ui::haptics::play(Haptic::Selection);
            }
            change(next);
        };
        // 直接操作 UISwitch 时 UIKit 自带反馈，避免重复触发。
        #[cfg(target_os = "ios")]
        let on_switch = move |next| {
            if crate::ui::haptics::legacy_ios() {
                with_feedback(next);
            } else {
                change(next);
            }
        };
        #[cfg(target_os = "android")]
        let on_switch = with_feedback;
        view()
            .flex_row()
            .items_center()
            .gap(px(if cfg!(target_os = "ios") { 12. } else { 8. }))
            .child(switch_control(label, checked, disabled, style, on_switch))
            .child(
                view()
                    .disabled(disabled)
                    .py_3()
                    .on_press(move || with_feedback(!checked()))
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

/// 滑块的触感以数值分档。快速跨越多档只反馈一次。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum SliderHaptics {
    #[default]
    Auto,
    Off,
    /// 自定义档距，非正数或非有限值使用自动档距。
    Interval(f64),
}

impl SliderHaptics {
    fn crossed(self, previous: f64, next: f64, step: f64) -> bool {
        let interval = match self {
            Self::Off => return false,
            Self::Interval(n) if n.is_finite() && n > 0. => n,
            _ => step.max(1.),
        };
        let bucket = |v: f64| (v / interval).floor();
        bucket(previous) != bucket(next)
    }
}

#[derive(Clone, Copy, Default)]
struct SliderGesture {
    previous: Option<nsh_ui::SliderValue>,
    last_tick: Option<std::time::Instant>,
}

impl SliderGesture {
    fn tick(
        &mut self,
        feedback: SliderHaptics,
        value: nsh_ui::SliderValue,
        now: std::time::Instant,
    ) -> bool {
        let crossed = self.previous.replace(value).is_none_or(|old| {
            feedback.crossed(old.start(), value.start(), 0.)
                || feedback.crossed(old.end(), value.end(), 0.)
        });
        feedback != SliderHaptics::Off && crossed && self.allow_tick(now)
    }

    fn allow_tick(&mut self, now: std::time::Instant) -> bool {
        if self.last_tick.is_some_and(|last| {
            now.saturating_duration_since(last) < std::time::Duration::from_millis(50)
        }) {
            return false;
        }
        self.last_tick = Some(now);
        true
    }
}

/// 共享滑块，移动端默认每跨过一个数值单位提供一次触感。
pub fn slider() -> nsh_ui::SliderElement {
    slider_with_haptics(SliderHaptics::Auto)
}

/// 以一次用户操作为单位计档，支持单值、双滑块和自定义范围。
pub fn slider_with_haptics(feedback: SliderHaptics) -> nsh_ui::SliderElement {
    let control = nsh_ui::slider();
    if feedback == SliderHaptics::Off || !cfg!(any(target_os = "ios", target_os = "android")) {
        return control;
    }
    use nsh_ui::SliderValue;
    let gesture = std::rc::Rc::new(std::cell::Cell::new(SliderGesture::default()));
    let reset = gesture.clone();
    control
        .on_change(move |value: &SliderValue| {
            let mut state = gesture.get();
            let tick = state.tick(feedback, *value, std::time::Instant::now());
            gesture.set(state);
            if tick {
                crate::ui::haptics::play(Haptic::Selection);
            }
        })
        .on_change_end(move |_: &SliderValue| reset.set(SliderGesture::default()))
}

/// 移动端原生单值横向滑块（iOS `UISlider` / Android `SeekBar`，范围 0..=100，步长 0 表示连续）。
/// 桌面端回退为 `nsh-ui` 的 `slider()`。
pub fn system_slider(
    label: &'static str,
    value: impl Fn() -> f64 + Copy + 'static,
    step: f64,
    disabled: bool,
    change: impl Fn(f64) + 'static,
) -> impl IntoElement {
    system_slider_with_haptics(label, value, step, disabled, SliderHaptics::Auto, change)
}

/// 指定移动端系统滑块的触感档距，桌面回退不额外震动。
pub fn system_slider_with_haptics(
    label: &'static str,
    value: impl Fn() -> f64 + Copy + 'static,
    step: f64,
    disabled: bool,
    feedback: SliderHaptics,
    change: impl Fn(f64) + 'static,
) -> impl IntoElement {
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = feedback;
        nsh_ui::slider()
            .accessibility_label(label)
            .value(move || Some(nsh_ui::SliderValue::Single(value())))
            .disabled(disabled)
            .step(step)
            .on_change(move |v: &nsh_ui::SliderValue| change(v.end()))
    }
    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        let revision = signal(0u32);
        let slider = control("slider", label, disabled);
        #[cfg(target_os = "ios")]
        let ticks = std::cell::RefCell::new(SliderGesture::default());
        #[cfg(target_os = "android")]
        let anchor = element_ref();
        #[cfg(target_os = "android")]
        let slider = slider.element_ref(&anchor);
        slider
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
                    let previous = value();
                    if next != previous {
                        if feedback.crossed(previous, next, step) {
                            #[cfg(target_os = "ios")]
                            if !crate::ui::haptics::legacy_ios()
                                || ticks.borrow_mut().allow_tick(std::time::Instant::now())
                            {
                                crate::ui::haptics::play(Haptic::Selection);
                            }
                            #[cfg(target_os = "android")]
                            anchor.command("tick", nsh_core::JsonValue::Null);
                        }
                        change(next)
                    }
                }
            })
    }
}

/// 移动端原生按钮（iOS `UIButton` / 液态玻璃按钮，Android `Button`），桌面端回退 `nsh-ui` 的 `button()`。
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
            SystemButtonStyle::Standard => nsh_ui::ButtonVariant::Ghost,
            SystemButtonStyle::Glass => nsh_ui::ButtonVariant::Outline,
            SystemButtonStyle::Filled | SystemButtonStyle::ProminentGlass => {
                nsh_ui::ButtonVariant::Default
            }
        };
        nsh_ui::button()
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

#[cfg(test)]
#[test]
fn slider_haptics_follow_value_buckets() {
    use SliderHaptics::*;
    assert!(!Auto.crossed(5.1, 5.9, 0.));
    assert!(Auto.crossed(5.9, 6., 0.));
    assert!(!Auto.crossed(15., 19., 5.));
    assert!(Auto.crossed(55., 10., 5.));
    assert!(!Off.crossed(0., 100., 0.));
    assert!(!Interval(10.).crossed(12., 19., 1.));
    assert!(Interval(10.).crossed(20., 19., 1.));
    assert!(Interval(f64::NAN).crossed(4., 5., 5.));
    assert!(Interval(5.).crossed(-6., -5., 0.));
    assert!(Auto.crossed(110., 111., 0.));
}

#[cfg(any(test, target_os = "android"))]
fn blend_track(primary: i32, progress: f32) -> i32 {
    let mut result = 0;
    for shift in [0, 8, 16, 24] {
        let from = ((0x66808088 >> shift) & 255) as f32;
        let to = ((primary >> shift) & 255) as f32;
        result |= ((from + (to - from) * progress).round() as i32) << shift;
    }
    result
}

#[cfg(test)]
#[test]
fn switch_track_follows_thumb() {
    let primary = 0xff2288eeu32 as i32;
    assert_eq!(blend_track(primary, 0.), 0x66808088);
    assert_eq!(blend_track(primary, 0.5), 0xb35184bbu32 as i32);
    assert_eq!(blend_track(primary, 1.), primary);
}

#[cfg(test)]
#[test]
fn shared_slider_limits_both_thumbs_without_delayed_ticks() {
    use SliderHaptics::{Interval, Off};
    use nsh_ui::SliderValue::Range;
    let start = std::time::Instant::now();
    let at = |ms| start + std::time::Duration::from_millis(ms);
    let mut drag = SliderGesture::default();
    let interval = Interval(5.);
    assert!(drag.tick(interval, Range(1., 20.), start));
    assert!(!drag.tick(interval, Range(5., 20.), at(12)));
    assert!(!drag.tick(interval, Range(6., 20.), at(55)));
    assert!(drag.tick(interval, Range(6., 40.), at(65)));
    assert!(drag.tick(interval, Range(11., 40.), at(115)));
    assert!(!SliderGesture::default().tick(Off, Range(10., 20.), start));
}
