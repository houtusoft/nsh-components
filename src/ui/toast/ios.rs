use block2::{DynBlock, RcBlock};
use nsh_core::prelude::*;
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

pub(super) fn watch(
    targets: Memo<std::collections::HashMap<String, String>>,
    tx: mpsc::UnboundedSender<String>,
) {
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
}
