//! 只在面板挂载到自己的 Dialog 后注册，使用默认优先级，让输入法仍能先处理返回。
use super::back::{Preview, panel_view};
use nsh::{
    ComponentContext, Components, NativeComponent,
    jni::{
        JNIEnv,
        errors::Result,
        objects::{GlobalRef, JObject, JValue},
    },
    proxy,
};
use nsh_core::JsonValue;
use std::{
    rc::Rc,
    sync::{Arc, Mutex},
};

// 仅挂载时探测。若平台更改节点接口，仍由原面板处理返回。
fn node_id(env: &mut JNIEnv<'_>, view: &JObject<'_>) -> Option<i32> {
    if view.is_null() {
        return None;
    }
    let mut read = || -> Result<Option<i32>> {
        if !env.is_instance_of(view, "com/longbridge/nsh/Node")? {
            return Ok(None);
        }
        Ok(Some(env.call_method(view, "nodeId", "()I", &[])?.i()?))
    };
    read().unwrap_or_else(|_| {
        let _ = env.exception_clear();
        None
    })
}

#[derive(Default)]
struct Back {
    dispatcher: Option<GlobalRef>,
    panel: Option<GlobalRef>,
    preview: Preview,
    density: f32,
}

impl Back {
    fn attach(
        &mut self,
        env: &mut JNIEnv<'_>,
        view: &JObject<'_>,
        callback: &JObject<'_>,
    ) -> Result<()> {
        let dispatcher = env
            .call_method(
                view,
                "findOnBackInvokedDispatcher",
                "()Landroid/window/OnBackInvokedDispatcher;",
                &[],
            )?
            .l()?;
        if dispatcher.is_null() || self.dispatcher.is_some() {
            return Ok(());
        }
        // 锚点是面板的直接子节点，Android 原生控件外有一层 ComponentBox。
        let parent = env
            .call_method(view, "getParent", "()Landroid/view/ViewParent;", &[])?
            .l()?;
        let panel = env
            .call_method(parent, "getParent", "()Landroid/view/ViewParent;", &[])?
            .l()?;
        if panel.is_null() || !env.is_instance_of(&panel, "android/view/View")? {
            return Ok(());
        }
        let outer = env
            .call_method(&panel, "getParent", "()Landroid/view/ViewParent;", &[])?
            .l()?;
        let panel = panel_view(panel, outer, |v| node_id(env, v));
        self.density = crate::ui::android_drawable::density(env, view)?;
        let dispatcher = env.new_global_ref(dispatcher)?;
        let panel = env.new_global_ref(panel)?;
        env.call_method(
            &dispatcher,
            "registerOnBackInvokedCallback",
            "(ILandroid/window/OnBackInvokedCallback;)V",
            &[JValue::Int(0), JValue::Object(callback)],
        )?;
        self.dispatcher = Some(dispatcher);
        self.panel = Some(panel);
        Ok(())
    }

    fn detach(&mut self, env: &mut JNIEnv<'_>, callback: &JObject<'_>) -> Result<()> {
        if let Some(dispatcher) = self.dispatcher.take() {
            env.call_method(
                dispatcher,
                "unregisterOnBackInvokedCallback",
                "(Landroid/window/OnBackInvokedCallback;)V",
                &[JValue::Object(callback)],
            )?;
        }
        self.reset(env, false)?;
        self.panel = None;
        Ok(())
    }

