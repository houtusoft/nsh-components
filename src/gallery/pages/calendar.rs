use crate::gallery::section_desc;
use crate::ui::{self, CalendarValue, Date, chrono::NaiveDate};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let day = signal(Date::from(NaiveDate::from_ymd_opt(2026, 12, 19).unwrap()));
    view().gap_4().child(
        section_desc("Calendar 日历", "支持月份切换、日期选择与键盘导航。").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::calendar()
                        .value(move || CalendarValue::Controlled(day.get()))
                        .on_change(move |d: &Date| day.set(*d)),
                )
                .child(text(move || format!("当前日期：{:?}", day.get()))),
        ),
    )
}
