use nsh_core::JsonValue;
use nsh_platform_ios::{Components, NativeComponent};
use objc2::{MainThreadMarker, rc::Retained};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::NSString;
use objc2_ui_kit::{
    NSTextAlignment, UIActivityIndicatorView, UIColor, UILabel, UIView, UIViewAutoresizing,
};
use std::rc::Rc;

struct Banner {
    root: Retained<UIView>,
    label: Retained<UILabel>,
    spinner: Retained<UIActivityIndicatorView>,
}
impl Banner {
    fn new() -> Self {
        let mtm = MainThreadMarker::new().expect("UIKit 需要在主线程创建");
        let root = UIView::new(mtm);
        root.setFrame(CGRect::new(CGPoint::ZERO, CGSize::new(300., 80.)));
        root.setUserInteractionEnabled(false);
        root.setBackgroundColor(Some(&UIColor::secondarySystemBackgroundColor()));
        let label = UILabel::new(mtm);
        label.setFrame(CGRect::new(CGPoint::new(28., 0.), CGSize::new(244., 80.)));
        label.setAutoresizingMask(
            UIViewAutoresizing::FlexibleWidth | UIViewAutoresizing::FlexibleHeight,
        );
        label.setNumberOfLines(3);
        label.setTextAlignment(NSTextAlignment::Center);
        root.addSubview(&label);
        let spinner = UIActivityIndicatorView::new(mtm);
        spinner.setFrame(CGRect::new(CGPoint::new(8., 28.), CGSize::new(24., 24.)));
        spinner.setHidesWhenStopped(true);
        root.addSubview(&spinner);
        Self {
            root,
            label,
            spinner,
        }
    }
}
impl NativeComponent for Banner {
    fn view(&self) -> &UIView {
        &self.root
    }
    fn set_prop(&mut self, name: &str, value: Option<&JsonValue>) {
        if name != "message" {
            return;
        }
        let v = value.unwrap_or(&JsonValue::Null);
        self.label.setText(Some(&NSString::from_str(
            v["text"].as_str().unwrap_or_default(),
        )));
        if v["loading"] == true {
            self.spinner.startAnimating()
        } else {
            self.spinner.stopAnimating()
        }
    }
}
pub(crate) fn register_ios(components: &Components) {
    components.register("nsh-components/toast", Rc::new(|_| Box::new(Banner::new())));
}
