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

struct Anchor {
    button: GlobalRef,
    ctx: ComponentContext,
    popup: Arc<Mutex<Option<GlobalRef>>>,
    listeners: Vec<proxy::Proxy>,
}

use crate::ui::android_drawable::{density, ripple, rounded};
use nsh::jni::objects::JValueGen::{Bool, Float, Int, Object};

fn argb(value: &JsonValue) -> i32 {
    (value.as_u64().unwrap_or_default() as u32).rotate_right(8) as i32
}

fn dot(env: &mut JNIEnv<'_>, view: &JObject<'_>, color: &JsonValue, scale: f32) -> Result<()> {
    let Some(hex) = color.as_u64() else {
        return Ok(());
    };
    let shape = rounded(env, hex as i32 | (0xff000000u32 as i32), 8. * scale)?;
    let d = (16. * scale).round() as i32;
    env.call_method(&shape, "setSize", "(II)V", &[Int(d), Int(d)])?;
    env.call_method(&shape, "setStroke", "(II)V", &[Int(1), Int(0x55808080)])?;
    env.call_method(
        view,
        "setCompoundDrawablesRelativeWithIntrinsicBounds",
        concat!(
            "(Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;",
            "Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;)V"
        ),
        &[
            Object(&shape),
            Object(&JObject::null()),
            Object(&JObject::null()),
            Object(&JObject::null()),
        ],
    )?;
    env.call_method(
        view,
        "setCompoundDrawablePadding",
        "(I)V",
        &[Int((10. * scale) as i32)],
    )?;
    Ok(())
}

fn style_option(
    env: &mut JNIEnv<'_>,
    text: &JObject<'_>,
    state: &JsonValue,
    index: usize,
    header: bool,
    scale: f32,
    listener: &GlobalRef,
) -> Result<()> {
    let row = &state["items"][index];
    let dp = |n: f32| (n * scale).round() as i32;
    let label = if header {
        row["group"].as_str().unwrap_or_default()
    } else {
        row["label"].as_str().unwrap_or_default()
    };
    let title = env.new_string(label)?;
    env.call_method(
        text,
        "setText",
        "(Ljava/lang/CharSequence;)V",
        &[Object(&title)],
    )?;
    env.call_method(
        text,
        "setTextSize",
        "(F)V",
        &[Float(if header { 13. } else { 16. })],
    )?;
    env.call_method(
        text,
        "setTextColor",
        "(I)V",
        &[Int(argb(if !header && row["destructive"] == true {
            &state["danger"]
        } else {
            &state["foreground"]
        }))],
    )?;
    env.call_method(text, "setGravity", "(I)V", &[Int(0x800013)])?;
    env.call_method(
        text,
        "setPadding",
        "(IIII)V",
        &[Int(dp(16.)), Int(dp(8.)), Int(dp(16.)), Int(dp(8.))],
    )?;
    env.call_method(
        text,
        "setMinHeight",
        "(I)V",
        &[Int(dp(if header { 36. } else { 48. }))],
    )?;
    if !header {
        dot(env, text, &row["swatch"], scale)?;
        let selected = state["actionsOnly"] != true && row["id"] == state["value"];
        env.call_method(text, "setSelected", "(Z)V", &[Bool(selected.into())])?;
        if let Some(checked) = row["checked"].as_bool() {
            // 使用系统指示器，CheckedTextView 保留整行点击、右侧标记和无障碍状态。
            let context = env
                .call_method(text, "getContext", "()Landroid/content/Context;", &[])?
                .l()?;
            let control = env.new_object(
                if row["radio"] == true {
                    "android/widget/RadioButton"
                } else {
                    "android/widget/CheckBox"
                },
                "(Landroid/content/Context;)V",
                &[Object(&context)],
            )?;
            let indicator = env
                .call_method(
                    control,
                    "getButtonDrawable",
                    "()Landroid/graphics/drawable/Drawable;",
                    &[],
                )?
                .l()?;
            let tint = env
                .call_static_method(
                    "android/content/res/ColorStateList",
                    "valueOf",
                    "(I)Landroid/content/res/ColorStateList;",
                    &[Int(argb(&state["color"]))],
                )?
                .l()?;
            env.call_method(
                text,
                "setCheckMarkDrawable",
                "(Landroid/graphics/drawable/Drawable;)V",
                &[Object(&indicator)],
            )?;
            env.call_method(
                text,
                "setCheckMarkTintList",
                "(Landroid/content/res/ColorStateList;)V",
                &[Object(&tint)],
            )?;
            env.call_method(text, "setChecked", "(Z)V", &[Bool(checked.into())])?;
        }
        let primary = argb(&state["color"]) & 0xffffff;
        ripple(
            env,
            text,
            if selected { 0x30000000 | primary } else { 0 },
            0x38000000 | (argb(&state["foreground"]) & 0xffffff),
            0.,
        )?;
    }
    if header || row["disabled"] == true {
        env.call_method(text, "setEnabled", "(Z)V", &[Bool(0)])?;
        env.call_method(
            text,
            "setAlpha",
            "(F)V",
            &[Float(if header { 0.7 } else { 0.4 })],
        )?;
    } else {
        env.call_method(text, "setId", "(I)V", &[Int(index as i32 + 1)])?;
        env.call_method(
            text,
            "setOnClickListener",
            "(Landroid/view/View$OnClickListener;)V",
            &[Object(listener.as_obj())],
        )?;
        env.call_method(text, "setFocusable", "(Z)V", &[Bool(1)])?;
    }
    Ok(())
}

