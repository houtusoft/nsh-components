use block2::{DynBlock, RcBlock};
use nsh_core::JsonValue;
use nsh_platform_ios::{Components, NativeComponent};
use objc2::{MainThreadMarker, rc::Retained};
use objc2_foundation::NSString;
use objc2_ui_kit::UIView;
use std::rc::Rc;

unsafe extern "C" {
    fn NSHCBannerCreate(dismiss: &DynBlock<dyn Fn(u64)>) -> *mut UIView;
    fn NSHCBannerUpdate(anchor: &UIView, message: &NSString);
}

struct Banner(Retained<UIView>);
impl NativeComponent for Banner {
    fn view(&self) -> &UIView {
        &self.0
    }
    fn set_prop(&mut self, name: &str, value: Option<&JsonValue>) {
        if name == "message" {
            let json = value.unwrap_or(&JsonValue::Null).to_string();
            unsafe { NSHCBannerUpdate(&self.0, &NSString::from_str(&json)) }
        }
    }
}
pub(crate) fn register_ios(components: &Components) {
    components.register(
        "nsh-components/toast",
        Rc::new(|ctx| {
            MainThreadMarker::new().expect("UIKit 主线程");
            let dismiss =
                RcBlock::new(move |serial: u64| ctx.emit("dismiss", JsonValue::from(serial)));
            let anchor =
                unsafe { Retained::from_raw(NSHCBannerCreate(&dismiss)) }.expect("创建 Toast 锚点");
            Box::new(Banner(anchor))
        }),
    );
}
