use crate::gallery::{section, section_desc};
use crate::ui::{self, AlertVariant, ButtonVariant, IconName, Size};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let refreshed = signal(false);
    let retried = signal(false);
    let visible = signal(true);

    view()
        .gap_4()
        .child(
            section("基础与错误变体").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::alert()
                            .child(ui::icon().name(IconName::Info))
                            .child(ui::alert_title().child("提示信息"))
                            .child(
                                ui::alert_description()
                                    .child("当前已启用 nsh-longbridge 统一视觉规范。"),
                            ),
                    )
                    .child(
                        ui::alert()
                            .variant(AlertVariant::Destructive)
                            .child(ui::icon().name(IconName::TriangleAlert))
                            .child(ui::alert_title().child("同步失败"))
                            .child(ui::alert_description().child("请检查网络连接后重试。")),
                    ),
            ),
        )
        .child(
            section_desc(
                "附带交互操作与可关闭提示",
                "支持右侧操作按钮与独立状态更新。",
            )
            .child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::alert()
                            .child(ui::icon().name(IconName::Activity))
                            .child(ui::alert_title().child(text(move || {
                                if refreshed.get() {
                                    "内容已刷新"
                                } else {
                                    "有新内容"
                                }
                            })))
                            .child(
                                ui::alert_description().child("操作按钮可通过 alert_action 传入。"),
                            )
                            .child(
                                ui::alert_action().child(
                                    ui::button()
                                        .size(Size::Sm)
                                        .on_press(move |_: &_| refreshed.set(true))
                                        .child(text(move || {
                                            if refreshed.get() {
                                                "已刷新"
                                            } else {
                                                "刷新"
                                            }
                                        })),
                                ),
                            ),
                    )
                    .child(dynamic(move || {
                        if retried.get() {
                            ui::alert()
                                .child(ui::icon().name(IconName::CircleCheck))
                                .child(ui::alert_title().child("重试成功"))
                                .child(ui::alert_description().child("连接已恢复正常。"))
                                .child(
                                    ui::alert_action().child(
                                        ui::button()
                                            .variant(ButtonVariant::Outline)
                                            .size(Size::Sm)
                                            .on_press(move |_: &_| retried.set(false))
                                            .child("重试"),
                                    ),
                                )
                                .into_element()
                        } else {
                            ui::alert()
                                .variant(AlertVariant::Destructive)
                                .child(ui::icon().name(IconName::OctagonX))
                                .child(ui::alert_title().child("加载失败"))
                                .child(ui::alert_description().child("点按右侧按钮切换状态。"))
                                .child(
                                    ui::alert_action().child(
                                        ui::button()
                                            .size(Size::Sm)
                                            .on_press(move |_: &_| retried.set(true))
                                            .child("重试"),
                                    ),
                                )
                                .into_element()
                        }
                    }))
                    .child(dynamic(move || {
                        if visible.get() {
                            ui::alert()
                                .child(ui::icon().name(IconName::Check))
                                .child(ui::alert_title().child("这条提示可以关闭"))
                                .child(
                                    ui::alert_action().child(
                                        ui::button()
                                            .variant(ButtonVariant::Ghost)
                                            .size(Size::Sm)
                                            .on_press(move |_: &_| visible.set(false))
                                            .child("关闭"),
                                    ),
                                )
                                .into_element()
                        } else {
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .size(Size::Sm)
                                .on_press(move |_: &_| visible.set(true))
                                .child("重新显示提示")
                                .into_element()
                        }
                    }))
                    .child(
                        ui::alert()
                            .child(ui::spinner().size(Size::Sm))
                            .child(ui::alert_title().child("正在后台索引"))
                            .child(
                                ui::alert_description()
                                    .child("可将 Spinner 作为前置指示器传入 Alert。"),
                            ),
                    ),
            ),
        )
}
