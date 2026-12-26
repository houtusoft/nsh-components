//! Android 的提示可能挂在独立的 Dialog 窗口。只在卡片集合或挂载位置变化时查找目标。
use super::drag::Drag;
use crate::ui::android_drawable::density;
use nsh::{
    jni::{
        JNIEnv,
        errors::Result,
        objects::{GlobalRef, JObject, JObjectArray, JString, JValue},
    },
    proxy,
};
use nsh_core::prelude::*;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use tokio::sync::mpsc;

type Targets = HashMap<String, String>;
type Sender = mpsc::UnboundedSender<String>;

struct Card {
    view: GlobalRef,
    id: String,
    listener: proxy::Proxy,
    _finish: proxy::Proxy,
}

fn listen(env: &mut JNIEnv<'_>, view: &JObject<'_>, listener: &JObject<'_>) -> Result<()> {
    env.call_method(
        view,
        "setOnTouchListener",
        "(Landroid/view/View$OnTouchListener;)V",
        &[JValue::Object(listener)],
    )?;
    Ok(())
}

// 只平移内容。外层仍由 NSH 执行入场、堆叠与纵向退场。
fn content<'a>(env: &mut JNIEnv<'a>, card: &JObject<'_>) -> Result<JObject<'a>> {
    env.call_method(
        card,
        "getChildAt",
        "(I)Landroid/view/View;",
        &[JValue::Int(0)],
    )?
    .l()
}

fn translate(env: &mut JNIEnv<'_>, body: &JObject<'_>, x: f32) -> Result<()> {
    env.call_method(body, "setTranslationX", "(F)V", &[JValue::Float(x)])?;
    Ok(())
}

fn animator<'a>(env: &mut JNIEnv<'a>, body: &JObject<'_>) -> Result<JObject<'a>> {
    env.call_method(
        body,
        "animate",
        "()Landroid/view/ViewPropertyAnimator;",
        &[],
    )?
    .l()
}

fn settle(
    env: &mut JNIEnv<'_>,
    body: &JObject<'_>,
    end: f32,
    finish: Option<&JObject<'_>>,
) -> Result<()> {
    let anim = animator(env, body)?;
    env.call_method(
        &anim,
        "translationX",
        "(F)Landroid/view/ViewPropertyAnimator;",
        &[JValue::Float(end)],
    )?;
    env.call_method(
        &anim,
        "setDuration",
        "(J)Landroid/view/ViewPropertyAnimator;",
        &[JValue::Long(180)],
    )?;
    if let Some(callback) = finish {
        env.call_method(
            &anim,
            "withEndAction",
            "(Ljava/lang/Runnable;)Landroid/view/ViewPropertyAnimator;",
            &[JValue::Object(callback)],
        )?;
    }
    env.call_method(&anim, "start", "()V", &[])?;
    Ok(())
}

fn touch(
    env: &mut JNIEnv<'_>,
    args: &JObjectArray<'_>,
    state: &mut Option<Drag>,
    dp: f32,
    finish: &JObject<'_>,
) -> Result<bool> {
    const DOWN: i32 = 0;
    const UP: i32 = 1;
    const MOVE: i32 = 2;
    let card = env.get_object_array_element(args, 0)?;
    let event = env.get_object_array_element(args, 1)?;
    let action = env
        .call_method(&event, "getActionMasked", "()I", &[])?
        .i()?;
    let time = env.call_method(&event, "getEventTime", "()J", &[])?.j()?;
    if matches!(action, DOWN | MOVE) {
        let x = env.call_method(&event, "getRawX", "()F", &[])?.f()? / dp;
        let y = env.call_method(&event, "getRawY", "()F", &[])?.f()? / dp;
        if action == DOWN {
            *state = Some(Drag::begin(x, y, time));
        } else if let Some(drag) = state {
            let first = drag.offset == 0.;
            if let Some(offset) = drag.update(x, y, time) {
                let body = content(env, &card)?;
                if !body.is_null() {
                    if first {
                        // 回弹途中再次横拖时，停止上一次动画对位移的写入。
                        let anim = animator(env, &body)?;
                        env.call_method(anim, "cancel", "()V", &[])?;
                    }
                    translate(env, &body, offset * dp)?;
                }
            }
        }
        return Ok(false);
    }
    // 取消、多指触摸只回弹。松手后从最后一次实际显示的位置继续滑动。
    let Some(drag) = state.take().filter(|d| d.offset != 0.) else {
        return Ok(false);
    };
    let body = content(env, &card)?;
    if body.is_null() {
        return Ok(false);
    }
    let close = action == UP && drag.dismiss(time);
    let end = if close {
        let root = env
            .call_method(&card, "getRootView", "()Landroid/view/View;", &[])?
            .l()?;
        drag.offset.signum() * env.call_method(root, "getWidth", "()I", &[])?.i()? as f32
    } else {
        0.
    };
    settle(env, &body, end, close.then_some(finish))?;
    Ok(close)
}

