//! 移动端短提示按展示顺序覆盖，分别计时。操作按钮使用 ui::toast。
use nsh_core::{element::global, prelude::*};
use std::time::Duration;

#[cfg(target_os = "ios")]
mod ios;
#[cfg(target_os = "ios")]
pub(crate) use ios::register_ios;
#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
pub(crate) use android::register_android;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NativeToastKind {
    #[default]
    Plain,
    Info,
    Success,
    Warning,
    Error,
    Loading,
}

impl NativeToastKind {
    // 两种 Toast 仅在提交新消息时反馈，出口重挂载、主题变化和关闭都不触发。
    pub(super) fn notification(self, enabled: bool) -> Option<HapticNotification> {
        if !enabled {
            return None;
        }
        match self {
            Self::Success => Some(HapticNotification::Success),
            Self::Warning => Some(HapticNotification::Warning),
            Self::Error => Some(HapticNotification::Error),
            Self::Plain | Self::Info | Self::Loading => None,
        }
    }

    pub(super) fn feedback(self, enabled: bool) {
        if let Some(kind) = self.notification(enabled) {
            crate::haptics::play(Haptic::Notification(kind));
        }
    }
}

impl From<nsh_ui::ToastKind> for NativeToastKind {
    fn from(kind: nsh_ui::ToastKind) -> Self {
        use nsh_ui::ToastKind;
        match kind {
            ToastKind::Default => Self::Plain,
            ToastKind::Info => Self::Info,
            ToastKind::Success => Self::Success,
            ToastKind::Warning => Self::Warning,
            ToastKind::Error => Self::Error,
            ToastKind::Loading => Self::Loading,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeToastOptions {
    pub title: String,
    pub subtitle: String,
    pub kind: NativeToastKind,
    pub haptics: bool,
    /// 短提示的图文最小间距（iOS pt / Android dp），默认分别为 16 和 12。
    pub icon_spacing: Option<u16>,
    /// 未指定时短消息显示 2 秒，加载持续到关闭或更新。
    pub duration: Option<Duration>,
}

pub fn native_toast(title: impl Into<String>) -> NativeToastOptions {
    NativeToastOptions::new(title)
}

impl NativeToastOptions {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            subtitle: String::new(),
            kind: NativeToastKind::Plain,
            haptics: true,
            icon_spacing: None,
            duration: None,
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

    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = Some(duration);
        self
    }

    pub fn haptics(mut self, enabled: bool) -> Self {
        self.haptics = enabled;
        self
    }

    /// 配置短提示图文间距，最大为 64。加载提示保持原布局。
    pub fn icon_spacing(mut self, spacing: u16) -> Self {
        self.icon_spacing = Some(spacing.min(64));
        self
    }

    fn lifetime(&self) -> Option<Duration> {
        self.duration
            .or((self.kind != NativeToastKind::Loading).then_some(Duration::from_secs(2)))
    }

    /// 在移动端覆盖先前的短提示，底层继续计时。加载提示始终由下一条消息替换。
    pub fn show(self) -> NativeToastHandle {
        self.present(global::<State>(), false)
    }

    fn present(self, state: Signal<State>, replace: bool) -> NativeToastHandle {
        let serial = state.with_untracked(|s| s.serial + 1);
        let handle = NativeToastHandle { state, serial };
        let lifetime = self.lifetime();
        self.kind.feedback(self.haptics);
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        {
            use nsh_ui::ToastKind;
            let kind = match self.kind {
                NativeToastKind::Plain => ToastKind::Default,
                NativeToastKind::Info => ToastKind::Info,
                NativeToastKind::Success => ToastKind::Success,
                NativeToastKind::Warning => ToastKind::Warning,
                NativeToastKind::Error => ToastKind::Error,
                NativeToastKind::Loading => ToastKind::Loading,
            };
            let mut toast = nsh_ui::toast(self.title.clone())
                .id(FALLBACK)
                .kind(kind)
                .duration(lifetime);
            if !self.subtitle.is_empty() {
                toast = toast.description(self.subtitle.clone());
            }
            let answer = toast.show();
            Owner::detached().run(|| {
                spawn(async move {
                    answer.await;
                    handle.clear();
                });
            });
        }
        state.update(|s| {
            s.push(
                serial,
                self,
                replace,
                cfg!(any(target_os = "ios", target_os = "android")),
            )
        });
        #[cfg(any(target_os = "ios", target_os = "android"))]
        if let Some(delay) = lifetime {
            Owner::detached().run(|| {
                set_timeout(delay, move || handle.dismiss());
            });
        }
        if lifetime.is_none() {
            cleanup(move || handle.dismiss());
        }
        handle
    }
}

#[cfg(not(any(target_os = "ios", target_os = "android")))]
const FALLBACK: &str = "nsh-components/native-toast";

#[derive(Clone, Default)]
struct State {
    serial: u64,
    messages: Vec<(u64, NativeToastOptions)>,
    #[cfg(any(target_os = "ios", target_os = "android"))]
    hosts: Vec<u64>,
    #[cfg(any(target_os = "ios", target_os = "android"))]
    next_host: u64,
}

impl State {
    fn current(&self) -> Option<u64> {
        self.messages.last().map(|(id, _)| *id)
    }

    fn push(&mut self, serial: u64, message: NativeToastOptions, replace: bool, stack: bool) {
        // 桌面回退只有一个固定 ID。移动端也不保留被覆盖的加载任务，避免旧 HUD 重新出现。
        if !stack {
            self.messages.clear();
        } else if replace
            || self
                .messages
                .last()
                .is_some_and(|(_, m)| m.kind == NativeToastKind::Loading)
        {
            self.messages.pop();
        }
        self.serial = serial;
        self.messages.push((serial, message));
    }

    fn remove(&mut self, serial: u64) {
        self.messages.retain(|(id, _)| *id != serial);
    }
}

/// 句柄只对本次展示有效，丢弃句柄不会主动关闭提示。
#[derive(Clone, Copy)]
pub struct NativeToastHandle {
    state: Signal<State>,
    serial: u64,
}

impl NativeToastHandle {
    pub fn is_current(self) -> bool {
        self.state
            .with_untracked(|s| s.current() == Some(self.serial))
    }

    /// 只替换当前顶层，底层和已失效的句柄不能覆盖新消息。
    pub fn replace(self, next: NativeToastOptions) -> Option<Self> {
        self.is_current().then(|| next.present(self.state, true))
    }

    fn clear(self) -> bool {
        if !self
            .state
            .with_untracked(|s| s.messages.iter().any(|(id, _)| *id == self.serial))
        {
            return false;
        }
        self.state.update(|s| s.remove(self.serial));
        true
    }

    /// 仅关闭本条消息，即使它正被其他提示覆盖。
    pub fn dismiss(self) {
        if self.clear() {
            #[cfg(not(any(target_os = "ios", target_os = "android")))]
            nsh_ui::dismiss_toast(Some(FALLBACK));
        }
    }
}

/// 关闭当前最上层的原生提示。
pub fn dismiss_native_toast() {
    let state = global::<State>();
    if let Some(serial) = state.with_untracked(State::current) {
        NativeToastHandle { state, serial }.dismiss();
    }
}

/// 关闭当前表面的全部原生提示，包括仍在计时的底层消息。
pub fn dismiss_all_native_toasts() {
    #[cfg(any(target_os = "ios", target_os = "android"))]
    global::<State>().update(|s| s.messages.clear());
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    dismiss_native_toast();
}

/// 在根视图挂载一次。NativeSheet 内的出口会自动接管最上层窗口。
#[component]
pub fn NativeToaster() -> impl IntoElement {
    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        use crate::theme::theme;
        let state = global::<State>();
        let host = state.with_untracked(|s| s.next_host + 1);
        state.update(|s| {
            s.next_host = host;
            s.hosts.push(host);
        });
        cleanup(move || {
            state.update(|s| {
                s.hosts.retain(|id| *id != host);
                if s.hosts.is_empty() {
                    s.messages.clear();
                }
            })
        });
        native("nsh-components/toast")
            .absolute()
            .size(px(0.))
            .pointer_events(PointerEvents::None)
            .prop("message", move || {
                state.with(|s| {
                    if s.hosts.last() != Some(&host) || s.messages.is_empty() {
                        return serde_json::Value::Null;
                    }
                    let primary = nsh_core::Color::from(nsh_core::element::color(theme().primary)).0;
                    let dark = nsh_core::element::dark();
                    let encode = |(serial, m): &(u64, NativeToastOptions)| serde_json::json!({
                        "serial":serial, "title":m.title, "subtitle":m.subtitle,
                        "kind":format!("{:?}",m.kind), "primary":primary, "dark":dark,
                        "iconSpacing":m.icon_spacing.unwrap_or(if cfg!(target_os = "ios") {16} else {12}).min(64),
                    });
                    #[cfg(target_os = "ios")]
                    return serde_json::Value::Array(s.messages.iter().map(encode).collect());
                    #[cfg(target_os = "android")]
                    s.messages.last().map(encode).unwrap_or_default()
                })
            })
            .on_native_event(move |event: &nsh_core::element::NativeEvent| {
                if event.name.as_ref() == "dismiss"
                    && let Some(serial) = event.data.as_u64()
                {
                    NativeToastHandle { state, serial }.dismiss();
                }
            })
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    view().absolute().size(px(0.))
}

/// 声明式入口，随挂载显示，卸载时只关闭自己创建的提示。
pub fn native_toast_banner(options: NativeToastOptions) -> AnyElement {
    let handle = options.show();
    cleanup(move || handle.dismiss());
    native_toaster().into_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covered_messages_expire_independently() {
        let mut state = State::default();
        let long = native_toast("上传").duration(Duration::from_secs(8));
        let short = native_toast("成功");
        assert_eq!(long.lifetime(), Some(Duration::from_secs(8)));
        assert_eq!(short.lifetime(), Some(Duration::from_secs(2)));
        state.push(1, long, false, true);
        state.push(2, short.clone(), false, true);
        state.push(3, short, false, true);
        state.remove(2);
        assert_eq!(state.current(), Some(3));
        state.remove(3);
        assert_eq!(state.current(), Some(1));
        state.remove(1);
        assert_eq!(state.current(), None);
    }

    #[test]
    fn replacing_the_top_never_restores_an_old_task() {
        let mut state = State::default();
        let loading = native_toast("加载").kind(NativeToastKind::Loading);
        state.push(1, native_toast("底层"), false, true);
        state.push(2, loading.clone(), false, true);
        state.push(3, loading, false, true);
        state.push(4, native_toast("完成"), true, true);
        state.push(5, native_toast("修正"), true, true);
        state.remove(4);
        assert_eq!(state.current(), Some(5));
        state.remove(5);
        assert_eq!(state.current(), Some(1));
        state.messages.clear();
        state.push(6, native_toast("新提示"), false, true);
        state.remove(1);
        assert_eq!(state.current(), Some(6));
    }
}
