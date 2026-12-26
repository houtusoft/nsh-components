use crate::gallery::{row, section_desc};
use crate::ui::{self, ButtonVariant, NativeToastKind, ToastKind};
use nsh_core::prelude::*;
use std::time::Duration;

const MOBILE: bool = cfg!(any(target_os = "ios", target_os = "android"));

fn close_all() {
    ui::dismiss_all_native_toasts();
    ui::dismiss_toast(None);
}

fn message(native: bool, title: &'static str, subtitle: &'static str, kind: ToastKind) {
    if native {
        ui::native_toast(title)
            .kind(kind.into())
            .subtitle(subtitle)
            .show();
    } else {
        let mut toast = ui::toast(title).kind(kind);
        if !subtitle.is_empty() {
            toast = toast.description(subtitle);
        }
        toast.show();
    }
}

fn load(native: bool, revision: Signal<u64>, task: &'static str, result: Option<&'static str>) {
    revision.update(|n| *n += 1);
    let current = revision.get_untracked();
    let handle = if native {
        Some(ui::native_toast(task).kind(NativeToastKind::Loading).show())
    } else {
        ui::toast(task)
            .id("gallery-task")
            .kind(ToastKind::Loading)
            .duration(None)
            .show();
        None
    };
    let Some(title) = result else { return };
    spawn(async move {
        timer(Duration::from_millis(1100)).await;
        if current != revision.get_untracked() {
            return;
        }
        if let Some(handle) = handle {
            handle.replace(
                ui::native_toast(title)
                    .kind(NativeToastKind::Success)
                    .subtitle("异步任务已完成。"),
            );
        } else {
            ui::toast(title)
                .id("gallery-task")
                .description("异步任务已完成。")
                .kind(ToastKind::Success)
                .show();
        }
    });
}

pub fn render() -> impl IntoElement {
    let native = signal(MOBILE);
    let revision = signal(0u64);
    let reset = move || {
        revision.update(|n| *n += 1);
        close_all();
    };
    cleanup(|| ui::dismiss_toast(Some("gallery-task")));
    let mut examples = row();
    for (label, title, subtitle, kind, variant) in [
        (
            "普通",
            "普通消息",
            "这是一条基础提示。",
            ToastKind::Default,
            ButtonVariant::Outline,
        ),
        (
            "信息",
            "同步中",
            "正在连接服务器。",
            ToastKind::Info,
            ButtonVariant::Secondary,
        ),
        (
            "成功提示",
            "已保存到工作区",
            "工作区配置已写入本地。",
            ToastKind::Success,
            ButtonVariant::Default,
        ),
        (
            "警告",
            "空间不足",
            "建议先清理附件缓存。",
            ToastKind::Warning,
            ButtonVariant::Outline,
        ),
        (
            "错误提示",
            "同步失败",
            "请检查网络状态后重试。",
            ToastKind::Error,
            ButtonVariant::Destructive,
        ),
        (
            "仅 Title",
            "仅标题提示",
            "",
            ToastKind::Success,
            ButtonVariant::Ghost,
        ),
    ] {
        examples = examples.child(
            ui::button()
                .variant(variant)
                .on_press(move |_: &_| message(native.get_untracked(), title, subtitle, kind))
                .child(label),
        );
    }
    let hint = if cfg!(target_os = "ios") {
        "原生提示可逐条上滑关闭。先点「长提示」再点其他消息，观察下层恢复。Basic 可左右或向下滑动关闭。"
    } else if MOBILE {
        "先点「长提示」再点其他消息，短提示结束后会恢复未到期的长提示。Basic 可左右或向下滑动关闭。"
    } else {
        "信息、成功、警告和错误图标跟随主题语义色。"
    };
    view()
        .gap_4()
        .child(
            section_desc("基础 Toast", hint).child(
                ui::card_content()
                    .gap_3()
                    .when(MOBILE, |v| {
                        v.child(
                            ui::switch()
                                .checked(native)
                                .on_change(move |value: &bool| {
                                    reset();
                                    native.set(*value);
                                })
                                .child("使用 Native Toast"),
                        )
                    })
                    .child(examples)
                    .when(MOBILE, |v| {
                        v.child(dynamic(move || {
                            native.get().then(|| {
                                row()
                                    .child(
                                        ui::button()
                                            .variant(ButtonVariant::Outline)
                                            .on_press(|_: &_| {
                                                ui::native_toast("正在后台上传")
                                                    .subtitle("关闭提示不会中断上传。")
                                                    .kind(NativeToastKind::Info)
                                                    .duration(Duration::from_secs(8))
                                                    .show();
                                            })
                                            .child("长提示 · 8 秒"),
                                    )
                                    .child(
                                        ui::button()
                                            .variant(ButtonVariant::Ghost)
                                            .on_press(|_: &_| ui::dismiss_native_toast())
                                            .child("关闭最上层"),
                                    )
                            })
                        }))
                    }),
            ),
        )
        .child(
            section_desc(
                "加载与异步任务",
                "加载结束后显示结果。持续加载可通过「关闭全部」结束。",
            )
            .child(
                ui::card_content().child(
                    row()
                        .child(
                            ui::button()
                                .on_press(move |_: &_| {
                                    load(
                                        native.get_untracked(),
                                        revision,
                                        "正在刷新索引…",
                                        Some("索引已刷新"),
                                    )
                                })
                                .child("加载后完成"),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .on_press(move |_: &_| {
                                    load(
                                        native.get_untracked(),
                                        revision,
                                        "正在保存…",
                                        Some("工作区配置保存成功"),
                                    )
                                })
                                .child("异步保存"),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .on_press(move |_: &_| {
                                    load(native.get_untracked(), revision, "持续加载", None)
                                })
                                .child("持续加载"),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Ghost)
                                .on_press(move |_: &_| reset())
                                .child("关闭全部"),
                        ),
                ),
            ),
        )
        .child(
            section_desc(
                "自定义操作",
                "操作按钮使用 Basic Toast，底部横条显示剩余时间。",
            )
            .child(
                ui::card_content().child(
                    row().child(
                        ui::button()
                            .variant(ButtonVariant::Outline)
                            .on_press(|_: &_| {
                                ui::dismiss_all_native_toasts();
                                ui::toast("已归档 3 项内容")
                                    .action("undo", "撤销")
                                    .kind(ToastKind::Info)
                                    .show();
                            })
                            .child("附带操作按钮"),
                    ),
                ),
            ),
        )
}