// Dropdown、行菜单和 Dialog 共用原生滚动容器。单选用背景与 selected 语义，
// 不使用 PopupMenu 的 checkable（它会给每项添加复选框）。
fn show(
    env: &mut JNIEnv<'_>,
    anchor: &JObject<'_>,
    state: &JsonValue,
    listener: &GlobalRef,
) -> Result<GlobalRef> {
    let context = env
        .call_method(anchor, "getContext", "()Landroid/content/Context;", &[])?
        .l()?;
    let scale = density(env, anchor)?;
    let dp = |n: f32| (n * scale).round() as i32;
    let dialog = state["mode"] == "Dialog";
    let centered = state["mode"] == "Context";
    let scroll = env.new_object(
        "android/widget/ScrollView",
        "(Landroid/content/Context;)V",
        &[Object(&context)],
    )?;
    let list = env.new_object(
        "android/widget/LinearLayout",
        "(Landroid/content/Context;)V",
        &[Object(&context)],
    )?;
    env.call_method(&list, "setOrientation", "(I)V", &[Int(1)])?;
    env.call_method(
        &scroll,
        "addView",
        "(Landroid/view/View;II)V",
        &[Object(&list), Int(-1), Int(-2)],
    )?;
    let rows = state["items"].as_array().unwrap();
    let mut group = "";
    let mut selected_child = None;
    let mut child_index = 0;
    for (index, row) in rows.iter().enumerate() {
        let next = row["group"].as_str().unwrap_or_default();
        let heading = next != group && !next.is_empty();
        group = next;
        for header in [true, false] {
            if header && !heading {
                continue;
            }
            if !header && state["actionsOnly"] != true && row["id"] == state["value"] {
                selected_child = Some(child_index);
            }
            child_index += 1;
            env.with_local_frame(24, |env| {
                let text = env.new_object(
                    if !header && row["checked"].is_boolean() {
                        "android/widget/CheckedTextView"
                    } else {
                        "android/widget/TextView"
                    },
                    "(Landroid/content/Context;)V",
                    &[Object(&context)],
                )?;
                style_option(env, &text, state, index, header, scale, listener)?;
                env.call_method(
                    &list,
                    "addView",
                    "(Landroid/view/View;II)V",
                    &[Object(&text), Int(-1), Int(-2)],
                )?;
                Ok::<(), nsh::jni::errors::Error>(())
            })?;
        }
    }
    if dialog {
        let builder = env.new_object(
            "android/app/AlertDialog$Builder",
            "(Landroid/content/Context;)V",
            &[Object(&context)],
        )?;
        let prompt = state["prompt"].as_str().unwrap_or_default();
        let titled = state["dialogTitle"] != false && !prompt.trim().is_empty();
        if titled {
            let title = env.new_string(prompt)?;
            env.call_method(
                &builder,
                "setTitle",
                "(Ljava/lang/CharSequence;)Landroid/app/AlertDialog$Builder;",
                &[Object(&title)],
            )?;
        }
        // 留白放在选项外，首项的选中背景和水波纹也与标题保持距离。
        env.call_method(
            &list,
            "setPadding",
            "(IIII)V",
            &[
                Int(0),
                Int(dp(if titled { 12. } else { 8. })),
                Int(0),
                Int(dp(8.)),
            ],
        )?;
        env.call_method(
            &builder,
            "setView",
            "(Landroid/view/View;)Landroid/app/AlertDialog$Builder;",
            &[Object(&scroll)],
        )?;
        env.call_method(
            &scroll,
            "setBackgroundColor",
            "(I)V",
            &[Int(argb(&state["background"]))],
        )?;
        let popup = env
            .call_method(builder, "create", "()Landroid/app/AlertDialog;", &[])?
            .l()?;
        env.call_method(
            &popup,
            "setOnDismissListener",
            "(Landroid/content/DialogInterface$OnDismissListener;)V",
            &[Object(listener.as_obj())],
        )?;
        env.call_method(&popup, "show", "()V", &[])?;
        return env.new_global_ref(popup);
    }
    let popup = env.new_object(
        "android/widget/PopupWindow",
        "(Landroid/content/Context;)V",
        &[Object(&context)],
    )?;
    // 清除系统 PopupWindow 的矩形背景，阴影只跟随内容的圆角轮廓。
    env.call_method(
        &popup,
        "setBackgroundDrawable",
        "(Landroid/graphics/drawable/Drawable;)V",
        &[Object(&JObject::null())],
    )?;
    let background = rounded(env, argb(&state["background"]), 18. * scale)?;
    env.call_method(
        &scroll,
        "setBackground",
        "(Landroid/graphics/drawable/Drawable;)V",
        &[Object(&background)],
    )?;
    env.call_method(&scroll, "setClipToOutline", "(Z)V", &[Bool(1)])?;
    env.call_method(
        &popup,
        "setContentView",
        "(Landroid/view/View;)V",
        &[Object(&scroll)],
    )?;
    env.call_method(&popup, "setElevation", "(F)V", &[Float(10. * scale)])?;
    for name in ["setOutsideTouchable", "setFocusable", "setClippingEnabled"] {
        env.call_method(&popup, name, "(Z)V", &[Bool(1)])?;
    }
    let root = env
        .call_method(anchor, "getRootView", "()Landroid/view/View;", &[])?
        .l()?;
    let available = env.call_method(root, "getWidth", "()I", &[])?.i()?;
    let width = dp(state["width"].as_f64().unwrap_or(208.) as f32)
        .max(dp(80.))
        .min((available - dp(24.)).max(1));
    let height = env
        .call_method(
            &popup,
            "getMaxAvailableHeight",
            "(Landroid/view/View;)I",
            &[Object(anchor)],
        )?
        .i()?;
    env.call_method(
        &scroll,
        "measure",
        "(II)V",
        &[
            Int(width | 0x40000000),
            Int(height.clamp(1, dp(480.)) | i32::MIN),
        ],
    )?;
    let measured = env
        .call_method(&scroll, "getMeasuredHeight", "()I", &[])?
        .i()?;
    // 首次显示时让被裁掉的选中行进入视口。使用实测位置，包含组名和换行高度。
    if let Some(index) = selected_child {
        env.call_method(
            &scroll,
            "layout",
            "(IIII)V",
            &[Int(0), Int(0), Int(width), Int(measured)],
        )?;
        let item = env
            .call_method(&list, "getChildAt", "(I)Landroid/view/View;", &[Int(index)])?
            .l()?;
        let bottom = env.call_method(&item, "getBottom", "()I", &[])?.i()?;
        if bottom > measured {
            let top = env.call_method(&item, "getTop", "()I", &[])?.i()?;
            env.call_method(
                &scroll,
                "scrollTo",
                "(II)V",
                &[Int(0), Int((top + bottom - measured) / 2)],
            )?;
        }
    }
    env.call_method(&popup, "setWidth", "(I)V", &[Int(width)])?;
    env.call_method(&popup, "setHeight", "(I)V", &[Int(measured)])?;
    env.call_method(
        &popup,
        "setOnDismissListener",
        "(Landroid/widget/PopupWindow$OnDismissListener;)V",
        &[Object(listener.as_obj())],
    )?;
    // 行菜单相对整行居中，选择器按自身锚点对齐。PopupWindow 在底部空间不足时向上展开。
    let anchor_width = env.call_method(anchor, "getWidth", "()I", &[])?.i()?;
    let inset = dp(state["edgeOffset"].as_f64().unwrap_or_default() as f32).min(anchor_width);
    let rtl = env
        .call_method(anchor, "getLayoutDirection", "()I", &[])?
        .i()?
        == 1;
    let offset = if centered || state["align"] == "center" {
        (anchor_width - width) / 2
    } else if (state["align"] == "start") != rtl {
        inset
    } else {
        anchor_width - width - inset
    };
    if centered {
        env.call_method(anchor, "performHapticFeedback", "(I)Z", &[Int(0)])?;
    }
    env.call_method(
        &popup,
        "showAsDropDown",
        "(Landroid/view/View;III)V",
        &[Object(anchor), Int(offset), Int(0), Int(3)],
    )?;
    env.new_global_ref(popup)
}
impl Anchor {
    fn dismiss(&mut self, env: &mut JNIEnv<'_>) -> Result<()> {
        let popup = self.popup.lock().unwrap().take();
        if let Some(popup) = popup {
            self.ctx.emit("open", false.into());
            env.call_method(popup, "dismiss", "()V", &[])?;
        }
        self.listeners.clear();
        Ok(())
    }
    fn apply(&mut self, env: &mut JNIEnv<'_>, state: JsonValue) -> Result<()> {
        self.dismiss(env)?;
        let title = env.new_string(state["title"].as_str().unwrap_or_default())?;
        self.popup = Default::default();

        env.call_method(
            &self.button,
            "setEnabled",
            "(Z)V",
            &[JValue::Bool((state["disabled"] != true).into())],
        )?;
        env.call_method(
            &self.button,
            "setContentDescription",
            "(Ljava/lang/CharSequence;)V",
            &[JValue::Object(&title)],
        )?;
        // 与列表配件共用透明的原生点击/长按锚点，外观交给主题化触发器。
        env.call_method(&self.button, "setBackgroundColor", "(I)V", &[Int(0)])?;
        let dialog = state["mode"] == "Dialog";
        let ctx = self.ctx.clone();
        let items = state["items"].clone();
        let current = self.popup.clone();
        let dismiss = if dialog {
            "android.content.DialogInterface$OnDismissListener"
        } else {
            "android.widget.PopupWindow$OnDismissListener"
        };
        let handle = proxy::implement(
            env,
            &["android.view.View$OnClickListener", dismiss],
            move |env, method, args| {
                let popup = current.lock().unwrap().take();
                let Some(popup) = popup else { return Ok(None) };
                ctx.emit("open", false.into());
                if method == "onClick" {
                    let obj = env.get_object_array_element(args, 0)?;
                    let index = env.call_method(obj, "getId", "()I", &[])?.i()? - 1;
                    env.call_method(popup, "dismiss", "()V", &[])?;
                    if let Some(row) = items.get(index as usize)
                        && row["disabled"] != true
                    {
                        ctx.emit("change", row["id"].clone());
                    }
                }
                Ok(None)
            },
        )?;
        let listener = env.new_global_ref(handle.as_obj())?;
        let current = self.popup.clone();
        let ctx = self.ctx.clone();
        let click = proxy::implement(
            env,
            &[
                "android.view.View$OnClickListener",
                "android.view.View$OnLongClickListener",
            ],
            move |env, method, args| {
                if matches!(method, "onClick" | "onLongClick") && current.lock().unwrap().is_none()
                {
                    let anchor = env.get_object_array_element(args, 0)?;
                    if env
                        .call_method(&anchor, "isAttachedToWindow", "()Z", &[])?
                        .z()?
                        && env.call_method(&anchor, "isEnabled", "()Z", &[])?.z()?
                    {
                        if state["mode"] == "CustomSheet" {
                            ctx.emit("tap", JsonValue::Null);
                        } else {
                            let popup = show(env, &anchor, &state, &listener)?;
                            *current.lock().unwrap() = Some(popup);
                            if method == "onClick" {
                                ctx.emit("tap", JsonValue::Null);
                            }
                            ctx.emit("open", true.into());
                        }
                    }
                }
                // Android 14 起还会询问是否采用默认长按触感，两个方法都要求返回 Boolean。
                if matches!(
                    method,
                    "onLongClick" | "onLongClickUseDefaultHapticFeedback"
                ) {
                    let yes = env
                        .get_static_field("java/lang/Boolean", "TRUE", "Ljava/lang/Boolean;")?
                        .l()?;
                    return Ok(Some(env.new_global_ref(yes)?));
                }
                Ok(None)
            },
        )?;
        env.call_method(
            &self.button,
            "setOnClickListener",
            "(Landroid/view/View$OnClickListener;)V",
            &[JValue::Object(click.as_obj())],
        )?;
        env.call_method(
            &self.button,
            "setOnLongClickListener",
            "(Landroid/view/View$OnLongClickListener;)V",
            &[JValue::Object(click.as_obj())],
        )?;
        self.listeners = vec![click, handle];
        Ok(())
    }
}
impl NativeComponent for Anchor {
    fn view(&self) -> &GlobalRef {
        &self.button
    }
    fn set_prop(&mut self, env: &mut JNIEnv<'_>, name: &str, value: Option<&JsonValue>) {
        if name == "state"
            && let Some(state) = value
            && self.apply(env, state.clone()).is_err()
        {
            let _ = env.exception_clear();
            eprintln!("无法更新 Android 选择器")
        }
    }
    fn command(&mut self, env: &mut JNIEnv<'_>, name: &str, _: &JsonValue) {
        if name == "open"
            && env
                .call_method(&self.button, "performClick", "()Z", &[])
                .is_err()
        {
            let _ = env.exception_clear();
            eprintln!("无法打开 Android 选择器");
        }
    }
    fn destroy(&mut self, env: &mut JNIEnv<'_>) {
        if self.dismiss(env).is_err() {
            let _ = env.exception_clear();
        }
    }
}
pub(crate) fn register_android(c: &Components) {
    c.register(
        "nsh-components/select",
        Rc::new(|ctx| {
            let button = ctx
                .with_env(|env| -> Result<_> {
                    let button = env.new_object(
                        "android/widget/Button",
                        "(Landroid/content/Context;)V",
                        &[JValue::Object(ctx.android_context().as_obj())],
                    )?;
                    env.call_method(&button, "setAllCaps", "(Z)V", &[JValue::Bool(0)])?;
                    env.new_global_ref(button)
                })
                .expect("Android 选择器");
            Box::new(Anchor {
                button,
                ctx,
                popup: Default::default(),
                listeners: Vec::new(),
            })
        }),
    )
}
