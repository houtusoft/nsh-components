use crate::ui::android_drawable::{density, rounded};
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

fn track_colors<'a>(env: &mut JNIEnv<'a>, primary: i32) -> Result<JObject<'a>> {
    let states = env.new_object_array(2, "[I", JObject::null())?;
    let checked = env.new_int_array(1)?;
    env.set_int_array_region(&checked, 0, &[16842912])?; // android.R.attr.state_checked
    env.set_object_array_element(&states, 0, checked)?;
    env.set_object_array_element(&states, 1, env.new_int_array(0)?)?;
    let colors = env.new_int_array(2)?;
    env.set_int_array_region(&colors, 0, &[primary, 0x66808088])?;
    env.new_object(
        "android/content/res/ColorStateList",
        "([[I[I)V",
        &[Object(&states), Object(&colors)],
    )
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
) -> Result<()> {
    // 两种外观均使用真正的 Switch。颜色由 checked 状态驱动，保留系统滑动与回弹动画。
    let scale = density(env, view)?;
    let dp = |n: f32| (n * scale).round() as i32;
    let thumb = rounded(env, if capsule { -1 } else { primary }, 14. * scale)?;
    let diameter = dp(if capsule { 24. } else { 20. });
    env.call_method(&thumb, "setSize", "(II)V", &[Int(diameter), Int(diameter)])?;
    // Switch 会从轨道尺寸中减去滑块的 opticalInsets，直接包 InsetDrawable
    // 会把胶囊也缩小。只在图层内部留白，轨道的左右 padding 限定滑块行程。
    let thumb = layer(env, &thumb, dp(if capsule { 3. } else { 5. }), 0)?;
    let track = rounded(env, primary, 15. * scale)?;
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
    let track_tint = track_colors(env, primary)?;
    env.call_method(
        view,
        "setTrackTintList",
        "(Landroid/content/res/ColorStateList;)V",
        &[Object(&track_tint)],
    )?;
    Ok(())
}

struct Control {
    view: GlobalRef,
    writing: Arc<AtomicBool>,
    _listener: proxy::Proxy,
    kind: &'static str,
    capsule: bool,
    primary: Option<i32>,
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
            capsule: true,
            primary: None,
        })
    }
    fn apply(&mut self, env: &mut JNIEnv<'_>, name: &str, v: &JsonValue) -> Result<()> {
        let obj = &self.view;
        match name {
            "disabled" => {
                if self.kind == "switch" {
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
            "capsule" | "color" if self.kind == "switch" => {
                if name == "color" {
                    self.primary =
                        Some((v.as_u64().unwrap_or_default() as u32).rotate_right(8) as i32);
                } else {
                    self.capsule = v == true;
                }
                if let Some(color) = self.primary {
                    switch_style(env, obj, self.capsule, color)?;
                }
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