    // 预览用额外的矩阵。NSH 继续独占 translationY，包括多档面板在较低档位时已有的偏移。
    fn follow(&mut self, env: &mut JNIEnv<'_>, event: &JObject<'_>) -> Result<()> {
        let Some(panel) = &self.panel else {
            return Ok(());
        };
        let progress = env.call_method(event, "getProgress", "()F", &[])?.f()?;
        self.preview.follow(progress);
        let (offset, scale, alpha) = self.preview.transform(self.density);
        let x = env.call_method(panel, "getWidth", "()I", &[])?.i()? as f32 / 2.;
        let y = env.call_method(panel, "getHeight", "()I", &[])?.i()? as f32;
        env.call_method(panel, "setAlpha", "(F)V", &[JValue::Float(alpha)])?;
        let matrix = env.new_object("android/graphics/Matrix", "()V", &[])?;
        env.call_method(
            &matrix,
            "setScale",
            "(FFFF)V",
            &[
                JValue::Float(scale),
                JValue::Float(scale),
                JValue::Float(x),
                JValue::Float(y),
            ],
        )?;
        env.call_method(
            &matrix,
            "postTranslate",
            "(FF)Z",
            &[JValue::Float(0.), JValue::Float(offset)],
        )?;
        env.call_method(
            panel,
            "setAnimationMatrix",
            "(Landroid/graphics/Matrix;)V",
            &[JValue::Object(&matrix)],
        )?;
        Ok(())
    }

    fn reset(&mut self, env: &mut JNIEnv<'_>, animate: bool) -> Result<()> {
        let (offset, scale, alpha) = self.preview.transform(self.density);
        self.preview.reset();
        let Some(panel) = &self.panel else {
            return Ok(());
        };
        if offset == 0. {
            return Ok(());
        }
        env.call_method(
            panel,
            "setAnimationMatrix",
            "(Landroid/graphics/Matrix;)V",
            &[JValue::Object(&JObject::null())],
        )?;
        env.call_method(panel, "setAlpha", "(F)V", &[JValue::Float(1.)])?;
        if animate {
            // 取消时在原生线程一次性复位三项，translationY 仍由 Sheet 控制。
            let anim = env.new_object(
                "android/view/animation/AnimationSet",
                "(Z)V",
                &[JValue::Bool(1)],
            )?;
            let translate = env.new_object(
                "android/view/animation/TranslateAnimation",
                "(FFFF)V",
                &[
                    JValue::Float(0.),
                    JValue::Float(0.),
                    JValue::Float(offset),
                    JValue::Float(0.),
                ],
            )?;
            let scale = env.new_object(
                "android/view/animation/ScaleAnimation",
                "(FFFFIFIF)V",
                &[
                    JValue::Float(scale),
                    JValue::Float(1.),
                    JValue::Float(scale),
                    JValue::Float(1.),
                    JValue::Int(1),
                    JValue::Float(0.5),
                    JValue::Int(1),
                    JValue::Float(1.),
                ],
            )?;
            let fade = env.new_object(
                "android/view/animation/AlphaAnimation",
                "(FF)V",
                &[JValue::Float(alpha), JValue::Float(1.)],
            )?;
            for part in [&translate, &scale, &fade] {
                env.call_method(
                    &anim,
                    "addAnimation",
                    "(Landroid/view/animation/Animation;)V",
                    &[JValue::Object(part)],
                )?;
            }
            env.call_method(&anim, "setDuration", "(J)V", &[JValue::Long(200)])?;
            env.call_method(
                panel,
                "startAnimation",
                "(Landroid/view/animation/Animation;)V",
                &[JValue::Object(&anim)],
            )?;
        }
        Ok(())
    }
}

struct Anchor {
    view: GlobalRef,
    state: Arc<Mutex<Back>>,
    listener: Option<proxy::Proxy>,
    callback: Option<proxy::Proxy>,
}

