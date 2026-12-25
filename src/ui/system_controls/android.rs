use crate::ui::android_drawable::{density, ripple, rounded};
use nsh::{
    ComponentContext, Components, NativeComponent,
    jni::{
        JNIEnv,
        errors::Result,
        objects::{
            GlobalRef, JObject, JValue,
            JValueGen::{Bool, Int, Object},
        },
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

use super::blend_track;
// Switch 在 draw 时给滑块设置实际边界，使用上一帧的位置兼顾手势拖动和系统回弹。
// 仅在布局、触摸或受控值变化后采样，静止的列表不需要逐帧调用 JNI。
struct Track {
    frame: proxy::Proxy,
    touch: proxy::Proxy,
    state: Arc<std::sync::Mutex<Motion>>,
}

#[derive(Default)]
struct Motion {
    tint: Option<GlobalRef>,
    primary: i32,
    inset: i32,
    last: Option<i32>,
    remaining: u8,
    deadline: Option<std::time::Instant>,
    dragging: bool,
}

impl Motion {
    fn sample(&mut self, env: &mut JNIEnv<'_>, view: &GlobalRef) -> Result<()> {
        let Some(tint) = &self.tint else {
            return Ok(());
        };
        let bounds = |env: &mut JNIEnv<'_>, method: &str| -> Result<(i32, i32)> {
            let drawable = env
                .call_method(view, method, "()Landroid/graphics/drawable/Drawable;", &[])?
                .l()?;
            let rect = env
                .call_method(drawable, "getBounds", "()Landroid/graphics/Rect;", &[])?
                .l()?;
            Ok((
                env.get_field(&rect, "left", "I")?.i()?,
                env.get_field(&rect, "right", "I")?.i()?,
            ))
        };
        let (left, right) = bounds(env, "getTrackDrawable")?;
        let (x, end) = bounds(env, "getThumbDrawable")?;
        let travel = right - left - 2 * self.inset - (end - x);
        if travel <= 0 || end <= x {
            return Ok(());
        }
        let mut fraction = ((x - left - self.inset) as f32 / travel as f32).clamp(0., 1.);
        if env
            .call_method(view, "getLayoutDirection", "()I", &[])?
            .i()?
            == 1
        {
            fraction = 1. - fraction;
        }
        let color = blend_track(self.primary, fraction);
        if self.last != Some(color) {
            env.call_method(tint, "setTint", "(I)V", &[Int(color)])?;
            env.call_method(view, "invalidate", "()V", &[])?;
            self.last = Some(color);
        }
        Ok(())
    }
}

fn schedule(
    env: &mut JNIEnv<'_>,
    view: &GlobalRef,
    frame: &JObject<'_>,
    motion: &std::sync::Mutex<Motion>,
) -> Result<()> {
    let mut state = motion.lock().unwrap();
    if state.remaining == 0 {
        env.call_method(
            view,
            "postOnAnimation",
            "(Ljava/lang/Runnable;)V",
            &[Object(frame)],
        )?;
    }
    state.remaining = 4;
    state.deadline = Some(std::time::Instant::now() + std::time::Duration::from_secs(3));
    Ok(())
}

impl Track {
    fn new(env: &mut JNIEnv<'_>, view: &GlobalRef) -> Result<Self> {
        let state = Arc::new(std::sync::Mutex::new(Motion::default()));
        let motion = state.clone();
        let target = view.clone();
        let callback = Arc::new(std::sync::OnceLock::<GlobalRef>::new());
        let runnable = callback.clone();
        let frame = proxy::implement(env, &["java.lang.Runnable"], move |env, _, _| {
            let mut s = motion.lock().unwrap();
            let previous = s.last;
            s.sample(env, &target)?;
            s.remaining = if s.last != previous {
                4
            } else {
                s.remaining.saturating_sub(1)
            };
            // 动画放慢或高刷新率时，前几帧可能还没有跨过一个像素。
            // 手指停驻时等待下次触摸，松手后跟到目标端点。
            if s.remaining == 0
                && s.deadline
                    .is_some_and(|end| std::time::Instant::now() < end)
                && env.call_method(&target, "isShown", "()Z", &[])?.z()?
                && !s.dragging
            {
                let checked = env.call_method(&target, "isChecked", "()Z", &[])?.z()?;
                let goal = if checked { s.primary } else { 0x66808088 };
                if s.last != Some(goal) {
                    s.remaining = 4;
                }
            }
            if s.remaining > 0
                && let Some(frame) = runnable.get()
            {
                env.call_method(
                    &target,
                    "postOnAnimation",
                    "(Ljava/lang/Runnable;)V",
                    &[Object(frame)],
                )?;
            }
            Ok(None)
        })?;
        let task = env.new_global_ref(frame.as_obj())?;
        let _ = callback.set(task.clone());
        let target = view.clone();
        let motion = state.clone();
        let pass = env
            .get_static_field("java/lang/Boolean", "FALSE", "Ljava/lang/Boolean;")?
            .l()?;
        let pass = env.new_global_ref(pass)?;
        let touch = proxy::implement(
            env,
            &[
                "android.view.View$OnTouchListener",
                "android.view.View$OnLayoutChangeListener",
            ],
            move |env, method, args| {
                // Switch 短按松手后仍可能保持 pressed，只有真实的触摸序列才暂停追踪。
                if method == "onTouch" {
                    let event = env.get_object_array_element(args, 1)?;
                    let action = env.call_method(event, "getActionMasked", "()I", &[])?.i()?;
                    motion.lock().unwrap().dragging = !matches!(action, 1 | 3); // UP / CANCEL
                }
                schedule(env, &target, task.as_obj(), &motion)?;
                Ok((method == "onTouch").then(|| pass.clone()))
            },
        )?;
        env.call_method(
            view,
            "setOnTouchListener",
            "(Landroid/view/View$OnTouchListener;)V",
            &[Object(touch.as_obj())],
        )?;
        env.call_method(
            view,
            "addOnLayoutChangeListener",
            "(Landroid/view/View$OnLayoutChangeListener;)V",
            &[Object(touch.as_obj())],
        )?;
        Ok(Self {
            frame,
            touch,
            state,
        })
    }
}

fn layer<'a>(
    env: &mut JNIEnv<'a>,
    shape: &JObject<'_>,
    vertical: i32,
    padding: i32,
) -> Result<JObject<'a>> {
    let layers = env.new_object_array(1, "android/graphics/drawable/Drawable", shape)?;
    let layer = env.new_object(
        "android/graphics/drawable/LayerDrawable",
        "([Landroid/graphics/drawable/Drawable;)V",
        &[Object(&layers)],
    )?;
    env.call_method(
        &layer,
        "setLayerInset",
        "(IIIII)V",
        &[Int(0), Int(0), Int(vertical), Int(0), Int(vertical)],
    )?;
    env.call_method(
        &layer,
        "setPadding",
        "(IIII)V",
        &[Int(padding), Int(0), Int(padding), Int(0)],
    )?;
    Ok(layer)
}

