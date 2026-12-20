use crate::gallery::section_desc;
use crate::ui::{self, HourCycle, TimeOfDay, TimePrecision, chrono::NaiveTime};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let alarm = signal(TimeOfDay(NaiveTime::from_hms_opt(9, 30, 0).unwrap()));
    let exact = signal(TimeOfDay(NaiveTime::from_hms_opt(14, 15, 45).unwrap()));

    view().gap_4().child(
        section_desc(
            "TimeField 时间输入",
            "支持 24 小时制、秒级精度与键盘分段编辑。",
        )
        .child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::time_field()
                        .value(move || Some(alarm.get()))
                        .on_change(move |v: &TimeOfDay| alarm.set(*v))
                        .precision(TimePrecision::Minute)
                        .hour_cycle(Some(HourCycle::H23))
                        .accessibility_label("提醒时间"),
                )
                .child(text(move || {
                    format!("已选时间：{}", alarm.get().0.format("%H:%M"))
                }))
                .child(
                    ui::time_field()
                        .value(move || Some(exact.get()))
                        .on_change(move |v: &TimeOfDay| exact.set(*v))
                        .precision(TimePrecision::Second)
                        .hour_cycle(Some(HourCycle::H23))
                        .accessibility_label("精确时间"),
                ),
        ),
    )
}