impl Anchor {
    fn listen(&mut self, env: &mut JNIEnv<'_>, ctx: ComponentContext) -> Result<()> {
        if env
            .get_static_field("android/os/Build$VERSION", "SDK_INT", "I")?
            .i()?
            < 34
        {
            return Ok(());
        }
        let state = self.state.clone();
        let callback = proxy::implement(
            env,
            &["android.window.OnBackAnimationCallback"],
            move |env, method, args| {
                let mut back = state.lock().unwrap();
                if back.dispatcher.is_none() || back.preview.committed {
                    return Ok(None);
                }
                match method {
                    "onBackStarted" | "onBackProgressed" => {
                        if method == "onBackStarted"
                            && let Some(panel) = &back.panel
                        {
                            env.call_method(panel, "clearAnimation", "()V", &[])?;
                        }
                        if !back.preview.page
                            && env
                                .call_static_method(
                                    "android/animation/ValueAnimator",
                                    "areAnimatorsEnabled",
                                    "()Z",
                                    &[],
                                )?
                                .z()?
                        {
                            let event = env.get_object_array_element(args, 0)?;
                            back.follow(env, &event)?;
                        }
                    }
                    "onBackCancelled" => back.reset(env, true)?,
                    // 确认时不要还原矩阵。面板随 NSH 退出，真正卸载时再清除。
                    "onBackInvoked" => {
                        back.preview.committed = true;
                        drop(back);
                        ctx.emit("back", JsonValue::Null);
                    }
                    _ => {}
                }
                Ok(None)
            },
        )?;
        let state = self.state.clone();
        let target = env.new_global_ref(callback.as_obj())?;
        let listener = proxy::implement(
            env,
            &["android.view.View$OnAttachStateChangeListener"],
            move |env, method, args| {
                let mut back = state.lock().unwrap();
                if method == "onViewAttachedToWindow" {
                    let view = env.get_object_array_element(args, 0)?;
                    back.attach(env, &view, target.as_obj())?;
                } else if method == "onViewDetachedFromWindow" {
                    back.detach(env, target.as_obj())?;
                }
                Ok(None)
            },
        )?;
        env.call_method(
            &self.view,
            "addOnAttachStateChangeListener",
            "(Landroid/view/View$OnAttachStateChangeListener;)V",
            &[JValue::Object(listener.as_obj())],
        )?;
        self.callback = Some(callback);
        self.listener = Some(listener);
        Ok(())
    }
}
impl NativeComponent for Anchor {
    fn view(&self) -> &GlobalRef {
        &self.view
    }
    fn set_prop(&mut self, env: &mut JNIEnv<'_>, name: &str, value: Option<&JsonValue>) {
        let mut back = self.state.lock().unwrap();
        if name == "page" {
            back.preview.page = value.and_then(JsonValue::as_bool).unwrap_or(false);
            if back.preview.page {
                let _ = back.reset(env, false);
            }
        } else if name == "open" && value.and_then(JsonValue::as_bool) == Some(true) {
            let _ = back.reset(env, false);
        }
    }
    fn command(&mut self, env: &mut JNIEnv<'_>, name: &str, _: &JsonValue) {
        if name == "restore" {
            let _ = self.state.lock().unwrap().reset(env, true);
        }
    }
    fn destroy(&mut self, env: &mut JNIEnv<'_>) {
        if let Some(listener) = self.listener.take() {
            let _ = env.call_method(
                &self.view,
                "removeOnAttachStateChangeListener",
                "(Landroid/view/View$OnAttachStateChangeListener;)V",
                &[JValue::Object(listener.as_obj())],
            );
        }
        if let Some(callback) = self.callback.take() {
            let _ = self.state.lock().unwrap().detach(env, callback.as_obj());
        }
    }
}

pub(crate) fn register_android(components: &Components) {
    components.register(
        "nsh-components/sheet-back",
        Rc::new(|ctx| {
            let view = ctx
                .with_env(|env| {
                    let v = env.new_object(
                        "android/view/View",
                        "(Landroid/content/Context;)V",
                        &[JValue::Object(ctx.android_context().as_obj())],
                    )?;
                    env.new_global_ref(v)
                })
                .expect("创建 Android Sheet 返回锚点");
            let mut anchor = Anchor {
                view,
                state: Default::default(),
                listener: None,
                callback: None,
            };
            if let Err(e) = ctx.with_env(|env| anchor.listen(env, ctx.clone())) {
                eprintln!("沿用系统 Sheet 返回处理 {e}");
            }
            Box::new(anchor)
        }),
    );
}
