//! 当前窗口中的原生提示。使用不可触摸的 PopupWindow，避免系统 Toast 队列和限流。
use crate::ui::android_drawable::{density, rounded};
use nsh::{
    Components, NativeComponent,
    jni::{
        JNIEnv,
        errors::Result,
        objects::{
            GlobalRef, JObject,
            JValueGen::{Bool, Float, Int, Object},
        },
    },
    proxy,
};
use nsh_core::JsonValue;
use std::rc::Rc;

struct AndroidToast {
    root: GlobalRef,
    popup: Option<GlobalRef>,
    pending: Option<proxy::Proxy>,
    visible: Option<JsonValue>,
}

fn display(
    env: &mut JNIEnv<'_>,
    root: &JObject<'_>,
    popup: &JObject<'_>,
    loading: bool,
    dp: f32,
) -> Result<()> {
    if !env
        .call_method(root, "isAttachedToWindow", "()Z", &[])?
        .z()?
    {
        return Ok(());
    }
    let gravity = if loading { 17 } else { 81 };
    let y = if loading {
        0
    } else {
        (84. * dp).round() as i32
    };
    env.call_method(
        popup,
        "showAtLocation",
        "(Landroid/view/View;III)V",
        &[Object(root), Int(gravity), Int(0), Int(y)],
    )?;
    Ok(())
}

impl AndroidToast {
    fn clear(&mut self, env: &mut JNIEnv<'_>) -> Result<()> {
        self.visible = None;
        self.pending = None;
        if let Some(popup) = self.popup.take() {
            env.call_method(popup, "dismiss", "()V", &[])?;
        }
        Ok(())
    }