impl Card {
    fn attach(
        env: &mut JNIEnv<'_>,
        view: GlobalRef,
        id: &str,
        dismiss: Sender,
        refresh: mpsc::UnboundedSender<()>,
    ) -> Result<Self> {
        let dp = density(env, view.as_obj())?;
        // 同一标识的提示在退场期间重新挂载，不能继承未结束的滑出动画。
        let body = content(env, view.as_obj())?;
        if !body.is_null() && env.call_method(&body, "getTranslationX", "()F", &[])?.f()? != 0. {
            let anim = animator(env, &body)?;
            env.call_method(anim, "cancel", "()V", &[])?;
            translate(env, &body, 0.)?;
        }
        let handled = env
            .get_static_field("java/lang/Boolean", "TRUE", "Ljava/lang/Boolean;")?
            .l()?;
        let handled = env.new_global_ref(handled)?;
        let state = Mutex::new(None::<Drag>);
        let key = id.to_owned();
        // 卡片完全离屏再交还给上游，以免纵向退场和横滑叠加。
        let finish = proxy::implement(env, &["java.lang.Runnable"], move |_, _, _| {
            let _ = dismiss.send(key.clone());
            Ok(None)
        })?;
        let callback = env.new_global_ref(finish.as_obj())?;
        let exiting = std::sync::atomic::AtomicBool::new(false);
        let listener = proxy::implement(
            env,
            &[
                "android.view.View$OnTouchListener",
                "android.view.View$OnAttachStateChangeListener",
            ],
            move |env, method, args| {
                match method {
                    "onViewDetachedFromWindow" => {
                        let _ = refresh.send(());
                        return Ok(None);
                    }
                    "onTouch" => {}
                    _ => return Ok(None),
                }
                // Box 的子按钮先收到点击。NSH 在窗口分发前独立跟踪纵向滑动与计时暂停。
                use std::sync::atomic::Ordering;
                if exiting.load(Ordering::Relaxed) {
                    return Ok(Some(handled.clone()));
                }
                match touch(env, args, &mut state.lock().unwrap(), dp, callback.as_obj()) {
                    Ok(true) => {
                        exiting.store(true, Ordering::Relaxed);
                    }
                    Ok(false) => {}
                    Err(error) => {
                        // 布尔型 Java 代理不能返回 null。
                        let _ = env.exception_clear();
                        eprintln!("Toast 横滑失败 {error}");
                    }
                }
                Ok(Some(handled.clone()))
            },
        )?;
        env.call_method(
            &view,
            "addOnAttachStateChangeListener",
            "(Landroid/view/View$OnAttachStateChangeListener;)V",
            &[JValue::Object(listener.as_obj())],
        )?;
        listen(env, view.as_obj(), listener.as_obj())?;
        Ok(Self {
            view,
            id: id.to_owned(),
            listener,
            _finish: finish,
        })
    }

