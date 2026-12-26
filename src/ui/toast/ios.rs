use super::swipe::{Cards, remove};
use block2::{DynBlock, RcBlock};
use nsh_core::{element::global, prelude::*};
use nsh_ui::{ToastAutoClose, ToastDismiss, ToasterElement};
use objc2::MainThreadMarker;
use objc2_foundation::NSString;
use objc2_ui_kit::UIView;
use tokio::sync::mpsc;

unsafe extern "C" {
    fn NSHCToastWatch(
        root: &UIView,
        targets: &NSString,
        dismiss: &DynBlock<dyn Fn(*const NSString)>,
    );
    fn NSHCToastStop(root: &UIView);
}

fn on_root(f: impl FnOnce(&UIView) + Send + 'static) {
    drop(run_on_main_thread(move || {
        let mtm = MainThreadMarker::new().expect("UIKit 主线程");
        if let Some(root) = nsh_platform_ios::native_view(mtm, nsh_core::ROOT_ID) {
            f(&root);
        }
    }));
}

pub(super) fn attach(host: ToasterElement) -> ToasterElement {
    let cards = global::<Cards>();
    let (tx, mut rx) = mpsc::unbounded_channel::<String>();
    spawn(async move {
        while let Some(id) = rx.recv().await {
            nsh_ui::dismiss_toast(Some(&id));
        }
    });
    let targets = computed(move || cards.with(Cards::identifiers));
    effect(move || {
        let targets = targets.get();
        if targets.is_empty() {
            on_root(|root| unsafe { NSHCToastStop(root) });
            return;
        }
        let tx = tx.clone();
        let json = serde_json::to_string(&targets).expect("提示标识均为字符串");
        on_root(move |root| {
            let dismiss = RcBlock::new(move |id: *const NSString| {
                // UIKit 持有标识到回调返回，复制到引擎线程再关闭对应的提示。
                if let Some(id) = unsafe { id.as_ref() } {
                    let _ = tx.send(id.to_string());
                }
            });
            unsafe { NSHCToastWatch(root, &NSString::from_str(&json), &dismiss) };
        });
    });
    cleanup(|| on_root(|root| unsafe { NSHCToastStop(root) }));
    host.on_dismiss(|e: &ToastDismiss| remove(&e.id))
        .on_auto_close(|e: &ToastAutoClose| remove(&e.id))
}