fn switch_style(
    env: &mut JNIEnv<'_>,
    view: &JObject<'_>,
    capsule: bool,
    primary: i32,
    motion: &mut Motion,
) -> Result<()> {
    let scale = density(env, view)?;
    let dp = |n: f32| (n * scale).round() as i32;
    let thumb = rounded(env, if capsule { -1 } else { primary }, 14. * scale)?;
    let diameter = dp(if capsule { 24. } else { 20. });
    env.call_method(&thumb, "setSize", "(II)V", &[Int(diameter), Int(diameter)])?;
    // Switch 会从轨道尺寸中减去滑块的 opticalInsets，直接包 InsetDrawable
    // 会把胶囊也缩小。只在图层内部留白，轨道的左右 padding 限定滑块行程。
    let thumb = layer(env, &thumb, dp(if capsule { 3. } else { 5. }), 0)?;
    let checked = env.call_method(view, "isChecked", "()Z", &[])?.z()?;
    let initial = if checked { primary } else { 0x66808088 };
    let track = rounded(env, -1, 15. * scale)?;
    motion.primary = primary;
    motion.last = Some(initial);
    motion.inset = if capsule { dp(3.) } else { 0 };
    let width = dp(if capsule { 52. } else { 40. });
    env.call_method(
        &track,
        "setSize",
        "(II)V",
        &[Int(width), Int(dp(if capsule { 30. } else { 14. }))],
    )?;
    let track = layer(
        env,
        &track,
        if capsule { 0 } else { dp(8.) },
        if capsule { dp(3.) } else { 0 },
    )?;
    env.call_method(view, "setBackgroundColor", "(I)V", &[Int(0)])?;
    env.call_method(view, "setShowText", "(Z)V", &[Bool(0)])?;
    env.call_method(view, "setSplitTrack", "(Z)V", &[Bool(0)])?;
    env.call_method(view, "setSwitchMinWidth", "(I)V", &[Int(width)])?;
    env.call_method(
        view,
        "setThumbTintList",
        "(Landroid/content/res/ColorStateList;)V",
        &[Object(&JObject::null())],
    )?;
    env.call_method(
        view,
        "setThumbDrawable",
        "(Landroid/graphics/drawable/Drawable;)V",
        &[Object(&thumb)],
    )?;
    env.call_method(
        view,
        "setTrackDrawable",
        "(Landroid/graphics/drawable/Drawable;)V",
        &[Object(&track)],
    )?;

    env.call_method(
        view,
        "setTrackTintList",
        "(Landroid/content/res/ColorStateList;)V",
        &[Object(&JObject::null())],
    )?;
    let installed = env
        .call_method(
            view,
            "getTrackDrawable",
            "()Landroid/graphics/drawable/Drawable;",
            &[],
        )?
        .l()?;
    env.call_method(&installed, "setTint", "(I)V", &[Int(initial)])?;
    motion.tint = Some(env.new_global_ref(installed)?);
    Ok(())
}

