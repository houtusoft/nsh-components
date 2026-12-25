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
    env.call_method(
        &shape,
        "setBounds",
        "(IIII)V",
        &[Int(0), Int(0), Int(d), Int(d)],
    )?;
    env.call_method(&shape, "setStroke", "(II)V", &[Int(1), Int(0x55808080)])?;
    drawables(env, view, &shape, &JObject::null(), scale)
}

fn drawables(
    env: &mut JNIEnv<'_>,
    view: &JObject<'_>,
    start: &JObject<'_>,
    end: &JObject<'_>,
    scale: f32,
) -> Result<()> {
    env.call_method(
        view,
        "setCompoundDrawablesRelative",
        concat!(
            "(Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;",
            "Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;)V"
        ),
        &[
            Object(start),
            Object(&JObject::null()),
            Object(end),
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

// 菜单图标只取 SVG 的透明通道，和系统的模板图标一样跟随文字颜色。
fn menu_icon<'a>(env: &mut JNIEnv<'a>, svg: &str, size: i32, color: i32) -> Result<JObject<'a>> {
    let Ok(image) = nsh_core::svg::rasterize(svg.as_bytes(), size as u32) else {
        return Ok(JObject::null());
    };
    let pixels: Vec<_> = image
        .pixels
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| (i32::from(p[3]) << 24) | (color & 0xffffff))
        .collect();
    let data = env.new_int_array(pixels.len() as i32)?;
    env.set_int_array_region(&data, 0, &pixels)?;
    let config = env
        .get_static_field(
            "android/graphics/Bitmap$Config",
            "ARGB_8888",
            "Landroid/graphics/Bitmap$Config;",
        )?
        .l()?;
    let bitmap = env
        .call_static_method(
            "android/graphics/Bitmap",
            "createBitmap",
            "([IIILandroid/graphics/Bitmap$Config;)Landroid/graphics/Bitmap;",
            &[
                Object(&data),
                Int(image.width as i32),
                Int(image.height as i32),
                Object(&config),
            ],
        )?
        .l()?;
    let icon = env.new_object(
        "android/graphics/drawable/BitmapDrawable",
        "(Landroid/graphics/Bitmap;)V",
        &[Object(&bitmap)],
    )?;
    env.call_method(
        &icon,
        "setBounds",
        "(IIII)V",
        &[Int(0), Int(0), Int(size), Int(size)],
    )?;
    Ok(icon)
}

fn has_children(row: &JsonValue) -> bool {
    row["children"].as_array().is_some_and(|v| !v.is_empty())
}

fn style_option(
    env: &mut JNIEnv<'_>,
    text: &JObject<'_>,
    state: &JsonValue,
    index: usize,
    header: bool,
    scale: f32,
    listener: &JObject<'_>,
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
        if row["svg"].is_string() || has_children(row) {
            let color = env
                .call_method(text, "getCurrentTextColor", "()I", &[])?
                .i()?;
            let start = if let Some(svg) = row["svg"].as_str() {
                menu_icon(env, svg, dp(20.), color)?
            } else {
                JObject::null()
            };
            let end = if has_children(row) {
                use crate::ui::IconName;
                let rtl = env
                    .call_method(text, "getLayoutDirection", "()I", &[])?
                    .i()?
                    == 1;
                let icon = if rtl {
                    IconName::ChevronLeft
                } else {
                    IconName::ChevronRight
                };
                menu_icon(env, icon.markup(), dp(18.), color)?
            } else {
                JObject::null()
            };
            drawables(env, text, &start, &end, scale)?;
        } else {
            dot(env, text, &row["swatch"], scale)?;
        }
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
            &[Object(listener)],
        )?;
        env.call_method(text, "setFocusable", "(Z)V", &[Bool(1)])?;
    }
    Ok(())
}

