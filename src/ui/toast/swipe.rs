use nsh_core::{element::global, prelude::*};
use nsh_ui::{ToastAnswer, ToastKind};
use std::{collections::HashMap, time::Duration};

/// 只记录仍可触摸的卡片，按 NSH 表面隔离。顺序、计时与回调仍归 nsh-ui。
#[derive(Default, Clone)]
pub(super) struct Cards {
    next: u64,
    targets: HashMap<SharedString, (SharedString, u64)>,
}

impl Cards {
    // 同名测试标识无法唯一确定卡片，避免误关其他提示。
    pub(super) fn identifiers(&self) -> HashMap<String, String> {
        let mut unique = HashMap::new();
        for (test, generation) in self.targets.values() {
            unique
                .entry(test.to_string())
                .and_modify(|v| *v = None)
                .or_insert(Some(generation));
        }
        unique
            .into_iter()
            .filter_map(|(test, id)| Some((test, id?.to_string())))
            .collect()
    }

    // 原生动画只持有本次展示的编号。即使同 ID 原位更新也要丢弃旧回调。
    fn resolve(&self, token: &str) -> Option<SharedString> {
        let generation = token.parse::<u64>().ok()?;
        self.targets
            .iter()
            .find_map(|(id, (_, n))| (*n == generation).then(|| id.clone()))
    }

    fn register(
        &mut self,
        id: Option<SharedString>,
        test: Option<SharedString>,
    ) -> (SharedString, SharedString) {
        self.next += 1;
        let id = id.unwrap_or_else(|| format!("nsh-toast-{}", self.next).into());
        let test = test
            .or_else(|| self.targets.get(&id).map(|v| v.0.clone()))
            .unwrap_or_else(|| format!("nsh-components/toast/{}", self.next).into());
        self.targets.insert(id.clone(), (test.clone(), self.next));
        (id, test)
    }
}

pub(super) fn remove(id: &SharedString) {
    global::<Cards>().update(|cards| {
        cards.targets.remove(id);
    });
}

#[cfg(any(target_os = "ios", target_os = "android"))]
pub(super) fn attach(host: nsh_ui::ToasterElement) -> nsh_ui::ToasterElement {
    use nsh_ui::{ToastAutoClose, ToastDismiss};
    use tokio::sync::mpsc;
    let cards = global::<Cards>();
    let (tx, mut rx) = mpsc::unbounded_channel::<String>();
    spawn(async move {
        while let Some(token) = rx.recv().await {
            let Some(id) = cards.with_untracked(|c| c.resolve(&token)) else {
                continue;
            };
            nsh_ui::dismiss_toast(Some(&id));
        }
    });
    let targets = computed(move || cards.with(Cards::identifiers));
    #[cfg(target_os = "ios")]
    super::ios::watch(targets, tx);
    #[cfg(target_os = "android")]
    super::android::watch(targets, tx);
    host.on_dismiss(|e: &ToastDismiss| remove(&e.id))
        .on_auto_close(|e: &ToastAutoClose| remove(&e.id))
}

/// 移动端记录 Toast 与触摸目标的对应关系，沿用上游的配置和返回值。
#[derive(Debug, Clone)]
#[must_use = "调用 show() 显示提示"]
pub struct ToastBuilder {
    inner: nsh_ui::ToastBuilder,
    id: Option<SharedString>,
    test: Option<SharedString>,
}

pub fn toast(title: impl Into<SharedString>) -> ToastBuilder {
    ToastBuilder {
        inner: nsh_ui::toast(title),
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
    forward!(description(value: impl Into<SharedString>));
    forward!(kind(value: ToastKind));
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
        let cards = global::<Cards>();
        let mut next = cards.get_untracked();
        let (id, test) = next.register(self.id, self.test);
        cards.set(next);
        self.inner.id(id).test_id(test).show()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_ui::{ToastAutoClose, ToastDismiss};

    #[test]
    fn stable_targets_and_ambiguous_identifiers() {
        let mut cards = Cards::default();
        let a = cards.register(None, None);
        let b = cards.register(None, None);
        assert_ne!(a, b);
        let old = cards.identifiers()[a.1.as_ref()].clone();
        assert_eq!(a, cards.register(Some(a.0.clone()), None));
        assert_eq!(cards.resolve(&old), None);
        assert_eq!(
            cards.resolve(&cards.identifiers()[a.1.as_ref()]),
            Some(a.0.clone())
        );
        assert_eq!(cards.identifiers().len(), 2);
        cards.register(Some(a.0), Some(b.1));
        assert!(cards.identifiers().is_empty());
    }

    #[component]
    fn SwipeTest() -> impl IntoElement {
        let cards = global::<Cards>();
        view()
            .child(
                view()
                    .on_press(|| {
                        toast("保留").duration(None).show();
                        toast("加载")
                            .id("task")
                            .test_id("target")
                            .kind(ToastKind::Loading)
                            .show();
                    })
                    .child("打开"),
            )
            .child(
                view()
                    .on_press(|| {
                        toast("完成")
                            .id("task")
                            .kind(ToastKind::Success)
                            .description("更新")
                            .timer(true)
                            .close_button(true)
                            .accessibility_label("任务完成")
                            .action("undo", "撤销")
                            .cancel("no", "取消")
                            .action_test_id("action")
                            .cancel_test_id("cancel")
                            .close_test_id("close")
                            .show();
                    })
                    .child("更新任务"),
            )
            .child(
                view()
                    .on_press(move || {
                        let id = cards
                            .with_untracked(|c| c.resolve(&c.identifiers()["target"]))
                            .unwrap();
                        nsh_ui::dismiss_toast(Some(&id));
                    })
                    .child("滑掉"),
            )
            .child(
                view()
                    .on_press(|| {
                        toast("超时")
                            .duration(Some(Duration::from_millis(150)))
                            .show();
                    })
                    .child("计时"),
            )
            .child(text(move || {
                format!("剩余{}", cards.with(|c| c.targets.len()))
            }))
            .child(
                crate::ui::toaster()
                    .on_dismiss(|e: &ToastDismiss| remove(&e.id))
                    .on_auto_close(|e: &ToastAutoClose| remove(&e.id)),
            )
    }

    #[test]
    fn dismiss_only_the_updated_card_and_forget_expired_targets() {
        let mut config = nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<SwipeTest>());
        config.clock = nsh_engine::Clock::manual(std::time::SystemTime::now());
        let mut app = nsh_testing::Headless::start(config).unwrap();
        app.first_render().unwrap();
        for (button, remaining) in [("打开", 2), ("更新任务", 2), ("滑掉", 1), ("计时", 1)]
        {
            app.press(&format!("text:{button}")).unwrap();
            app.run_for(Duration::from_millis(1100)).unwrap();
            let screen = app.screen();
            assert!(
                screen.id(&format!("text:剩余{remaining}")).is_ok(),
                "{button} {:?}",
                screen.texts()
            );
            assert!(screen.id("text:保留").is_ok());
            assert_eq!(
                screen.id("role:alert[任务完成]").is_ok(),
                button == "更新任务"
            );
        }
    }
}
