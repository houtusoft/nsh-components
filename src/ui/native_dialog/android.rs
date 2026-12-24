//! 保留 AlertDialog 的窗口与取消机制。操作菜单把所有动作放在同一个可滚动区域。
use crate::{
    theme::theme,
    ui::android_drawable::{density, ripple, rounded},
};
use nsh::{
    jni::{
        JNIEnv,
        errors::{Error, Result},
        objects::{
            GlobalRef, JObject,
            JValueGen::{Bool, Float, Int, Object},
        },
    },
    proxy,
};
use nsh_base::{AlertDialogOptions, AlertDialogPresentation, AlertDialogResult, AlertDialogRole};
use nsh_core::element::{color, run_on_main_thread};
use std::sync::Mutex;
use tokio::sync::oneshot;

struct Palette {
    surface: i32,
    text: i32,
    muted: i32,
    primary: i32,
    danger: i32,
}

struct Shown {
    dialog: GlobalRef,
    _events: proxy::Proxy,
}

impl Drop for Shown {
    fn drop(&mut self) {
        // Dialog.dismiss 可从任意线程调用。等待任务随页面卸载时也要关闭窗口。
        let _ = nsh::with_env(|env| {
            env.call_method(&self.dialog, "dismiss", "()V", &[])
                .map(|_| ())
        });
    }
}

pub(super) async fn show(
    options: AlertDialogOptions,
) -> std::result::Result<AlertDialogResult, String> {
    let argb = |v| nsh_core::Color::from(color(v)).0.rotate_right(8) as i32;
    let t = theme();
    let palette = Palette {
        surface: argb(t.card),
        text: argb(t.card_foreground),
        muted: argb(t.muted_foreground),
        primary: argb(t.primary),
        danger: argb(t.destructive),
    };
    let (tx, rx) = oneshot::channel();
    let config = options.clone();
    let shown =
        run_on_main_thread(move || nsh::with_env(|env| present(env, config, palette, tx))).await;
    let Ok(Ok(_shown)) = shown else {
        return options.show().await;
    };
    let mut result = AlertDialogResult::default();
    result.action = rx
        .await
        .map_err(|_| "原生弹窗已关闭".to_string())?
        .and_then(|i| options.actions.get(i).map(|a| a.id.clone()));
    Ok(result)
}

