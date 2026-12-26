//! 保留 nsh-ui 的队列、计时和面板出口，定制图标、通知触感与移动端的横滑交互。
use nsh_core::{element::ImageSrc, prelude::*};
use nsh_ui::{
    IconName, ToastAnswer, ToastIcon, ToastKind, ToasterElement,
    components::toast::TOAST_ICON_SIZE,
    foundation::class::Classes,
    theme::{
        semantic::{DESTRUCTIVE, INFO, PRIMARY, SUCCESS, WARNING},
        theme,
    },
};
use std::time::Duration;

#[cfg(target_os = "android")]
mod android;
#[cfg(any(target_os = "android", test))]
mod drag;
#[cfg(target_os = "ios")]
mod ios;
#[cfg(any(target_os = "ios", target_os = "android", test))]
mod swipe;

/// Basic 提示沿用上游队列和返回值，移动端支持通知触感和横滑关闭。
#[derive(Debug, Clone)]
#[must_use = "调用 show() 显示提示"]
pub struct ToastBuilder {
    inner: nsh_ui::ToastBuilder,
    kind: ToastKind,
    haptics: bool,
    id: Option<SharedString>,
    test: Option<SharedString>,
}

pub fn toast(title: impl Into<SharedString>) -> ToastBuilder {
    ToastBuilder {
        inner: nsh_ui::toast(title),
        kind: ToastKind::Default,
        haptics: true,
        id: None,
        test: None,
    }
}

macro_rules! forward {
    ($name:ident($($arg:ident: $ty:ty),+)) => {
        pub fn $name(mut self, $($arg: $ty),+) -> Self {
            self.inner = self.inner.$name($($arg),+);
            self
        }
    };
}

impl ToastBuilder {
    pub fn kind(mut self, value: ToastKind) -> Self {
        self.kind = value;
        self
    }

    /// 移动端成功、警告和错误提示默认反馈一次。其他类型始终静默。
    pub fn haptics(mut self, enabled: bool) -> Self {
        self.haptics = enabled;
        self
    }

    forward!(description(value: impl Into<SharedString>));
    forward!(duration(value: Option<Duration>));
    forward!(action(id: impl Into<SharedString>, label: impl Into<SharedString>));
    forward!(cancel(id: impl Into<SharedString>, label: impl Into<SharedString>));
    forward!(close_button(value: bool));
    forward!(timer(value: bool));
    forward!(accessibility_label(value: impl Into<SharedString>));
    forward!(action_test_id(value: impl Into<SharedString>));
    forward!(cancel_test_id(value: impl Into<SharedString>));
    forward!(close_test_id(value: impl Into<SharedString>));

    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn test_id(mut self, id: impl Into<SharedString>) -> Self {
        self.test = Some(id.into());
        self
    }

    pub fn show(self) -> ToastAnswer {
        let mut inner = self.inner.kind(self.kind);
        #[cfg(any(target_os = "ios", target_os = "android", test))]
        let (id, test) = swipe::register(self.id, self.test);
        #[cfg(not(any(target_os = "ios", target_os = "android", test)))]
        let (id, test) = (self.id, self.test);
        if let Some(id) = id {
            inner = inner.id(id);
        }
        if let Some(test) = test {
            inner = inner.test_id(test);
        }
        super::NativeToastKind::from(self.kind).feedback(self.haptics);
        inner.show()
    }
}

/// 根部挂载一次。可通过 `.render_icon(...)` 覆盖默认的语义图标。
pub fn toaster() -> ToasterElement {
    // 加载圆环继承图标颜色，其他状态由下方的 SVG 指定语义色。
    let t = theme();
    let host = nsh_ui::toaster()
        .icon_class(move || Some(Classes::new().color("", "text", t.color(PRIMARY)).build()))
        .render_icon(|icon: &ToastIcon| {
            let (glyph, token) = match icon.kind {
                ToastKind::Info => (IconName::Info, INFO),
                ToastKind::Success => (IconName::CircleCheck, SUCCESS),
                ToastKind::Warning => (IconName::TriangleAlert, WARNING),
                ToastKind::Error => (IconName::OctagonX, DESTRUCTIVE),
                // 普通消息和加载动画由上游处理。
                ToastKind::Default | ToastKind::Loading => return view().into_element(),
            };
            let t = theme();
            svg(ImageSrc::svg_markup(glyph.markup()))
                .size(move || t.length(TOAST_ICON_SIZE))
                .text_color(move || t.color(token))
                .accessibility_elements_hidden(true)
                .into_element()
        });
    #[cfg(target_os = "ios")]
    // iOS 对带偏移的缩放矩阵插值时会漂移。横条加倍，中心放在起始边，
    // 超出的一半由上游的圆角容器裁剪，仍由原倒计时控制暂停和继续。
    let host = host.timer_style(|s| s.origin_center().min_w(relative(2.)).ms(relative(-1.)));
    #[cfg(any(target_os = "ios", target_os = "android"))]
    let host = swipe::attach(host);
    host
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_uses_native_feedback_only_for_result_notifications() {
        use HapticNotification::{Error, Success, Warning};
        let feedback = |message: &ToastBuilder| {
            crate::ui::NativeToastKind::from(message.kind).notification(message.haptics)
        };
        assert_eq!(feedback(&toast("普通")), None);
        for (kind, expected) in [
            (ToastKind::Default, None),
            (ToastKind::Info, None),
            (ToastKind::Loading, None),
            (ToastKind::Success, Some(Success)),
            (ToastKind::Warning, Some(Warning)),
            (ToastKind::Error, Some(Error)),
        ] {
            let message = toast("提示").kind(kind);
            assert_eq!(feedback(&message), expected);
            let silent = message.haptics(false);
            assert_eq!(feedback(&silent), None);
        }
        let message = toast("提示").kind(ToastKind::Success).kind(ToastKind::Info);
        assert_eq!(feedback(&message), None);
    }
}
