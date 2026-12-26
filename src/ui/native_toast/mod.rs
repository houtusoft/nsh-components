//! 每个 NSH 表面只显示最新一条原生提示。操作按钮、堆叠等使用 ui::toast。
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

    fn lifetime(&self) -> Option<Duration> {
        self.duration
            .or((self.kind != NativeToastKind::Loading).then_some(Duration::from_secs(2)))
    }

    /// 替换当前提示。异步任务请保留返回的句柄，再用 replace 提交结果。
    pub fn show(self) -> NativeToastHandle {
        let state = global::<State>();
        let serial = state.with_untracked(|s| s.serial + 1);
        let handle = NativeToastHandle { state, serial };
        let lifetime = self.lifetime();
        #[cfg(any(target_os = "ios", target_os = "android"))]
        if self.haptics {
            let feedback = match self.kind {
                NativeToastKind::Success => Some(HapticNotification::Success),
                NativeToastKind::Warning => Some(HapticNotification::Warning),
                NativeToastKind::Error => Some(HapticNotification::Error),
                _ => None,
            };
            if let Some(kind) = feedback {
                haptic(Haptic::Notification(kind));
            }
        }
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
            s.serial = serial;
            s.message = Some(self);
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
    message: Option<NativeToastOptions>,
    #[cfg(any(target_os = "ios", target_os = "android"))]
    hosts: Vec<u64>,
    #[cfg(any(target_os = "ios", target_os = "android"))]
    next_host: u64,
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
            .with_untracked(|s| s.serial == self.serial && s.message.is_some())
    }

    pub fn replace(self, next: NativeToastOptions) -> Option<Self> {
        self.is_current().then(|| next.show())
    }

    fn clear(self) -> bool {
        if !self.is_current() {
            return false;
        }
        self.state.update(|s| s.message = None);
        true
    }

    pub fn dismiss(self) {
        if self.clear() {
            #[cfg(not(any(target_os = "ios", target_os = "android")))]
            nsh_ui::dismiss_toast(Some(FALLBACK));
        }
    }
}

pub fn dismiss_native_toast() {
    let state = global::<State>();
    NativeToastHandle {
        state,
        serial: state.with_untracked(|s| s.serial),
    }
    .dismiss();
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
                    s.message = None;
                }
            })
        });
        native("nsh-components/toast")
            .absolute()
            .size(px(0.))
            .pointer_events(PointerEvents::None)
            .prop("message", move || {
                state.with(|s| {
                    let Some(m) = s.message.as_ref().filter(|_| s.hosts.last() == Some(&host))
                    else {
                        return serde_json::Value::Null;
                    };
                    let rgba = |c| nsh_core::Color::from(nsh_core::element::color(c)).0;
                    serde_json::json!({
                        "serial":s.serial, "title":m.title, "subtitle":m.subtitle,
                        "kind":format!("{:?}",m.kind), "primary":rgba(theme().primary),
                        "dark":nsh_core::element::dark(),
                    })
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
