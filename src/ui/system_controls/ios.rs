use block2::RcBlock;
use nsh_core::JsonValue;
use nsh_platform_ios::{ComponentContext, Components, NativeComponent};
use objc2::{MainThreadMarker, rc::Retained};
use objc2_foundation::NSString;
use objc2_ui_kit::*;
use std::{ptr::NonNull, rc::Rc};

enum Widget {
    Switch(Retained<UISwitch>),
    Slider(Retained<UISlider>),
    Button(Retained<UIButton>),
}
struct Control {
    widget: Widget,
    marker: MainThreadMarker,
    label: String,
    symbol: String,
    style: u64,
    disabled: bool,
    color: Option<Retained<UIColor>>,
    foreground: Option<Retained<UIColor>>,
    action: Retained<UIAction>,
    events: UIControlEvents,
}
impl Widget {
    fn control(&self) -> &UIControl {
        match self {
            Self::Switch(v) => v,
            Self::Slider(v) => v,
            Self::Button(v) => v,
        }
    }
}
fn decode_color(v: &JsonValue) -> Retained<UIColor> {
    let bytes = (v.as_u64().unwrap_or_default() as u32).to_be_bytes();
    let [r, g, b, a] = bytes.map(|n| n as f64 / 255.);
    UIColor::colorWithRed_green_blue_alpha(r, g, b, a)
}
impl Control {
    fn new(kind: &str, ctx: ComponentContext) -> Self {
        let marker = MainThreadMarker::new().expect("UIKit 控件需要在主线程创建");
        let widget = match kind {
            "switch" => Widget::Switch(UISwitch::new(marker)),
            "slider" => {
                let slider = UISlider::new(marker);
                slider.setMaximumValue(100.);
                Widget::Slider(slider)
            }
            _ => Widget::Button(UIButton::buttonWithType(UIButtonType::System, marker)),
        };
        let events = if matches!(widget, Widget::Button(_)) {
            UIControlEvents::PrimaryActionTriggered
        } else {
            UIControlEvents::ValueChanged
        };
        // 从事件中读取发送者，避免控件经由 block 强持有自身。
        let handler = RcBlock::new(move |action: NonNull<UIAction>| {
            let Some(sender) = (unsafe { action.as_ref() }).sender() else {
                return;
            };
            if let Some(s) = sender.downcast_ref::<UISwitch>() {
                ctx.emit("change", s.isOn().into())
            } else if let Some(s) = sender.downcast_ref::<UISlider>() {
                ctx.emit("change", s.value().into())
            } else {
                ctx.emit("press", JsonValue::Null)
            }
        });
        let action = unsafe { UIAction::actionWithHandler(RcBlock::as_ptr(&handler), marker) };
        widget.control().addAction_forControlEvents(&action, events);
        Self {
            widget,
            marker,
            label: String::new(),
            symbol: String::new(),
            style: 0,
            disabled: false,
            color: None,
            foreground: None,
            action,
            events,
        }
    }
    fn configure(&self) {
        let Widget::Button(button) = &self.widget else {
            return;
        };
        let mtm = self.marker;
        let (config, uses_accent_bg, uses_accent_fg, force_original_symbol) = match self.style {
            // 0 = Standard：默认纯文字按钮（对齐 iOS 系统 / SwiftUI 默认 Button）
            0 => (
                UIButtonConfiguration::plainButtonConfiguration(mtm),
                false,
                true,
                false,
            ),
            // 1 = Glass：iOS 26+ 透明液态玻璃，iOS 26 以下默认回退为纯文字按钮
            1 if objc2::available!(ios = 26.0) => (
                UIButtonConfiguration::glassButtonConfiguration(mtm),
                false,
                true,
                true,
            ),
            1 => (
                UIButtonConfiguration::plainButtonConfiguration(mtm),
                false,
                true,
                false,
            ),
            // 2 = ProminentGlass：iOS 26+ 强调液态玻璃，iOS 26 以下回退为实心填充按钮
            2 if objc2::available!(ios = 26.0) => (
                UIButtonConfiguration::prominentGlassButtonConfiguration(mtm),
                true,
                false,
                true,
            ),
            // 2（低版本回退）与 3 = Filled：实心主色填充按钮
            _ => (
                UIButtonConfiguration::filledButtonConfiguration(mtm),
                true,
                false,
                false,
            ),
        };
        let icon_color = if uses_accent_fg {
            self.color.as_deref()
        } else {
            self.foreground.as_deref()
        };
        if uses_accent_bg {
            config.setBaseBackgroundColor(self.color.as_deref());
        }
        if let Some(fg) = icon_color {
            config.setBaseForegroundColor(Some(fg));
        }
        config.setTitle(Some(&NSString::from_str(&self.label)));
        if !self.symbol.is_empty()
            && let Some(image) = UIImage::systemImageNamed(&NSString::from_str(&self.symbol))
        {
            // iOS 26 的 glassButtonConfiguration 默认用 labelColor 绘制未着色 SF Symbol，
            // 启用态下通过 AlwaysOriginal 显式带色确保图标与文字同色；禁用态及非玻璃按钮交由 UIKit 自动随状态着色。
            let icon = if force_original_symbol && !self.disabled {
                match icon_color {
                    Some(fg) => image
                        .imageWithTintColor_renderingMode(fg, UIImageRenderingMode::AlwaysOriginal),
                    None => image,
                }
            } else {
                image
            };
            config.setImage(Some(&icon));
            config.setImagePadding(6.0);
        }
        button.setConfiguration(Some(&config));
    }
}
impl Drop for Control {
    fn drop(&mut self) {
        self.widget
            .control()
            .removeAction_forControlEvents(&self.action, self.events)
    }
}
impl NativeComponent for Control {
    fn view(&self) -> &UIView {
        self.widget.control()
    }
    fn set_prop(&mut self, name: &str, value: Option<&JsonValue>) {
        let Some(v) = value else { return };
        match name {
            "label" => {
                self.label = v.as_str().unwrap_or_default().into();
                self.view()
                    .setAccessibilityLabel(Some(&NSString::from_str(&self.label)), self.marker);
                self.configure()
            }
            "style" => {
                self.style = v.as_u64().unwrap_or_default();
                self.configure()
            }
            "symbol" => {
                self.symbol = v.as_str().unwrap_or_default().into();
                self.configure()
            }
            "disabled" => {
                self.disabled = v == true;
                self.widget.control().setEnabled(!self.disabled);
                self.configure();
            }
            "value" => match &self.widget {
                Widget::Switch(s) => s.setOn_animated(v[0] == true, true),
                Widget::Slider(s) => s.setValue(v[0].as_f64().unwrap_or_default() as f32),
                _ => (),
            },
            "color" => {
                let c = decode_color(v);
                match &self.widget {
                    Widget::Switch(s) => s.setOnTintColor(Some(&c)),
                    Widget::Slider(s) => s.setMinimumTrackTintColor(Some(&c)),
                    Widget::Button(b) => {
                        unsafe { b.setTintColor(Some(&c)) };
                        self.color = Some(c);
                        self.configure();
                    }
                }
            }
            "foreground" => {
                if matches!(self.widget, Widget::Button(_)) {
                    self.foreground = Some(decode_color(v));
                    self.configure();
                }
            }
            _ => (),
        }
    }
}
pub(crate) fn register_ios(components: &Components) {
    for kind in ["switch", "slider", "button"] {
        components.register(
            &format!("nsh-components/{kind}"),
            Rc::new(move |ctx| Box::new(Control::new(kind, ctx))),
        )
    }
}