    fn detach(&self, env: &mut JNIEnv<'_>) -> Result<()> {
        listen(env, self.view.as_obj(), &JObject::null())?;
        env.call_method(
            &self.view,
            "removeOnAttachStateChangeListener",
            "(Landroid/view/View$OnAttachStateChangeListener;)V",
            &[JValue::Object(self.listener.as_obj())],
        )?;
        Ok(())
    }
}

// NSH 0.11 将 test_id 保存在当前表面的无障碍索引中，包括模态窗口。
// 只读索引，按节点号通过公开接口取视图，不遍历 Activity 中其他窗口。
fn views(env: &mut JNIEnv<'_>, targets: &Targets) -> Result<Vec<(GlobalRef, String)>> {
    let mut found = Vec::new();
    if targets.is_empty() {
        return Ok(found);
    }
    let Some(root) = nsh::native_view(env, nsh_core::ROOT_ID)? else {
        return Ok(found);
    };
    let mounter = env
        .get_field(root, "mounter", "Lcom/longbridge/nsh/Mounter;")?
        .l()?;
    let index = env
        .get_field(mounter, "a11y", "Landroid/util/SparseArray;")?
        .l()?;
    let count = env.call_method(&index, "size", "()I", &[])?.i()?;
    for i in (0..count).rev() {
        let entry = env
            .call_method(
                &index,
                "valueAt",
                "(I)Ljava/lang/Object;",
                &[JValue::Int(i)],
            )?
            .l()?;
        let entry = env.auto_local(entry);
        let test = env.get_field(&entry, "testId", "Ljava/lang/String;")?.l()?;
        let test = env.auto_local(JString::from(test));
        if test.is_null() {
            continue;
        }
        let name: String = env.get_string(&test)?.into();
        if let Some(id) = targets.get(&name) {
            let node = env
                .call_method(&index, "keyAt", "(I)I", &[JValue::Int(i)])?
                .i()?;
            if let Some(view) = nsh::native_view(env, node as _)?
                && !env.call_method(&view, "isFocusable", "()Z", &[])?.z()?
                && env.is_instance_of(&view, "android/view/ViewGroup")?
            {
                found.push((view, id.clone()));
            }
        }
    }
    Ok(found)
}

pub(super) fn watch(targets: Memo<Targets>, dismiss: Sender) {
    let mounted = Arc::new(Mutex::new(Vec::<Card>::new()));
    let (refresh, mut events) = mpsc::unbounded_channel();
    let revision = signal(0u64);
    spawn(async move {
        while events.recv().await.is_some() {
            next_frame().await;
            // 同一个面板中的多条提示可能同时换窗口。
            while events.try_recv().is_ok() {}
            revision.update(|v| *v += 1);
        }
    });
    let active = mounted.clone();
    effect(move || {
        revision.get();
        let (targets, active, dismiss, refresh) = (
            targets.get(),
            active.clone(),
            dismiss.clone(),
            refresh.clone(),
        );
        drop(run_on_main_thread(move || {
            let result = nsh::with_env(|env| {
                let mut cards = active.lock().unwrap();
                let mut found = views(env, &targets)?;
                for i in (0..cards.len()).rev() {
                    let card = &cards[i];
                    if let Some(j) = found.iter().position(|(view, id)| {
                        id == &card.id && env.is_same_object(view, &card.view).unwrap_or(false)
                    }) {
                        found.swap_remove(j);
                    } else {
                        card.detach(env)?;
                        cards.swap_remove(i);
                    }
                }
                for (view, id) in found {
                    cards.push(Card::attach(
                        env,
                        view,
                        &id,
                        dismiss.clone(),
                        refresh.clone(),
                    )?);
                }
                Ok(())
            });
            if let Err(error) = result {
                eprintln!("Toast 横滑注册失败 {error}");
            }
        }));
    });
    cleanup(move || {
        drop(run_on_main_thread(move || {
            let _ = nsh::with_env(|env| {
                for card in mounted.lock().unwrap().drain(..) {
                    card.detach(env)?;
                }
                Ok(())
            });
        }))
    });
}
