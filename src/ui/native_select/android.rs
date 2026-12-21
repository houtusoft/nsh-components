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

fn show(
    env: &mut JNIEnv<'_>,
    anchor: &JObject<'_>,
    state: &JsonValue,
    listener: &GlobalRef,
) -> Result<GlobalRef> {
    let context = env
        .call_method(anchor, "getContext", "()Landroid/content/Context;", &[])?
        .l()?;
    let rows = state["items"].as_array().unwrap();
    let dialog = state["mode"] == "Dialog";
    let popup = if dialog {
        let builder = env.new_object(
            "android/app/AlertDialog$Builder",
            "(Landroid/content/Context;)V",
            &[JValue::Object(&context)],
        )?;
        let prompt = env.new_string(state["prompt"].as_str().unwrap_or_default())?;
        env.call_method(
            &builder,
            "setTitle",
            "(Ljava/lang/CharSequence;)Landroid/app/AlertDialog$Builder;",
            &[JValue::Object(&prompt)],
        )?;
        let labels =
            env.new_object_array(rows.len() as i32, "java/lang/CharSequence", JObject::null())?;
        let mut selected = -1;
        for (i, row) in rows.iter().enumerate() {
            if state["value"] == row["id"] {
                selected = i as i32
            }
            let label = env.auto_local(env.new_string(label(row))?);
            env.set_object_array_element(&labels, i as i32, &label)?;
        }
        env.call_method(&builder,"setSingleChoiceItems","([Ljava/lang/CharSequence;ILandroid/content/DialogInterface$OnClickListener;)Landroid/app/AlertDialog$Builder;",&[JValue::Object(&labels),JValue::Int(selected),JValue::Object(listener.as_obj())])?;
        env.call_method(builder, "create", "()Landroid/app/AlertDialog;", &[])?
            .l()?
    } else {
        let popup = env.new_object(
            "android/widget/PopupMenu",
            "(Landroid/content/Context;Landroid/view/View;)V",
            &[JValue::Object(&context), JValue::Object(anchor)],
        )?;
        let menu = env
            .call_method(&popup, "getMenu", "()Landroid/view/Menu;", &[])?
            .l()?;
        for (i, row) in rows.iter().enumerate() {
            let label = env.auto_local(env.new_string(label(row))?);
            let item = env
                .call_method(
                    &menu,
                    "add",
                    "(IIILjava/lang/CharSequence;)Landroid/view/MenuItem;",
                    &[
                        JValue::Int(0),
                        JValue::Int(i as i32 + 1),
                        JValue::Int(i as i32),
                        JValue::Object(&label),
                    ],
                )?
                .l()?;
            let item = env.auto_local(item);
            for (name, flag) in [
                ("setEnabled", row["disabled"] != true),
                ("setCheckable", state["actionsOnly"] != true),
                ("setChecked", row["id"] == state["value"]),
            ] {
                let ret = env
                    .call_method(
                        &item,
                        name,
                        "(Z)Landroid/view/MenuItem;",
                        &[JValue::Bool(flag.into())],
                    )?
                    .l()?;
                env.delete_local_ref(ret)?;
            }
        }
        env.call_method(
            &popup,
            "setOnMenuItemClickListener",
            "(Landroid/widget/PopupMenu$OnMenuItemClickListener;)V",
            &[JValue::Object(listener.as_obj())],
        )?;
        popup
    };
    let dismiss = if dialog {
        "android/content/DialogInterface$OnDismissListener"
    } else {
        "android/widget/PopupMenu$OnDismissListener"
    };
    env.call_method(
        &popup,
        "setOnDismissListener",
        format!("(L{dismiss};)V"),
        &[JValue::Object(listener.as_obj())],
    )?;
    env.call_method(&popup, "show", "()V", &[])?;
    env.new_global_ref(popup)
}
fn label(row: &JsonValue) -> String {
    let name = row["label"].as_str().unwrap_or_default();
    match row["group"].as_str() {
        Some(g) if !g.is_empty() => format!("{g} · {name}"),
        _ => name.to_owned(),
    }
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
    fn apply(&mut self, env: &mut JNIEnv<'_>, mut state: JsonValue) -> Result<()> {
        self.dismiss(env)?;
        let title = env.new_string(state["title"].as_str().unwrap_or_default())?;
        let system = state["system"] == true;
        env.call_method(
            &self.button,
            "setEnabled",
            "(Z)V",
            &[JValue::Bool((state["disabled"] != true).into())],
        )?;
        env.call_method(
            &self.button,
            if system {
                "setText"
            } else {
                "setContentDescription"
            },
            "(Ljava/lang/CharSequence;)V",
            &[JValue::Object(&title)],
        )?;
        if system {
            let color = (state["color"].as_u64().unwrap_or_default() as u32).rotate_right(8) as i32;
            env.call_method(&self.button, "setTextColor", "(I)V", &[JValue::Int(color)])?;
        } else {
            env.call_method(
                &self.button,
                "setBackgroundColor",
                "(I)V",
                &[JValue::Int(0)],
            )?;
        }
        let dialog = state["mode"] == "Dialog";
        if dialog && let Some(rows) = state["items"].as_array_mut() {
            rows.retain(|i| i["disabled"] != true)
        }
        let ctx = self.ctx.clone();
        let items = state["items"].clone();
        let current = self.popup.clone();
        let interfaces = if dialog {
            [
                "android.content.DialogInterface$OnClickListener",
                "android.content.DialogInterface$OnDismissListener",
            ]
        } else {
            [
                "android.widget.PopupMenu$OnMenuItemClickListener",
                "android.widget.PopupMenu$OnDismissListener",
            ]
        };
        let handle = proxy::implement(env, &interfaces, move |env, method, args| {
            let index = match method {
                "onDismiss" => {
                    // Android 也会在点外部或按返回键时通知，忽略上次弹层迟到的回调。
                    let closed = env.get_object_array_element(args, 0)?;
                    let mut active = current.lock().unwrap();
                    if let Some(popup) = active.as_ref()
                        && env.is_same_object(popup.as_obj(), &closed)?
                    {
                        active.take();
                        drop(active);
                        ctx.emit("open", false.into());
                    }
                    return Ok(None);
                }
                "onClick" => {
                    let obj = env.get_object_array_element(args, 0)?;
                    env.call_method(obj, "dismiss", "()V", &[])?;
                    let which = env.get_object_array_element(args, 1)?;
                    env.call_method(which, "intValue", "()I", &[])?.i()?
                }
                "onMenuItemClick" => {
                    let item = env.get_object_array_element(args, 0)?;
                    env.call_method(item, "getItemId", "()I", &[])?.i()? - 1
                }
                _ => return Ok(None),
            };
            if let Some(row) = items.get(index as usize) {
                ctx.emit("change", row["id"].clone())
            }
            if dialog {
                return Ok(None);
            }
            let yes = env
                .get_static_field("java/lang/Boolean", "TRUE", "Ljava/lang/Boolean;")?
                .l()?;
            Ok(Some(env.new_global_ref(yes)?))
        })?;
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
                        let popup = show(env, &anchor, &state, &listener)?;
                        *current.lock().unwrap() = Some(popup);
                        if method == "onClick" {
                            ctx.emit("tap", JsonValue::Null);
                        }
                        ctx.emit("open", true.into());
                    }
                }
                if method == "onLongClick" {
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