struct Control {
    track: Option<Track>,
    view: GlobalRef,
    writing: Arc<AtomicBool>,
    _listener: proxy::Proxy,
    kind: &'static str,
    capsule: bool,
    primary: Option<i32>,
    foreground: Option<i32>,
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
            env.call_method(&view, "setAllCaps", "(Z)V", &[Bool(0)])?;
            // 去掉系统矩形按钮自带的投影和内边距，保留 Button 的焦点与点击处理。
            env.call_method(
                &view,
                "setStateListAnimator",
                "(Landroid/animation/StateListAnimator;)V",
                &[Object(&JObject::null())],
            )?;
            env.call_method(&view, "setElevation", "(F)V", &[JValue::Float(0.)])?;
            env.call_method(&view, "setGravity", "(I)V", &[Int(17)])?;
            env.call_method(
                &view,
                "setPadding",
                "(IIII)V",
                &[Int(0), Int(0), Int(0), Int(0)],
            )?;
            env.call_method(
                &view,
                "setBackgroundTintList",
                "(Landroid/content/res/ColorStateList;)V",
                &[Object(&JObject::null())],
            )?;
        }
        let track = (kind == "switch")
            .then(|| Track::new(env, &view))
            .transpose()?;
        let writing = Arc::new(AtomicBool::new(false));
        let updating = writing.clone();
        let switch = if let Some(t) = &track {
            Some((
                view.clone(),
                t.state.clone(),
                env.new_global_ref(t.frame.as_obj())?,
            ))
        } else {
            None
        };
        // 复用滑块的监听器，onTouch 返回 false，让 SeekBar 继续处理原生点击和拖动。
        let mut interfaces = vec![interface];
        let pass = if kind == "slider" {
            interfaces.push("android.view.View$OnTouchListener");
            let value = env
                .get_static_field("java/lang/Boolean", "FALSE", "Ljava/lang/Boolean;")?
                .l()?;
            Some(env.new_global_ref(value)?)
        } else {
            None
        };
        let listener = proxy::implement(env, &interfaces, move |env, method, args| {
            match method {
                "onClick" => ctx.emit("press", JsonValue::Null),
                "onCheckedChanged" => {
                    if !updating.load(Ordering::Relaxed) {
                        // 键盘和无障碍操作没有触摸序列，也要启动轨道更新。
                        if let Some((view, state, frame)) = &switch {
                            schedule(env, view, frame.as_obj(), state)?;
                        }
                        let checked = env.get_object_array_element(args, 1)?;
                        ctx.emit(
                            "change",
                            env.call_method(checked, "booleanValue", "()Z", &[])?
                                .z()?
                                .into(),
                        );
                    }
                }
                "onTouch" => {
                    // 等 onStartTrackingTouch 再申请会太晚，斜拖的第一步可能已交给 Sheet。
                    let event = env.get_object_array_element(args, 1)?;
                    let action = env.call_method(event, "getActionMasked", "()I", &[])?.i()?;
                    if matches!(action, 0 | 1 | 3) {
                        // DOWN / UP / CANCEL
                        let slider = env.get_object_array_element(args, 0)?;
                        let parent = env
                            .call_method(slider, "getParent", "()Landroid/view/ViewParent;", &[])?
                            .l()?;
                        if !parent.is_null() {
                            env.call_method(
                                parent,
                                "requestDisallowInterceptTouchEvent",
                                "(Z)V",
                                &[Bool((action == 0).into())],
                            )?;
                        }
                    }
                    return Ok(pass.clone());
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
        if kind == "slider" {
            env.call_method(
                &view,
                "setOnTouchListener",
                "(Landroid/view/View$OnTouchListener;)V",
                &[Object(listener.as_obj())],
            )?;
        }
        Ok(Self {
            track,
            view,
            writing,
            _listener: listener,
            kind,
            capsule: true,
            primary: None,
            foreground: None,
        })
    }
    fn apply(&mut self, env: &mut JNIEnv<'_>, name: &str, v: &JsonValue) -> Result<()> {
        let obj = &self.view;
        match name {
            "disabled" => {
                if matches!(self.kind, "switch" | "button") {
                    env.call_method(
                        obj,
                        "setAlpha",
                        "(F)V",
                        &[JValue::Float(if v == true { 0.45 } else { 1. })],
                    )?;
                }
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
                if env.call_method(obj, "isChecked", "()Z", &[])?.z()? == (v[0] == true) {
                    return Ok(());
                }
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
                if let Some(track) = &self.track {
                    schedule(env, obj, track.frame.as_obj(), &track.state)?;
                }
            }
            "capsule" | "color" if self.kind == "switch" => {
                if name == "color" {
                    self.primary =
                        Some((v.as_u64().unwrap_or_default() as u32).rotate_right(8) as i32);
                } else {
                    self.capsule = v == true;
                }
                if let (Some(color), Some(track)) = (self.primary, &self.track) {
                    switch_style(
                        env,
                        obj,
                        self.capsule,
                        color,
                        &mut track.state.lock().unwrap(),
                    )?;
                    schedule(env, obj, track.frame.as_obj(), &track.state)?;
                }
            }
            "color" | "foreground" if self.kind == "button" => {
                let argb = (v.as_u64().unwrap_or_default() as u32).rotate_right(8) as i32;
                if name == "foreground" {
                    self.foreground = Some(argb);
                    env.call_method(obj, "setTextColor", "(I)V", &[Int(argb)])?;
                } else {
                    self.primary = Some(argb);
                }
                if let (Some(fill), Some(text)) = (self.primary, self.foreground) {
                    let radius = 999. * density(env, obj.as_obj())?;
                    let ink = (text & 0x00ffffff) | 0x32000000;
                    ripple(env, obj.as_obj(), fill, ink, radius)?;
                }
            }
            "color" => {
                let argb = (v.as_u64().unwrap_or_default() as u32).rotate_right(8) as i32;
                let tint = env
                    .call_static_method(
                        "android/content/res/ColorStateList",
                        "valueOf",
                        "(I)Landroid/content/res/ColorStateList;",
                        &[Int(argb)],
                    )?
                    .l()?;
                for method in ["setThumbTintList", "setProgressTintList"] {
                    env.call_method(
                        obj,
                        method,
                        "(Landroid/content/res/ColorStateList;)V",
                        &[Object(&tint)],
                    )?;
                }
            }
            _ => (),
        }
        Ok(())
    }
}
impl NativeComponent for Control {
    fn command(&mut self, env: &mut JNIEnv<'_>, name: &str, _: &JsonValue) {
        if self.kind == "slider" && name == "tick" {
            // Android 14 起提供连续分档专用的轻触反馈，旧版与 NSH Selection 一致。
            let mut tick = || -> Result<()> {
                let sdk = env
                    .get_static_field("android/os/Build$VERSION", "SDK_INT", "I")?
                    .i()?;
                let kind = if sdk >= 34 { 27 } else { 4 }; // SEGMENT_FREQUENT_TICK / CLOCK_TICK
                env.call_method(&self.view, "performHapticFeedback", "(I)Z", &[Int(kind)])?;
                Ok(())
            };
            if tick().is_err() {
                let _ = env.exception_clear();
            }
        }
    }
    fn destroy(&mut self, env: &mut JNIEnv<'_>) {
        if self.track.is_some() || self.kind == "slider" {
            let _ = env.call_method(
                &self.view,
                "setOnTouchListener",
                "(Landroid/view/View$OnTouchListener;)V",
                &[Object(&JObject::null())],
            );
        }
        if let Some(track) = &self.track {
            let _ = env.call_method(
                &self.view,
                "removeOnLayoutChangeListener",
                "(Landroid/view/View$OnLayoutChangeListener;)V",
                &[Object(track.touch.as_obj())],
            );
            let _ = env.call_method(
                &self.view,
                "removeCallbacks",
                "(Ljava/lang/Runnable;)Z",
                &[Object(track.frame.as_obj())],
            );
        }
    }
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

pub(super) fn configure_scroll(
    env: &mut JNIEnv<'_>,
    node: nsh_core::NodeId,
    dark: bool,
    menu: bool,
) -> Result<()> {
    let Some(host) = nsh::native_view(env, node)? else {
        return Ok(());
    };
    // NSH Scroll 的直接子视图还包含刷新指示器，只处理竖向 ScrollView。
    if !env.is_instance_of(&host, "android/view/ViewGroup")? {
        return Ok(());
    }
    for index in 0..env.call_method(&host, "getChildCount", "()I", &[])?.i()? {
        let view = env
            .call_method(&host, "getChildAt", "(I)Landroid/view/View;", &[Int(index)])?
            .l()?;
        if !env.is_instance_of(&view, "android/widget/ScrollView")? {
            continue;
        }
        if menu {
            // 外层 Base Menu 本身也是 ScrollView。不要把内层到达边界后的位移
            // 传给外层，否则 Android 会跳过自身的 EdgeEffect。
            env.call_method(&view, "setNestedScrollingEnabled", "(Z)V", &[Bool(0)])?;
        }
        // 自 Android 10 起可通过公开 API 指定系统滚动条的滑块。
        if env
            .get_static_field("android/os/Build$VERSION", "SDK_INT", "I")?
            .i()?
            < 29
        {
            break;
        }
        let scale = density(env, &view)?;
        let color = if dark {
            0x80ffffffu32 as i32
        } else {
            0x73000000
        };
        let thumb = rounded(env, color, 2. * scale)?;
        let size = (3. * scale).round() as i32;
        env.call_method(&thumb, "setSize", "(II)V", &[Int(size), Int(size)])?;
        env.call_method(
            &view,
            "setVerticalScrollbarThumbDrawable",
            "(Landroid/graphics/drawable/Drawable;)V",
            &[Object(&thumb)],
        )?;
        break;
    }
    Ok(())
}
