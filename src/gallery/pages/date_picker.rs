use crate::gallery::{note, row, section_desc};
use crate::ui::{self, DatePickerValue, DateTime, IconName, PickedDate, Size, TimePrecision};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let due = signal(DateTime::Single(None));
    view().gap_4().child(
        section_desc(
            "DatePicker 日期时间选择器",
            "结合日历弹出面板与精确到分钟的时间编辑。",
        )
        .child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::date_picker()
                        .size(Size::Md)
                        .time_precision(Some(TimePrecision::Minute))
                        .value(move || DatePickerValue::Controlled(due.get()))
                        .on_change(move |picked: &PickedDate| due.set(picked.value))
                        .accessibility_label("截止日期"),
                )
                .child(
                    row()
                        .child(ui::icon().name(IconName::Calendar).size(Size::Sm))
                        .child(note("可点开日历选择日期，并在下方输入具体时分")),
                )
                .child(text(move || format!("当前值：{:?}", due.get()))),
        ),
    )
}