fn present(
    env: &mut JNIEnv<'_>,
    options: AlertDialogOptions,
    palette: Palette,
    tx: oneshot::Sender<Option<usize>>,
) -> Result<Shown> {
    let context = nsh::presenting_activity(env)?.ok_or(Error::NullPtr("Activity"))?;
    let sheet = options.presentation == AlertDialogPresentation::ActionSheet;
    let builder = env.new_object(
        "android/app/AlertDialog$Builder",
        "(Landroid/content/Context;)V",
        &[Object(&context)],
    )?;
    let dialog = env
        .call_method(builder, "create", "()Landroid/app/AlertDialog;", &[])?
        .l()?;
    let window = env
        .call_method(&dialog, "getWindow", "()Landroid/view/Window;", &[])?
        .l()?;
    let panel = env.new_object(
        "android/widget/LinearLayout",
        "(Landroid/content/Context;)V",
        &[Object(&context)],
    )?;
    let scale = density(env, &panel)?;
    let dp = |n: f32| Int((n * scale).round() as i32);
    env.call_method(&panel, "setOrientation", "(I)V", &[Int(1)])?;
    env.call_method(
        &panel,
        "setPadding",
        "(IIII)V",
        &[dp(16.), dp(20.), dp(16.), dp(12.)],
    )?;
    let background = rounded(env, palette.surface, 26. * scale)?;
    env.call_method(
        &window,
        "setBackgroundDrawable",
        "(Landroid/graphics/drawable/Drawable;)V",
        &[Object(&background)],
    )?;
    let dismiss = env.new_global_ref(&dialog)?;
    let tx = Mutex::new(Some(tx));
    let events = proxy::implement(
        env,
        &[
            "android.view.View$OnClickListener",
            "android.content.DialogInterface$OnDismissListener",
        ],
        move |env, method, args| {
            let index = if method == "onClick" {
                let view = env.get_object_array_element(args, 0)?;
                Some((env.call_method(view, "getId", "()I", &[])?.i()? - 1) as usize)
            } else {
                None
            };
            let sender = tx.lock().unwrap().take();
            if let Some(sender) = sender {
                if index.is_some() {
                    env.call_method(&dismiss, "dismiss", "()V", &[])?;
                }
                let _ = sender.send(index);
            }
            Ok(None)
        },
    )?;
    for (item, size, tint) in [
        (options.title, 21., palette.text),
        (options.description, 15., palette.muted),
    ] {
        let Some(label) = item else { continue };
        let text = env.new_object(
            "android/widget/TextView",
            "(Landroid/content/Context;)V",
            &[Object(&context)],
        )?;
        let title = env.new_string(label.as_str())?;
        env.call_method(
            &text,
            "setText",
            "(Ljava/lang/CharSequence;)V",
            &[Object(&title)],
        )?;
        env.call_method(&text, "setTextSize", "(F)V", &[Float(size)])?;
        env.call_method(&text, "setTextColor", "(I)V", &[Int(tint)])?;
        env.call_method(
            &text,
            "setGravity",
            "(I)V",
            &[Int(if sheet { 17 } else { 0x800013 })],
        )?;
        env.call_method(
            &text,
            "setPadding",
            "(IIII)V",
            &[dp(8.), Int(0), dp(8.), dp(12.)],
        )?;
        add(env, &panel, &text, -1)?;
    }
    let actions = env.new_object(
        "android/widget/LinearLayout",
        "(Landroid/content/Context;)V",
        &[Object(&context)],
    )?;
    env.call_method(&actions, "setGravity", "(I)V", &[Int(0x800005)])?;
    let mut order: Vec<_> = options.actions.iter().enumerate().collect();
    if sheet {
        order.sort_by_key(|(_, action)| action.role == AlertDialogRole::Cancel);
    }
    let mut vertical = sheet || order.len() > 3;
    let mut width = 0;
    for (index, action) in order {
        let cancel = action.role == AlertDialogRole::Cancel;
        let tint = match action.role {
            AlertDialogRole::Destructive => palette.danger,
            AlertDialogRole::Default if sheet => palette.text,
            _ => palette.primary,
        };
        env.with_local_frame(32, |env| {
            let button = env.new_object(
                "android/widget/Button",
                "(Landroid/content/Context;)V",
                &[Object(&context)],
            )?;
            let title = env.new_string(action.label.as_str())?;
            env.call_method(&button, "setId", "(I)V", &[Int(index as i32 + 1)])?;
            env.call_method(&button, "setAllCaps", "(Z)V", &[Bool(0)])?;
            env.call_method(
                &button,
                "setText",
                "(Ljava/lang/CharSequence;)V",
                &[Object(&title)],
            )?;
            env.call_method(&button, "setTextColor", "(I)V", &[Int(tint)])?;
            env.call_method(
                &button,
                "setTextSize",
                "(F)V",
                &[Float(if sheet { 17. } else { 15. })],
            )?;
            env.call_method(
                &button,
                "setMinHeight",
                "(I)V",
                &[dp(if sheet { 52. } else { 48. })],
            )?;
            env.call_method(&button, "setMinWidth", "(I)V", &[dp(64.)])?;
            env.call_method(
                &button,
                "setStateListAnimator",
                "(Landroid/animation/StateListAnimator;)V",
                &[Object(&JObject::null())],
            )?;
            env.call_method(&button, "setElevation", "(F)V", &[Float(0.)])?;
            env.call_method(
                &button,
                "setBackgroundTintList",
                "(Landroid/content/res/ColorStateList;)V",
                &[Object(&JObject::null())],
            )?;
            let fill = if sheet && cancel {
                0x10000000 | (palette.text & 0xffffff)
            } else {
                0
            };
            ripple(
                env,
                &button,
                fill,
                0x36000000 | (tint & 0xffffff),
                24. * scale,
            )?;
            env.call_method(
                &button,
                "setPadding",
                "(IIII)V",
                &[dp(14.), dp(6.), dp(14.), dp(6.)],
            )?;
            env.call_method(
                &button,
                "setOnClickListener",
                "(Landroid/view/View$OnClickListener;)V",
                &[Object(events.as_obj())],
            )?;
            env.call_method(&button, "measure", "(II)V", &[Int(0), Int(0)])?;
            width += env
                .call_method(&button, "getMeasuredWidth", "()I", &[])?
                .i()?;
            add(env, &actions, &button, -2)
        })?;
    }
    let decor = env
        .call_method(&window, "getDecorView", "()Landroid/view/View;", &[])?
        .l()?;
    let root = env
        .call_method(&context, "getWindow", "()Landroid/view/Window;", &[])?
        .l()?;
    let host = env
        .call_method(root, "getDecorView", "()Landroid/view/View;", &[])?
        .l()?;
    let available = env.call_method(host, "getWidth", "()I", &[])?.i()?;
    let dialog_width = (available - (48. * scale) as i32)
        .min((400. * scale) as i32)
        .max(1);
    vertical |= width > dialog_width - (32. * scale) as i32;
    if vertical {
        env.call_method(&actions, "setOrientation", "(I)V", &[Int(1)])?;
        for i in 0..options.actions.len() {
            let child = env
                .call_method(
                    &actions,
                    "getChildAt",
                    "(I)Landroid/view/View;",
                    &[Int(i as i32)],
                )?
                .l()?;
            let params = env
                .call_method(
                    &child,
                    "getLayoutParams",
                    "()Landroid/view/ViewGroup$LayoutParams;",
                    &[],
                )?
                .l()?;
            env.set_field(&params, "width", "I", Int(-1))?;
            env.delete_local_ref(child)?;
            env.delete_local_ref(params)?;
        }
    }
    add(env, &panel, &actions, -1)?;
    let scroll = env.new_object(
        "android/widget/ScrollView",
        "(Landroid/content/Context;)V",
        &[Object(&context)],
    )?;
    add(env, &scroll, &panel, -1)?;
    env.call_method(
        &dialog,
        "setView",
        "(Landroid/view/View;)V",
        &[Object(&scroll)],
    )?;
    let outside = options.close_on_backdrop_press.unwrap_or(sheet);
    let back = options.close_on_escape.unwrap_or(sheet);
    env.call_method(
        &dialog,
        "setCancelable",
        "(Z)V",
        &[Bool((back || outside).into())],
    )?;
    env.call_method(
        &dialog,
        "setCanceledOnTouchOutside",
        "(Z)V",
        &[Bool(outside.into())],
    )?;
    env.call_method(
        &dialog,
        "setOnDismissListener",
        "(Landroid/content/DialogInterface$OnDismissListener;)V",
        &[Object(events.as_obj())],
    )?;
    env.call_method(&decor, "setClipToOutline", "(Z)V", &[Bool(1)])?;
    env.call_method(&window, "setLayout", "(II)V", &[Int(dialog_width), Int(-2)])?;
    let dialog = env.new_global_ref(dialog)?;
    env.call_method(&dialog, "show", "()V", &[])?;
    Ok(Shown {
        dialog,
        _events: events,
    })
}

fn add(env: &mut JNIEnv<'_>, parent: &JObject<'_>, view: &JObject<'_>, width: i32) -> Result<()> {
    env.call_method(
        parent,
        "addView",
        "(Landroid/view/View;II)V",
        &[Object(view), Int(width), Int(-2)],
    )?;
    Ok(())
}
