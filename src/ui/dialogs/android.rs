use nsh::{
    Components, NativeComponent,
    jni::{
        JNIEnv,
        errors::Result,
        objects::{GlobalRef, JValue},
    },
};
use nsh_core::JsonValue;
use std::rc::Rc;
struct AndroidToast {
    root: GlobalRef,
    context: GlobalRef,
    toast: Option<GlobalRef>,
}
impl AndroidToast {
    fn clear(&mut self, env: &mut JNIEnv<'_>) -> Result<()> {
        if let Some(toast) = self.toast.take() {
            env.call_method(toast.as_obj(), "cancel", "()V", &[])?;
        }
        env.call_method(self.root.as_obj(), "removeAllViews", "()V", &[])?;
        Ok(())
    }
    fn present(&mut self, env: &mut JNIEnv<'_>, value: Option<&JsonValue>) -> Result<()> {
        self.clear(env)?;
        let Some(v) = value else { return Ok(()) };
        let context = JValue::Object(self.context.as_obj());
        let text = env.new_string(v["text"].as_str().unwrap_or_default())?;
        if v["loading"] == true {
            let progress = env.new_object(
                "android/widget/ProgressBar",
                "(Landroid/content/Context;)V",
                &[context],
            )?;
            let label = env.new_object(
                "android/widget/TextView",
                "(Landroid/content/Context;)V",
                &[context],
            )?;
            env.call_method(
                &label,
                "setText",
                "(Ljava/lang/CharSequence;)V",
                &[JValue::Object(&text)],
            )?;
            env.call_method(&label, "setTextColor", "(I)V", &[JValue::Int(-1)])?;
            let root = self.root.as_obj();
            env.call_method(
                root,
                "setBackgroundColor",
                "(I)V",
                &[JValue::Int(0xee222222u32 as i32)],
            )?;
            env.call_method(root, "setGravity", "(I)V", &[JValue::Int(17)])?;
            for child in [&progress, &label] {
                env.call_method(
                    root,
                    "addView",
                    "(Landroid/view/View;)V",
                    &[JValue::Object(child)],
                )?;
            }
        } else {
            let toast = env
                .call_static_method(
                    "android/widget/Toast",
                    "makeText",
                    "(Landroid/content/Context;Ljava/lang/CharSequence;I)Landroid/widget/Toast;",
                    &[context, JValue::Object(&text), JValue::Int(0)],
                )?
                .l()?;
            env.call_method(&toast, "show", "()V", &[])?;
            self.toast = Some(env.new_global_ref(toast)?);
        }
        Ok(())
    }
}
impl NativeComponent for AndroidToast {
    fn view(&self) -> &GlobalRef {
        &self.root
    }
    fn set_prop(&mut self, env: &mut JNIEnv<'_>, name: &str, value: Option<&JsonValue>) {
        if name == "message" && self.present(env, value).is_err() {
            let _ = env.exception_clear();
        }
    }
    fn destroy(&mut self, env: &mut JNIEnv<'_>) {
        if self.clear(env).is_err() {
            let _ = env.exception_clear();
        }
    }
}
pub(crate) fn register_android(components: &Components) {
    components.register(
        "nsh-components/toast",
        Rc::new(|ctx| {
            let context = ctx.android_context().clone();
            let root = ctx
                .with_env(|env| {
                    let view = env.new_object(
                        "android/widget/LinearLayout",
                        "(Landroid/content/Context;)V",
                        &[JValue::Object(context.as_obj())],
                    )?;
                    env.new_global_ref(view)
                })
                .expect("创建 Android 提示视图");
            Box::new(AndroidToast {
                root,
                context,
                toast: None,
            })
        }),
    );
}
