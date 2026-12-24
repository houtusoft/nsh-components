use super::*;

/// 颜色行的弹出方式。默认 iOS 和 Android 使用 Sheet，桌面使用浮窗。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ListColorPresentation {
    #[default]
    Auto,
    Sheet,
    Popover,
}

impl ListColorPresentation {
    pub(super) fn sheet(self, os: nsh_core::platform::Os) -> bool {
        self == Self::Sheet
            || (self == Self::Auto
                && matches!(
                    os,
                    nsh_core::platform::Os::Ios | nsh_core::platform::Os::Android
                ))
    }
}

pub(super) fn hex(model: Signal<ListModel>, id: &str) -> u32 {
    model.with(|m| {
        m.find(id)
            .and_then(|(_, r)| match r.kind {
                ListKind::Color(hex) => Some(hex),
                _ => None,
            })
            .unwrap_or_default()
    })
}

pub(super) fn picker(
    model: Signal<ListModel>,
    id: String,
    title: String,
    sheet: bool,
    open: impl Fn() -> bool + 'static,
    close: impl Fn() + Copy + 'static,
    send: impl Fn(&str, ListAction) + Copy + 'static,
) -> AnyElement {
    if !sheet {
        let read = id.clone();
        let panel = ui::color_picker_panel(
            move || ui::hex_to_hsla(hex(model, &read)),
            move |hsla| send(&id, ListAction::Color(ui::hsla_to_hex(hsla))),
        );
        return view()
            .w(px(260.))
            .gap_2()
            .child(ui::popover_header().child(ui::popover_title().child(title)))
            .child(panel)
            .into_element();
    }

    ui::native_sheet()
        .open(open)
        .detents(vec![SheetDetent::Height(px(480.))])
        .grabber(false)
        .close_on_swipe(cfg!(target_os = "android"))
        .on_open_change(move |next: &bool| {
            if !*next {
                close()
            }
        })
        .child(when(true, move || {
            // 每次挂载内容时重新读取原色，取消后不保留上次草稿。
            let id = id.clone();
            let title = title.clone();
            use nsh_base::{ColorChannel, ColorFormat, ColorPickerEvent};
            let initial = model.with_untracked(|m| {
                m.find(&id)
                    .and_then(|(_, row)| match row.kind {
                        ListKind::Color(hex) => Some(ui::hex_to_hsla(hex)),
                        _ => None,
                    })
                    .unwrap_or_default()
            });
            let draft = signal(initial);
            let mut swatches = view().flex_row().justify_between();
            for hex in ui::DEFAULT_SWATCHES {
                swatches = swatches.child(
                    ui::color_swatch()
                        .color(Some(ui::hex_to_hsla(hex)))
                        .accessibility_label(format!("#{hex:06x}")),
                );
            }
            let panel = ui::color_picker()
                .flex_1()
                .gap_2()
                .value(move || Some(draft.get()))
                .on_change(move |event: &ColorPickerEvent| {
                    if let ColorPickerEvent::Change(next, _) = event {
                        draft.set(*next);
                    }
                })
                .child(
                    view()
                        .flex_row()
                        .rounded(px(6.))
                        .overflow_hidden()
                        .child(preview("原色", move || initial))
                        .child(preview("新色", move || draft.get())),
                )
                .child(
                    ui::color_area()
                        .flex_1()
                        .accessibility_label("饱和度和亮度"),
                )
                .child(ui::color_slider(ColorChannel::Hue).accessibility_label("色相"))
                .child(ui::color_slider(ColorChannel::Brightness).accessibility_label("亮度"))
                .child(ui::color_field(ColorFormat::Hex))
                .child(swatches);
            view()
                .flex_1()
                .px_4()
                .pt_2()
                .pb_safe_area_plus(px(12.))
                .gap_2()
                .text_color(|| theme().foreground)
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(ui::system_controls::list_button(
                            "取消",
                            ui::SystemButtonStyle::Glass,
                            false,
                            (76., 44.),
                            close,
                        ))
                        .child(
                            text(title)
                                .truncate()
                                .text_size(px(16.))
                                .font_weight(FontWeight::SEMIBOLD),
                        )
                        .child(ui::system_controls::list_button(
                            "完成",
                            ui::SystemButtonStyle::Glass,
                            false,
                            (76., 44.),
                            move || {
                                send(
                                    &id,
                                    ListAction::Color(ui::hsla_to_hex(draft.get_untracked())),
                                );
                                close();
                            },
                        )),
                )
                .child(
                    view()
                        .flex_1()
                        .when(cfg!(any(target_os = "ios", target_os = "android")), |v| {
                            // 色区和滑块持有触摸，提前识别拖动，让外层 Sheet 保持原位。
                            v.claim_touches(TouchClaim::on_pan(
                                nsh_core::PanActivation::default()
                                    .active_offset_x(px(2.))
                                    .active_offset_y(px(2.)),
                            ))
                        })
                        .child(panel),
                )
        }))
        .into_element()
}

fn preview(label: &'static str, color: impl Fn() -> Hsla + Copy + 'static) -> View {
    view()
        .flex_1()
        .h(px(40.))
        .items_center()
        .justify_center()
        .bg(move || AdaptiveColor::from(color()))
        .child(
            text(move || format!("{} #{:06x}", label, ui::hsla_to_hex(color())))
                .text_size(px(13.))
                .text_color(move || {
                    if color().luminance() > 0.179 {
                        black()
                    } else {
                        white()
                    }
                }),
        )
}
