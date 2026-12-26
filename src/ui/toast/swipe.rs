use nsh_core::{element::global, prelude::*};
use std::collections::HashMap;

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

pub(super) fn register(
    id: Option<SharedString>,
    test: Option<SharedString>,
) -> (Option<SharedString>, Option<SharedString>) {
    let cards = global::<Cards>();
    let mut next = cards.get_untracked();
    let (id, test) = next.register(id, test);
    cards.set(next);
    (Some(id), Some(test))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::{ToastAutoClose, ToastDismiss, ToastKind, toast};
    use std::time::Duration;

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
