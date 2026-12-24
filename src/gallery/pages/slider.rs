use crate::gallery::{row, section_desc};
use crate::ui::{self, ButtonVariant, Size, SliderValue};
use nsh_core::{geometry::Axis, prelude::*};

pub fn render() -> impl IntoElement {
    let volume = signal(30.);
    let finished = signal(30.);
    let range = signal(SliderValue::Range(20., 75.));
    let temp = signal(SliderValue::Range(18., 24.));
    let eq1 = signal(35.);
    let eq2 = signal(65.);
    let eq3 = signal(50.);
    let sys_continuous = signal(56.);
    let sys_step = signal(40.);

    view()
        .gap_4()
        .child(
            section_desc(
                "基础滑块与气泡",
                "拖动或点击轨道调节音量，观察实时值与结束值。",
            )
            .child(
                ui::card_content()
                    .gap_3()
                    .child(text(move || {
                        format!("音量 {} · 结束值 {}", volume.get(), finished.get())
                    }))
                    .child(
                        ui::slider()
                            .accessibility_label("音量")
                            .bubble(ui::SliderBubble::Auto)
                            .marks(vec![
                                ui::SliderMark::new(0.).label("0"),
                                ui::SliderMark::new(50.).label("50"),
                                ui::SliderMark::new(100.).label("100"),
                            ])
                            .value(move || Some(SliderValue::Single(volume.get())))
                            .on_change(move |v: &SliderValue| volume.set(v.end()))
                            .on_change_end(move |v: &SliderValue| finished.set(v.end())),
                    )
                    .child(
                        row()
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Secondary)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| {
                                        volume.set(0.);
                                        finished.set(0.);
                                    })
                                    .child("静音"),
                            )
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Secondary)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| {
                                        volume.set(50.);
                                        finished.set(50.);
                                    })
                                    .child("恢复"),
                            )
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Secondary)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| {
                                        volume.set(100.);
                                        finished.set(100.);
                                    })
                                    .child("最大"),
                            ),
                    ),
            ),
        )
        .child(
            section_desc(
                "双滑块区间与步进",
                "移动端调整折扣时有触感，舒适温度关闭触感。",
            )
            .child(
                ui::card_content()
                    .gap_3()
                    .child(text(move || {
                        let v = range.get();
                        format!("折扣区间 {:.0}% – {:.0}%", v.start(), v.end())
                    }))
                    .child(
                        ui::slider()
                            .step(5.)
                            .start_accessibility_label("下限")
                            .accessibility_label("上限")
                            .value(move || Some(range.get()))
                            .on_change(move |v: &SliderValue| range.set(*v)),
                    )
                    .child(text(move || {
                        let v = temp.get();
                        format!("舒适温度 {:.0}°C – {:.0}°C", v.start(), v.end())
                    }))
                    .child(
                        ui::slider_with_haptics(ui::SliderHaptics::Off)
                            .min(10.)
                            .max(35.)
                            .step(1.)
                            .start_accessibility_label("最低温度")
                            .accessibility_label("最高温度")
                            .value(move || Some(temp.get()))
                            .on_change(move |v: &SliderValue| temp.set(*v)),
                    ),
            ),
        )
        .child(
            section_desc("竖向滑块（均衡器）", "从下往上拖动调节各频段增益。").child(
                ui::card_content().child(
                    view()
                        .h(px(160.))
                        .flex_row()
                        .items_center()
                        .justify_around()
                        .px_4()
                        .child(
                            ui::slider()
                                .axis(Axis::Vertical)
                                .accessibility_label("低频")
                                .value(move || Some(SliderValue::Single(eq1.get())))
                                .on_change(move |v: &SliderValue| eq1.set(v.end())),
                        )
                        .child(
                            ui::slider()
                                .axis(Axis::Vertical)
                                .accessibility_label("中频")
                                .value(move || Some(SliderValue::Single(eq2.get())))
                                .on_change(move |v: &SliderValue| eq2.set(v.end())),
                        )
                        .child(
                            ui::slider()
                                .axis(Axis::Vertical)
                                .accessibility_label("高频")
                                .value(move || Some(SliderValue::Single(eq3.get())))
                                .on_change(move |v: &SliderValue| eq3.set(v.end())),
                        ),
                ),
            ),
        )
        .child(
            section_desc("禁用状态", "暂时不可调整的设置保留当前值。").child(
                ui::card_content().child(
                    ui::slider()
                        .disabled(true)
                        .accessibility_label("锁定音量")
                        .default_value(SliderValue::Single(40.)),
                ),
            ),
        )
        .child(
            section_desc(
                "移动端系统原生滑块",
                "连续滑块每 1 格反馈，步进滑块每 10 格反馈。快捷设值不震动。",
            )
            .child(
                ui::card_content()
                    .gap_3()
                    .child(text(move || {
                        format!("原生连续值 {:.1}", sys_continuous.get())
                    }))
                    .child(ui::system_slider(
                        "原生连续滑块",
                        move || sys_continuous.get(),
                        0.,
                        false,
                        move |v| sys_continuous.set(v),
                    ))
                    .child(text(move || format!("原生步进值 {:.0}", sys_step.get())))
                    .child(ui::system_slider_with_haptics(
                        "原生步进滑块",
                        move || sys_step.get(),
                        5.,
                        false,
                        ui::SliderHaptics::Interval(10.),
                        move |v| sys_step.set(v),
                    ))
                    .child(
                        row()
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Outline)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| sys_continuous.set(0.))
                                    .child("最小"),
                            )
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Outline)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| sys_continuous.set(50.))
                                    .child("默认"),
                            )
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Outline)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| sys_continuous.set(100.))
                                    .child("最大"),
                            ),
                    ),
            ),
        )
}
