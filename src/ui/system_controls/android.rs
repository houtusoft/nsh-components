use nsh::{
    ComponentContext, Components, NativeComponent,
    jni::{
        JNIEnv,
        errors::Result,
        objects::{GlobalRef, JValue},
    },
    proxy,
};
use nsh_core::JsonValue;
use std::{
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
struct Control {
    view: GlobalRef,
    writing: Arc<AtomicBool>,
    _listener: proxy::Proxy,
    kind: &'static str,
}
impl Control {
    fn new(env: &mut JNIEnv<'_>, kind: &'static str, ctx: ComponentContext) -> Result<Self> {
        let (class, interface, method) = match kind {
            "switch" => (
                "Switch",
                "android.widget.CompoundButton$OnCheckedChangeListener",
                "setOnCheckedChangeListener",
            ),
            "slider" => (
                "SeekBar",
                "android.widget.SeekBar$OnSeekBarChangeListener",
                "setOnSeekBarChangeListener",
            ),
            _ => (
                "Button",
                "android.view.View$OnClickListener",
                "setOnClickListener",
            ),
        };
        let obj = env.new_object(
            format!("android/widget/{class}"),
            "(Landroid/content/Context;)V",
            &[JValue::Object(ctx.android_context().as_obj())],
        )?;
        let view = env.new_global_ref(obj)?;
        if kind == "slider" {
            env.call_method(&view, "setMax", "(I)V", &[JValue::Int(10000)])?;
        }
        if kind == "button" {
            env.call_method(&view, "setAllCaps", "(Z)V", &[JValue::Bool(0)])?;
        }
        let writing = Arc::new(AtomicBool::new(false));
        let updating = writing.clone();
        let listener = proxy::implement(env, &[interface], move |env, method, args| {
            match method {
                "onClick" => ctx.emit("press", JsonValue::Null),
                "onCheckedChanged" => {
                    if !updating.load(Ordering::Relaxed) {
                        let checked = env.get_object_array_element(args, 1)?;
                        ctx.emit(
                            "change",
                            env.call_method(checked, "booleanValue", "()Z", &[])?
                                .z()?
                                .into(),
                        );
                    }
                }
                "onProgressChanged" => {
                    let user = env.get_object_array_element(args, 2)?;
                    if env.call_method(user, "booleanValue", "()Z", &[])?.z()? {
                        let progress = env.get_object_array_element(args, 1)?;
                        ctx.emit(
                            "change",
                            (env.call_method(progress, "intValue", "()I", &[])?.i()? as f64 / 100.)
                                .into(),
                        );
                    }
                }
                _ => (),
            }
            Ok(None)
        })?;
        env.call_method(
            &view,
            method,
            format!("(L{};)V", interface.replace('.', "/")),
            &[JValue::Object(listener.as_obj())],
        )?;
        Ok(Self {
            view,
            writing,
            _listener: listener,
            kind,
        })
    }
    fn apply(&self, env: &mut JNIEnv<'_>, name: &str, v: &JsonValue) -> Result<()> {
        let obj = &self.view;
        match name {
            "disabled" => {
                env.call_method(
                    obj,
                    "setEnabled",
                    "(Z)V",
                    &[JValue::Bool((v != true).into())],
                )?;
            }
            "label" => {
                let title = env.new_string(v.as_str().unwrap_or_default())?;
                env.call_method(
                    obj,
                    if self.kind == "button" {
                        "setText"
                    } else {
                        "setContentDescription"
                    },
                    "(Ljava/lang/CharSequence;)V",
                    &[JValue::Object(&title)],
                )?;
            }
            "value" if self.kind == "slider" => {
                env.call_method(
                    obj,
                    "setProgress",
                    "(I)V",
                    &[JValue::Int(
                        (v[0].as_f64().unwrap_or_default() * 100.).round() as i32,
                    )],
                )?;
            }
            "value" if self.kind == "switch" => {
                // CompoundButton.setChecked 同步通知监听器，写回期间屏蔽这次通知。
                self.writing.store(true, Ordering::Relaxed);
                let result = env.call_method(
                    obj,
                    "setChecked",
                    "(Z)V",
                    &[JValue::Bool((v[0] == true).into())],
                );
                self.writing.store(false, Ordering::Relaxed);
                result?;
            }
            "color" => {
                let argb = (v.as_u64().unwrap_or_default() as u32).rotate_right(8) as i32;
                let tint = env
                    .call_static_method(
                        "android/content/res/ColorStateList",
                        "valueOf",
                        "(I)Landroid/content/res/ColorStateList;",
                        &[JValue::Int(argb)],
                    )?
                    .l()?;
                if self.kind == "button" {
                    env.call_method(obj, "setTextColor", "(I)V", &[JValue::Int(argb)])?;
                } else {
                    env.call_method(
                        obj,
                        "setThumbTintList",
                        "(Landroid/content/res/ColorStateList;)V",
                        &[JValue::Object(&tint)],
                    )?;
                    if self.kind == "slider" {
                        env.call_method(
                            obj,
                            "setProgressTintList",
                            "(Landroid/content/res/ColorStateList;)V",
                            &[JValue::Object(&tint)],
                        )?;
                    }
                }
            }
            _ => (),
        }
        Ok(())
    }
}
impl NativeComponent for Control {
    fn view(&self) -> &GlobalRef {
        &self.view
    }
    fn set_prop(&mut self, env: &mut JNIEnv<'_>, name: &str, value: Option<&JsonValue>) {
        if let Some(v) = value
            && self.apply(env, name, v).is_err()
        {
            let _ = env.exception_clear();
            eprintln!("Android 系统控件 {} 无法设置 {name}", self.kind)
        }
    }
}
pub(crate) fn register_android(components: &Components) {
    for kind in ["switch", "slider", "button"] {
        components.register(
            &format!("nsh-components/{kind}"),
            Rc::new(move |ctx| {
                Box::new(
                    ctx.with_env(|env| Control::new(env, kind, ctx.clone()))
                        .expect("创建 Android 系统控件"),
                )
            }),
        )
    }
}