fn fill(
    env: &mut JNIEnv<'_>,
    list: &JObject<'_>,
    state: &JsonValue,
    scale: f32,
    listener: &JObject<'_>,
) -> Result<Option<i32>> {
    let context = env
        .call_method(list, "getContext", "()Landroid/content/Context;", &[])?
        .l()?;
    let rows = state["items"].as_array().unwrap();
    let mut group = "";
    let mut selected_child = None;
    let mut child_index = 0;
    for (index, row) in rows.iter().enumerate() {
        if row["divider"] == true {
            env.with_local_frame(8, |env| {
                let divider = env.new_object(
                    "android/view/View",
                    "(Landroid/content/Context;)V",
                    &[Object(&context)],
                )?;
                env.call_method(
                    &divider,
                    "setBackgroundColor",
                    "(I)V",
                    &[Int(0x20000000 | (argb(&state["foreground"]) & 0xffffff))],
                )?;
                env.call_method(
                    list,
                    "addView",
                    "(Landroid/view/View;II)V",
                    &[Object(&divider), Int(-1), Int(1)],
                )?;
                Ok::<(), nsh::jni::errors::Error>(())
            })?;
            child_index += 1;
            group = "";
        }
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
                    list,
                    "addView",
                    "(Landroid/view/View;II)V",
                    &[Object(&text), Int(-1), Int(-2)],
                )?;
                Ok::<(), nsh::jni::errors::Error>(())
            })?;
        }
    }
    Ok(selected_child)
}

fn measure_popup(
    env: &mut JNIEnv<'_>,
    anchor: &JObject<'_>,
    popup: &JObject<'_>,
    scroll: &JObject<'_>,
    width: i32,
    scale: f32,
) -> Result<i32> {
    let height = env
        .call_method(
            popup,
            "getMaxAvailableHeight",
            "(Landroid/view/View;)I",
            &[Object(anchor)],
        )?
        .i()?;
    env.call_method(
        scroll,
        "measure",
        "(II)V",
        &[
            Int(width | 0x40000000),
            Int(height.clamp(1, (480. * scale).round() as i32) | i32::MIN),
        ],
    )?;
    env.call_method(scroll, "getMeasuredHeight", "()I", &[])?
        .i()
}

