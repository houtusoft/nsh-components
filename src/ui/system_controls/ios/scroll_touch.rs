//! 当前 NSH 的 Scroll 没有触摸延迟属性。仅显式设置时插入零尺寸子视图，
//! 挂载时找到最近的滚动容器，离开窗口时还原原值。
use super::*;
use objc2::{DefinedClass, MainThreadOnly, define_class, msg_send, rc::Weak};
use objc2_foundation::NSObject;
use std::cell::{Cell, RefCell};

#[derive(Default)]
struct State {
    delays: Cell<Option<bool>>,
    attached: RefCell<Option<(Weak<UIScrollView>, bool)>>,
}

define_class!(
    #[unsafe(super(UIView, UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = State]
    #[name = "NSHComponentsScrollTouch"]
    struct ScrollTouch;

    impl ScrollTouch {
        #[unsafe(method(didMoveToWindow))]
        fn did_move_to_window(&self) {
            unsafe { let _: () = msg_send![super(self), didMoveToWindow]; }
            self.sync();
        }
    }
);

impl ScrollTouch {
    fn restore(&self) {
        if let Some((owner, original)) = self.ivars().attached.take()
            && let Some(scroll) = owner.load()
        {
            scroll.setDelaysContentTouches(original);
        }
    }

    fn sync(&self) {
        let Some(delays) = self
            .ivars()
            .delays
            .get()
            .filter(|_| self.window().is_some())
        else {
            self.restore();
            return;
        };
        let mut ancestor = self.superview();
        while let Some(view) = ancestor {
            if let Ok(scroll) = view.clone().downcast::<UIScrollView>() {
                if self.ivars().attached.borrow().is_none() {
                    self.ivars()
                        .attached
                        .replace(Some((Weak::new(&scroll), scroll.delaysContentTouches())));
                }
                scroll.setDelaysContentTouches(delays);
                return;
            }
            ancestor = view.superview();
        }
    }
}

struct TouchOption(Retained<ScrollTouch>);

impl NativeComponent for TouchOption {
    fn view(&self) -> &UIView {
        &self.0
    }

    fn set_prop(&mut self, name: &str, value: Option<&JsonValue>) {
        if name == "delaysContentTouches" {
            self.0
                .ivars()
                .delays
                .set(value.and_then(JsonValue::as_bool));
            self.0.sync();
        }
    }
}

impl Drop for TouchOption {
    fn drop(&mut self) {
        self.0.ivars().delays.set(None);
        self.0.restore();
    }
}

pub(super) fn register(components: &Components) {
    components.register(
        "nsh-components/scroll-touch",
        Rc::new(|_| {
            let this =
                ScrollTouch::alloc(MainThreadMarker::new().unwrap()).set_ivars(State::default());
            let view: Retained<ScrollTouch> = unsafe { msg_send![super(this), init] };
            view.setUserInteractionEnabled(false);
            Box::new(TouchOption(view))
        }),
    );
}
