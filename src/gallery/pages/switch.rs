use crate::gallery::{note, row, section_desc};
use crate::ui::{self, Size};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let shared = signal(true);
    let notify = signal(true);
    let auto_update = signal(false);

    let mut sizes = row();
    for (size, label) in [
        (Size::Xs, "XS"),
        (Size::Sm, "SM"),
        (Size::Md, "MD"),
        (Size::Lg, "LG"),
    ] {
        sizes = sizes.child(
            ui::switch()
                .size(size)
                .accessibility_label(label)
                .checked(shared)
                .on_change(move |v: &bool| shared.set(*v))
                .child(label),
        );
    }

    let mut systems = ui::card_content().gap_3();
    for (label, initial, disabled) in [
        ("飞行模式", false, false),
        ("后台同步", true, false),
        ("受管理的设置", true, true),
    ] {
        let value = signal(initial);
        systems = systems.child(ui::system_switch(
            label,
            move || value.get(),
            disabled,
            move |v| value.set(v),
        ));
    }

    let silent = signal(false);
    systems = systems.child(ui::system_switch_with_haptics(
        "静默标签（无附加触感）",
        move || silent.get(),
        false,
        ui::AndroidSwitchStyle::default(),
        false,
        move |on| silent.set(on),
    ));

    #[cfg(target_os = "android")]
    {
        let compact = signal(true);
        systems = systems.child(ui::system_switch_with_style(
            "紧凑型轨道",
            move || compact.get(),
            false,
            ui::AndroidSwitchStyle::Compact,
            move |on| compact.set(on),
        ));
    }
    view()
        .gap_4()
        .child(
            section_desc("基础开关", "点击开关或标签即可切换偏好。").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        view()
                            .gap_1()
                            .child(
                                ui::switch()
                                    .checked(notify)
                                    .on_change(move |v: &bool| notify.set(*v))
                                    .child("接收通知"),
                            )
                            .child(note("及时获知项目中的重要动态。")),
                    )
                    .child(
                        view()
                            .gap_1()
                            .child(
                                ui::switch_with_haptics(false)
                                    .checked(auto_update)
                                    .on_change(move |v: &bool| auto_update.set(*v))
                                    .child("自动更新（无触感）"),
                            )
                            .child(note("在空闲时自动下载最新内容。")),
                    ),
            ),
        )
        .child(
            section_desc("禁用状态", "禁用后保留当前状态，无法切换。").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::switch()
                            .checked(true)
                            .disabled(true)
                            .child("禁用且开启"),
                    )
                    .child(
                        ui::switch()
                            .checked(false)
                            .disabled(true)
                            .child("禁用且关闭"),
                    ),
            ),
        )
        .child(
            section_desc("四档尺寸联动", "四档尺寸共用同一个受控布尔状态。").child(
                ui::card_content().gap_3().child(sizes).child(text(move || {
                    if shared.get() {
                        "共享状态：开启"
                    } else {
                        "共享状态：关闭"
                    }
                })),
            ),
        )
        .child(
            section_desc(
                if cfg!(any(target_os = "ios", target_os = "android")) {
                    "移动端系统原生开关"
                } else {
                    "系统开关（桌面端回退 nsh-longbridge）"
                },
                "保留系统外观、原生触感与受控状态同步。",
            )
            .child(systems),
        )
}
