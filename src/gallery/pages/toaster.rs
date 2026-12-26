use crate::gallery::{row, section_desc};
use crate::ui::{self, ButtonVariant, NativeToastKind, NativeToastOptions, ToastKind};
use nsh_core::prelude::*;
use std::time::Duration;

pub fn render() -> impl IntoElement {
    let hint = if cfg!(any(target_os = "ios", target_os = "android")) {
        "左右轻扫或向下滑动可关闭提示，短距离拖动后松手可回弹。"
    } else {
        "信息、成功、警告和错误图标跟随主题语义色。"
    };
    let show_native_preview = signal(false);

    view()
        .gap_4()
        .child(
            section_desc("基础 Toast（六种语义）", hint).child(
                ui::card_content().gap_3().child(
                    row()
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .on_press(|_: &_| {
                                    ui::toast("普通消息")
                                        .description("这是一条基础提示。")
                                        .show();
                                })
                                .child("普通"),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Secondary)
                                .on_press(|_: &_| {
                                    ui::toast("同步中")
                                        .description("正在连接服务器。")
                                        .kind(ToastKind::Info)
                                        .show();
                                })
                                .child("信息"),
                        )
                        .child(
                            ui::button()
                                .on_press(|_: &_| {
                                    ui::toast("已保存到工作区")
                                        .description("工作区配置已写入本地。")
                                        .kind(ToastKind::Success)
                                        .show();
                                })
                                .child("成功提示"),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .on_press(|_: &_| {
                                    ui::toast("空间不足")
                                        .description("建议先清理附件缓存。")
                                        .kind(ToastKind::Warning)
                                        .show();
                                })
                                .child("警告"),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Destructive)
                                .on_press(|_: &_| {
                                    ui::toast("同步失败")
                                        .description("请检查网络状态后重试。")
                                        .kind(ToastKind::Error)
                                        .show();
                                })
                                .child("错误提示"),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Ghost)
                                .on_press(|_: &_| {
                                    ui::toast("仅标题提示").kind(ToastKind::Success).show();
                                })
                                .child("仅 Title"),
                        ),
                ),
            ),
        )
        .child(
            section_desc("加载、原地更新与 Action 按钮", "同 ID 可原地更新。操作提示底部显示剩余时间。").child(
                ui::card_content().gap_3().child(
                    row()
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .on_press(|_: &_| {
                                    ui::toast("正在刷新索引…")
                                        .id("refresh-index")
                                        .kind(ToastKind::Loading)
                                        .show();
                                    set_timeout(Duration::from_millis(900), || {
                                        ui::toast("索引已刷新")
                                            .id("refresh-index")
                                            .description("异步任务已完成。")
                                            .kind(ToastKind::Success)
                                            .show();
                                    });
                                })
                                .child("加载后完成"),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .on_press(|_: &_| {
                                    ui::toast("已归档 3 项内容")
                                        .action("undo", "撤销")
                                        .kind(ToastKind::Info)
                                        .show();
                                })
                                .child("附带操作按钮"),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Ghost)
                                .on_press(|_: &_| ui::dismiss_toast(None))
                                .child("关闭全部"),
                        ),
                ),
            ),
        )
        .child(
            section_desc(
                "原生 Toast 扩展预留口子（后续对标 Burnt）",
                "保留 iOS/Android 原生 Toast 桥接入口（`ui::native_toast_banner`），后续升级为对标 Burnt 的系统级原生 Toast。",
            )
            .child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::switch()
                            .checked(show_native_preview)
                            .on_change(move |v: &bool| show_native_preview.set(*v))
                            .child("显示原生 Toast 占位视图"),
                    )
                    .child(when(show_native_preview, || {
                        ui::native_toast_banner(
                            NativeToastOptions::new("原生 Toast 占位")
                                .subtitle("后续对标 Burnt")
                                .kind(NativeToastKind::Success),
                        )
                    })),
            ),
        )
}
