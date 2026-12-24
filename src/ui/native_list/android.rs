//! Android 栈在确认返回时立即通知应用，背景应保留到转场接近结束。
use super::*;
use nsh::jni::{JNIEnv, errors::Result, objects::GlobalRef};

fn sliding_page(env: &mut JNIEnv<'_>, node: nsh_core::NodeId) -> Result<Option<GlobalRef>> {
    let Some(view) = nsh::native_view(env, node)? else {
        return Ok(None);
    };
    let mut current = env.new_local_ref(view)?;
    while !current.is_null() && env.is_instance_of(&current, "android/view/View")? {
        if still_covered(env, &current)? {
            return env.new_global_ref(current).map(Some);
        }
        current = env
            .call_method(current, "getParent", "()Landroid/view/ViewParent;", &[])?
            .l()?;
    }
    Ok(None)
}

fn still_covered(env: &mut JNIEnv<'_>, page: &nsh::jni::objects::JObject<'_>) -> Result<bool> {
    let x = env.call_method(page, "getTranslationX", "()F", &[])?.f()?;
    if x >= 0. {
        return Ok(false);
    }
    // NSH 0.11 下层页面视差为宽度的 1/4。剩余 5% 对应上层页面仍覆盖 20%。
    let width = env.call_method(page, "getWidth", "()I", &[])?.i()? as f32;
    Ok(width > 0.
        && -x > width * 0.05
        && -x <= width * 0.25 + 1.
        && env.call_method(page, "isShown", "()Z", &[])?.z()?)
}

pub(super) fn highlight(anchor: ElementRef, selected: Memo<bool>) -> Signal<bool> {
    let visible = signal(selected.get_untracked());
    let task = stored(None::<Spawned<()>>);
    effect(move || {
        if let Some(previous) = task.replace(None) {
            previous.cancel();
        }
        if selected.get() {
            visible.set(true);
        } else if visible.get_untracked() {
            let Some(node) = anchor.node() else {
                visible.set(false);
                return;
            };
            task.replace(Some(spawn(async move {
                // 仅在选中解除时读取本行所在页面。普通切换和无动画返回无需等待。
                if let Ok(Ok(Some(page))) =
                    run_on_main_thread(move || nsh::with_env(|env| sliding_page(env, node))).await
                {
                    let start = std::time::Instant::now();
                    while start.elapsed().as_millis() < 700 {
                        next_frame().await;
                        let view = page.clone();
                        if !matches!(
                            run_on_main_thread(move || nsh::with_env(|env| still_covered(
                                env,
                                view.as_obj()
                            )))
                            .await,
                            Ok(Ok(true))
                        ) {
                            break;
                        }
                    }
                }
                visible.set(false);
            })));
        }
    });
    visible
}