    fn present(&mut self, env: &mut JNIEnv<'_>, value: Option<&JsonValue>) -> Result<()> {
        // 底层消息到期时，保留顶层窗口和正在播放的淡入动画。
        if self.visible.as_ref() == value {
            return Ok(());
        }
        self.clear(env)?;
        let Some(m) = value.filter(|m| m.is_object()) else {
            return Ok(());
        };
        let root = self.root.as_obj();
        let dp = density(env, root)?;
        let px = |size: f32| (size * dp).round() as i32;
        let context = env
            .call_method(root, "getContext", "()Landroid/content/Context;", &[])?
            .l()?;
        let new_view = |env: &mut JNIEnv<'_>, class: &str| -> Result<GlobalRef> {
            let v = env.new_object(class, "(Landroid/content/Context;)V", &[Object(&context)])?;
            env.new_global_ref(v)
        };
        let loading = m["kind"] == "Loading";
        let dark = m["dark"] == true;
        let panel = new_view(env, "android/widget/LinearLayout")?;
        env.call_method(&panel, "setGravity", "(I)V", &[Int(17)])?;
        let pad = if loading { 20. } else { 14. };
        env.call_method(
            &panel,
            "setPadding",
            "(IIII)V",
            &[Int(px(18.)), Int(px(pad)), Int(px(18.)), Int(px(pad))],
        )?;
        let shape = rounded(
            env,
            if dark != loading {
                0xffeeeeeeu32
            } else {
                0xff2c2c2fu32
            } as i32,
            dp * if loading { 20. } else { 30. },
        )?;
        env.call_method(
            &panel,
            "setBackground",
            "(Landroid/graphics/drawable/Drawable;)V",
            &[Object(&shape)],
        )?;
        let leading = if loading {
            let progress = new_view(env, "android/widget/ProgressBar")?;
            let color = (m["primary"].as_u64().unwrap_or_default() as u32).rotate_right(8);
            let tint = env
                .call_static_method(
                    "android/content/res/ColorStateList",
                    "valueOf",
                    "(I)Landroid/content/res/ColorStateList;",
                    &[Int(color as i32)],
                )?
                .l()?;
            env.call_method(
                &progress,
                "setIndeterminateTintList",
                "(Landroid/content/res/ColorStateList;)V",
                &[Object(&tint)],
            )?;
            progress
        } else {
            let icon = new_view(env, "android/widget/ImageView")?;
            let info = env
                .call_method(
                    &context,
                    "getApplicationInfo",
                    "()Landroid/content/pm/ApplicationInfo;",
                    &[],
                )?
                .l()?;
            let resource = env.get_field(info, "icon", "I")?.i()?;
            env.call_method(&icon, "setImageResource", "(I)V", &[Int(resource)])?;
            icon
        };
        let size = px(if loading { 30. } else { 24. });
        env.call_method(
            &panel,
            "addView",
            "(Landroid/view/View;II)V",
            &[Object(leading.as_obj()), Int(size), Int(size)],
        )?;
        let title = m["title"].as_str().unwrap_or_default();
        let subtitle = m["subtitle"].as_str().unwrap_or_default();
        let text = env.new_string(if subtitle.is_empty() {
            title.to_owned()
        } else {
            format!("{title}\n{subtitle}")
        })?;
        let label = new_view(env, "android/widget/TextView")?;
        env.call_method(
            &label,
            "setText",
            "(Ljava/lang/CharSequence;)V",
            &[Object(&text)],
        )?;
        env.call_method(
            &label,
            "setTextColor",
            "(I)V",
            &[Int(if dark != loading {
                0xff202124u32 as i32
            } else {
                -1
            })],
        )?;
        env.call_method(&label, "setTextSize", "(F)V", &[Float(14.)])?;
        let spacing = if loading {
            12.
        } else {
            m["iconSpacing"].as_f64().unwrap_or(12.) as f32
        };
        env.call_method(
            &label,
            "setPaddingRelative",
            "(IIII)V",
            &[Int(px(spacing)), Int(0), Int(0), Int(0)],
        )?;
        env.call_method(&label, "setMaxWidth", "(I)V", &[Int(px(264.))])?;
        env.call_method(&label, "setMaxLines", "(I)V", &[Int(3)])?;
        env.call_method(&label, "setAccessibilityLiveRegion", "(I)V", &[Int(1)])?;
        env.call_method(
            &panel,
            "addView",
            "(Landroid/view/View;)V",
            &[Object(label.as_obj())],
        )?;
        let popup = env.new_object(
            "android/widget/PopupWindow",
            "(Landroid/view/View;II)V",
            &[Object(panel.as_obj()), Int(-2), Int(-2)],
        )?;
        env.call_method(&popup, "setTouchable", "(Z)V", &[Bool(0)])?;
        env.call_method(&popup, "setElevation", "(F)V", &[Float(5. * dp)])?;
        // 系统 Animation_Toast 的退出会与下一条重叠。只在内容上执行短淡入。
        env.call_method(&popup, "setAnimationStyle", "(I)V", &[Int(0)])?;
        env.call_method(&panel, "setAlpha", "(F)V", &[Float(0.)])?;
        let anim = env
            .call_method(
                &panel,
                "animate",
                "()Landroid/view/ViewPropertyAnimator;",
                &[],
            )?
            .l()?;
        env.call_method(
            &anim,
            "alpha",
            "(F)Landroid/view/ViewPropertyAnimator;",
            &[Float(1.)],
        )?;
        env.call_method(
            &anim,
            "setDuration",
            "(J)Landroid/view/ViewPropertyAnimator;",
            &[nsh::jni::objects::JValue::Long(130)],
        )?;
        let popup = env.new_global_ref(popup)?;
        self.popup = Some(popup.clone());
        // 初始属性可能早于视图挂载。post 会等锚点进入对应的 Activity / Dialog 窗口。
        let anchor = self.root.clone();
        let task = proxy::implement(env, &["java.lang.Runnable"], move |env, _, _| {
            display(env, anchor.as_obj(), popup.as_obj(), loading, dp)?;
            Ok(None)
        })?;
        env.call_method(
            root,
            "post",
            "(Ljava/lang/Runnable;)Z",
            &[Object(task.as_obj())],
        )?;
        self.pending = Some(task);
        self.visible = Some(m.clone());
        Ok(())
    }
}
impl NativeComponent for AndroidToast {
    fn view(&self) -> &GlobalRef {
        &self.root
    }
    fn set_prop(&mut self, env: &mut JNIEnv<'_>, name: &str, value: Option<&JsonValue>) {
        if name == "message"
            && let Err(error) = self.present(env, value)
        {
            let _ = env.exception_clear();
            eprintln!("Android Toast 展示失败 {error}");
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
            let root = ctx
                .with_env(|env| {
                    let view = env.new_object(
                        "android/view/View",
                        "(Landroid/content/Context;)V",
                        &[Object(ctx.android_context().as_obj())],
                    )?;
                    env.new_global_ref(view)
                })
                .expect("创建 Android Toast 锚点");
            Box::new(AndroidToast {
                root,
                popup: None,
                pending: None,
                visible: None,
            })
        }),
    );
}
