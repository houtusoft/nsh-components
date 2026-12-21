use block2::{DynBlock, RcBlock};
use nsh_core::JsonValue;
use nsh_platform_ios::{Components, NativeComponent};
use objc2::{MainThreadMarker, rc::Retained};
use objc2_foundation::NSString;
use objc2_ui_kit::UIView;
use std::{
    ffi::{CStr, c_char},
    rc::Rc,
};
unsafe extern "C" {
    fn nsh_select_create(
        callback: &DynBlock<dyn Fn(*const c_char)>,
        visibility: &DynBlock<dyn Fn(i32)>,
        tap: &DynBlock<dyn Fn()>,
    ) -> *mut UIView;
    fn nsh_select_update(view: &UIView, state: &NSString);
    fn nsh_select_open(view: &UIView);
    fn nsh_select_close(view: &UIView);
}
struct Anchor(Retained<UIView>);
impl NativeComponent for Anchor {
    fn view(&self) -> &UIView {
        &self.0
    }
    fn command(&mut self, name: &str, _: &JsonValue) {
        if name == "open" {
            unsafe { nsh_select_open(&self.0) }
        }
    }
    fn set_prop(&mut self, name: &str, value: Option<&JsonValue>) {
        if name == "state"
            && let Some(value) = value
        {
            unsafe { nsh_select_update(&self.0, &NSString::from_str(&value.to_string())) }
        }
    }
}
impl Drop for Anchor {
    fn drop(&mut self) {
        unsafe { nsh_select_close(&self.0) }
    }
}
pub(crate) fn register_ios(c: &Components) {
    c.register(
        "nsh-components/select",
        Rc::new(|ctx| {
            MainThreadMarker::new().expect("UIKit 主线程");
            let events = ctx.clone();
            let visibility = RcBlock::new(move |open: i32| {
                events.emit("open", JsonValue::Bool(open != 0));
            });
            let taps = ctx.clone();
            let tap = RcBlock::new(move || {
                taps.emit("tap", JsonValue::Null);
            });
            let block = RcBlock::new(move |id: *const c_char| {
                // 字符串由当前回调的 NSString 持有，返回前复制。
                if !id.is_null() {
                    ctx.emit(
                        "change",
                        JsonValue::from(unsafe { CStr::from_ptr(id) }.to_string_lossy().as_ref()),
                    )
                }
            });
            let view = unsafe { Retained::from_raw(nsh_select_create(&block, &visibility, &tap)) }
                .expect("创建选择器");
            Box::new(Anchor(view))
        }),
    )
}