// Dropdown、行菜单和 Dialog 共用原生滚动容器。单选用背景与 selected 语义，
// 不使用 PopupMenu 的 checkable（它会给每项添加复选框）。
fn show(
    env: &mut JNIEnv<'_>,
    anchor: &JObject<'_>,
    state: &JsonValue,
    listener: &JObject<'_>,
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
    if state["items"]
        .as_array()
        .is_some_and(|rows| rows.iter().any(has_children))
    {
        // 层级菜单在同一个列表中替换内容，保留原有点击监听器。
        env.call_method(
            &list,
            "setTag",
            "(Ljava/lang/Object;)V",
            &[Object(listener)],
        )?;
    }
    let selected_child = fill(env, &list, state, scale, listener)?;
    if dialog {
        let builder = env.new_object(
            "android/app/AlertDialog$Builder",
            "(Landroid/content/Context;)V",
            &[Object(&context)],
        )?;
        let prompt = state["prompt"].as_str().unwrap_or_default();
        let titled = state["dialogTitle"] != false && !prompt.trim().is_empty();
        if titled {
            // Activity 的明暗模式可能与应用不同，标题和列表共用应用的前景与窗口底色。
            let title = env.new_object(
                "android/widget/TextView",
                "(Landroid/content/Context;)V",
                &[Object(&context)],
            )?;
            let label = env.new_string(prompt)?;
            env.call_method(
                &title,
                "setText",
                "(Ljava/lang/CharSequence;)V",
                &[Object(&label)],
            )?;
            env.call_method(&title, "setTextSize", "(F)V", &[Float(20.)])?;
            env.call_method(
                &title,
                "setTextColor",
                "(I)V",
                &[Int(argb(&state["foreground"]))],
            )?;
            env.call_method(
                &title,
                "setPadding",
                "(IIII)V",
                &[Int(dp(20.)), Int(dp(20.)), Int(dp(20.)), Int(0)],
            )?;
            env.call_method(
                &builder,
                "setCustomTitle",
                "(Landroid/view/View;)Landroid/app/AlertDialog$Builder;",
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
        let popup = env
            .call_method(builder, "create", "()Landroid/app/AlertDialog;", &[])?
            .l()?;
        env.call_method(
            &popup,
            "setOnDismissListener",
            "(Landroid/content/DialogInterface$OnDismissListener;)V",
            &[Object(listener)],
        )?;
        let window = env
            .call_method(&popup, "getWindow", "()Landroid/view/Window;", &[])?
            .l()?;
        let decor = env
            .call_method(&window, "getDecorView", "()Landroid/view/View;", &[])?
            .l()?;
        // 保留系统窗口的圆角与外边距，只替换底色。
        let surface = env
            .call_method(
                &decor,
                "getBackground",
                "()Landroid/graphics/drawable/Drawable;",
                &[],
            )?
            .l()?;
        if !surface.is_null() {
            let drawable = env
                .call_method(
                    &surface,
                    "mutate",
                    "()Landroid/graphics/drawable/Drawable;",
                    &[],
                )?
                .l()?;
            env.call_method(
                &drawable,
                "setTint",
                "(I)V",
                &[Int(argb(&state["background"]))],
            )?;
        }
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
    let measured = measure_popup(env, anchor, &popup, &scroll, width, scale)?;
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
        &[Object(listener)],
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
// 切层沿用同一个窗口。带锚点更新高度，向上展开时仍贴着触发器。
fn show_submenu(
    env: &mut JNIEnv<'_>,
    anchor: &JObject<'_>,
    popup: &JObject<'_>,
    obj: &JObject<'_>,
    state: &JsonValue,
) -> Result<()> {
    let list = env
        .call_method(obj, "getParent", "()Landroid/view/ViewParent;", &[])?
        .l()?;
    let listener = env
        .call_method(&list, "getTag", "()Ljava/lang/Object;", &[])?
        .l()?;
    let scale = density(env, &list)?;
    env.call_method(&list, "removeAllViews", "()V", &[])?;
    fill(env, &list, state, scale, &listener)?;
    let scroll = env
        .call_method(&list, "getParent", "()Landroid/view/ViewParent;", &[])?
        .l()?;
    env.call_method(&scroll, "scrollTo", "(II)V", &[Int(0), Int(0)])?;

    let width = env.call_method(popup, "getWidth", "()I", &[])?.i()?;
    let height = measure_popup(env, anchor, popup, &scroll, width, scale)?;
    env.call_method(
        popup,
        "update",
        "(Landroid/view/View;II)V",
        &[Object(anchor), Int(width), Int(height)],
    )?;
    Ok(())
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
        let button = self.button.clone();
        let state = Arc::new(state);
        let root = state.clone();
        let level = Mutex::new(None::<JsonValue>);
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
                let selected = if method == "onClick" {
                    let obj = env.get_object_array_element(args, 0)?;
                    let index = env.call_method(&obj, "getId", "()I", &[])?.i()? - 1;
                    let submenu = level.lock().unwrap();
                    let state = submenu.as_ref().unwrap_or(&root);
                    let Some(row) = state["items"].get(index as usize) else {
                        return Ok(None);
                    };
                    if row["disabled"] == true {
                        return Ok(None);
                    }
                    if has_children(row) {
                        let popup = current.lock().unwrap().clone();
                        let Some(popup) = popup else { return Ok(None) };
                        let mut children = row["children"].clone();
                        if let Some(first) = children.get_mut(0)
                            && first["group"].as_str().is_none_or(str::is_empty)
                        {
                            first["group"] = row["label"].clone();
                        }
                        let mut next = state.clone();
                        next["items"] = children;
                        drop(submenu);
                        show_submenu(env, button.as_obj(), popup.as_obj(), &obj, &next)?;
                        *level.lock().unwrap() = Some(next);
                        return Ok(None);
                    }
                    Some(row["id"].clone())
                } else {
                    None
                };
                *level.lock().unwrap() = None;
                let popup = current.lock().unwrap().take();
                let Some(popup) = popup else { return Ok(None) };
                ctx.emit("open", false.into());
                if let Some(id) = selected {
                    env.call_method(popup, "dismiss", "()V", &[])?;
                    ctx.emit("change", id);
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
                            let popup = show(env, &anchor, &state, listener.as_obj())?;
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
