//! Basic 版使用 NSH Item 排版，行事件和平台配件共用受控模型。
use super::*;

pub(super) fn body(
    model: Signal<ListModel>,
    native_controls: Option<Reactive<bool>>,
    separator_left: Option<Reactive<Points>>,
    separator_right: Option<Reactive<Points>>,
    send: impl Fn(&str, ListAction) + Copy + 'static,
) -> impl IntoElement {
    // 导航、编辑选中、对勾、输入、开关和取色只更新绑定，保留滚动位置、焦点和控件实例。
    let structure = computed(move || {
        let mut m = model.get();
        m.validate();
        m.opened = None;
        m.selected.clear();
        for r in m.sections.iter_mut().flat_map(|s| &mut s.rows) {
            if r.kind == ListKind::Action {
                r.checked = false;
            }
            match &mut r.kind {
                ListKind::Input(_) => r.value.clear(),
                ListKind::Color(hex) => {
                    *hex = 0;
                    r.value.clear();
                }
                ListKind::Switch(v) => *v = false,
                _ => {}
            }
        }
        m
    });
    dynamic(move || {
        let m = structure.get();
        let prefer_native = native_controls.as_ref().is_none_or(Reactive::get);
        let native = prefer_native && cfg!(any(target_os = "ios", target_os = "android"));
        let system_menu = prefer_native
            && matches!(
                nsh_core::element::os(),
                nsh_core::platform::Os::Ios | nsh_core::platform::Os::Android
            );
        let mut body = view()
            .pb_safe_area_plus(px(24.))
            .when(m.plain, |v| v.bg(|| theme().card))
            .when(!m.plain, |v| v.px_4());
        for s in &m.sections {
            let mut card = ui::item_group()
                .bg(|| theme().card)
                .text_color(|| theme().card_foreground)
                .when(!m.plain, |v| v.rounded(|| theme().radius).overflow_hidden());
            if !s.title.is_empty() || s.header_menu.is_some() {
                body = body.child(header(s, m.disabled || m.editing, native, send));
            } else {
                card = card.mt_4();
            }
            // 全组均指定图标时，缺少对应 NSH 图标就统一省略，保持目录文字对齐。
            let show_icons = !s.rows.iter().all(|r| !r.symbol.is_empty())
                || s.rows.iter().all(|r| symbol(&r.symbol).is_some());
            for (index, r) in s.rows.iter().enumerate() {
                if index > 0 {
                    let previous = &s.rows[index - 1];
                    let icon = show_icons && symbol(&previous.symbol).is_some();
                    let marker =
                        m.editing && !m.disabled && !previous.disabled && previous.selectable;
                    let left = separator_left.clone();
                    let right = separator_right.clone();
                    let divider = view()
                        .h(|| {
                            // 约半个逻辑点，取整后再布局，避免 3 倍屏交替出现 1、2 像素。
                            let scale = nsh_core::element::pixel_ratio().max(1.);
                            px((0.5 * scale).round().max(1.) / scale)
                        })
                        .ml(move || {
                            let title =
                                16. + if icon { 40. } else { 0. } + if marker { 32. } else { 0. };
                            left.as_ref().map_or(px(title), Reactive::get).max(px(0.))
                        })
                        .mr(move || right.as_ref().map_or(px(16.), Reactive::get).max(px(0.)))
                        .bg(|| theme().muted_foreground.opacity(0.30));
                    // 相邻已选行的底色贯穿分割线两端的留白。
                    card = if marker && !r.disabled && r.selectable {
                        let above = previous.id.clone();
                        let below = r.id.clone();
                        card.child(
                            view()
                                .bg(move || {
                                    edit_background(model.with(|m| {
                                        m.selected.contains(&above) && m.selected.contains(&below)
                                    }))
                                })
                                .child(divider),
                        )
                    } else {
                        card.child(divider)
                    };
                }
                let actions = m.actions(s, r);
                let has_menu = !m.editing && !m.disabled && !r.disabled && !actions.is_empty();
                let full_preview = system_menu && cfg!(target_os = "ios");
                let label_menu = has_menu
                    && !full_preview
                    && matches!(
                        r.kind,
                        ListKind::Input(_)
                            | ListKind::Picker(_)
                            | ListKind::Dropdown(_)
                            | ListKind::Wheel(_)
                    );
                let mut content = row(
                    model,
                    &m,
                    r,
                    native,
                    show_icons,
                    label_menu.then_some((actions, system_menu)),
                    send,
                );
                if has_menu && !label_menu {
                    #[cfg(target_os = "ios")]
                    if full_preview {
                        // 用真实的行做菜单预览。只有分组外侧圆角，分割线留在原位。
                        let wrapper = view()
                            .bg(|| theme().card)
                            .when(!m.plain && index == 0, |v| v.rounded_t(|| theme().radius))
                            .when(!m.plain && index + 1 == s.rows.len(), |v| {
                                v.rounded_b(|| theme().radius)
                            })
                            .child(content)
                            .child(ios::row_menu(actions, r.id.clone(), send));
                        card = card.child(wrapper);
                        continue;
                    }
                    content = context_menu(content, actions, r.id.clone(), system_menu, send);
                }
                card = card.child(content);
            }
            body = body.child(card);
            if !s.footer.is_empty() {
                body = body.child(
                    text(s.footer.clone())
                        .px_4()
                        .pt_2()
                        .pb_1()
                        .text_size(px(13.))
                        .line_height(px(18.))
                        .text_color(|| theme().muted_foreground),
                );
            }
        }
        body
    })
}

fn context_menu(
    content: AnyElement,
    actions: &[String],
    key: String,
    system: bool,
    send: impl Fn(&str, ListAction) + Copy + 'static,
) -> AnyElement {
    if system {
        let items = actions
            .iter()
            .map(|action| nsh_base::MenuButtonItem::new(action.clone(), action.clone()))
            .collect::<Vec<_>>();
        return nsh_base::context_menu()
            .trigger(content)
            .items(items)
            .on_select(move |id: &SharedString| send(&key, ListAction::Menu(id.to_string())))
            .into_element();
    }
    let mut menu = ui::context_menu().trigger(content);
    for action in actions {
        let value = action.clone();
        let key = key.clone();
        menu = menu.child(
            ui::dropdown_menu_item()
                .on_select(move || send(&key, ListAction::Menu(value.clone())))
                .child(action.clone()),
        );
    }
    menu.into_element()
}

fn row(
    model: Signal<ListModel>,
    m: &ListModel,
    r: &ListRow,
    native: bool,
    show_icons: bool,
    label_menu: Option<(&[String], bool)>,
    send: impl Fn(&str, ListAction) + Copy + 'static,
) -> AnyElement {
    let disabled = m.disabled || r.disabled || (m.editing && !r.selectable);
    let mut label = ui::item_content().gap(px(3.)).child(
        text(r.title.clone())
            .text_size(px(17.))
            .line_height(px(22.)),
    );
    if !r.subtitle.is_empty() {
        label = label.child(
            text(r.subtitle.clone())
                .text_color(|| theme().muted_foreground)
                .text_size(px(13.))
                .line_height(px(17.)),
        );
    }
    // Item 默认允许换行，只有 items_center 会让整条 flex 行贴在上沿。
    // 编辑时隐藏输入框，仍为它保留与普通模式相同的高度。
    let input_height = match r.kind {
        ListKind::Input(true) => 94.,
        ListKind::Input(false) => 38.,
        _ => 0.,
    };
    let minimum: f32 = if r.subtitle.is_empty() { 52. } else { 69. };
    let choice_menu = label_menu.is_some() && input_height == 0.;
    let mut row = ui::item()
        .content_center()
        .border(px(0.))
        .rounded_none()
        .px_4()
        .gap_3()
        .py(px(if choice_menu {
            0.
        } else if matches!(r.kind, ListKind::Input(_) | ListKind::Switch(_)) {
            8.
        } else {
            12.
        }))
        .min_h(px(minimum.max(input_height + 16.)))
        .when(disabled, |v| v.opacity(0.45_f32));
    let edit_selected = (m.editing && !disabled).then(|| {
        let key = r.id.clone();
        computed(move || model.with(|m| m.selected.contains(&key)))
    });
    if let Some(selected) = edit_selected {
        row = row.child(selection(selected, m.square_selection));
    }
    if show_icons && let Some(icon) = symbol(&r.symbol) {
        row = row.child(
            ui::item_media()
                .w(px(28.))
                .child(ui::icon().name(icon).w(px(22.)).h(px(22.))),
        );
    }
    // 行菜单与右侧控件分区，让输入框和选择器各自处理长按。
    if let Some((actions, system)) = label_menu {
        let title = view()
            .flex_row()
            .items_center()
            .when(choice_menu, |v| {
                v.min_h(px(minimum)).py(px(12.)).px_3().bg(|| theme().card)
            })
            .child(label);
        row = row.child(
            view()
                .flex_1()
                .min_w_0()
                .when(choice_menu, |v| v.mx(px(-12.)))
                .child(context_menu(
                    title.into_element(),
                    actions,
                    r.id.clone(),
                    system,
                    send,
                )),
        );
    } else {
        row = row.child(label);
    }
    let id = r.id.clone();
    if !m.editing {
        match &r.kind {
            ListKind::Input(multi) => {
                let key = id.clone();
                row = row.child(
                    nsh_core::element::input()
                        .w(relative(0.54))
                        .max_w(px(220.))
                        .min_w(px(0.))
                        .h(px(input_height))
                        .multiline(*multi)
                        .when(*multi, |v| {
                            v.submit_behavior(nsh_core::SubmitBehavior::Newline)
                        })
                        .text_size(px(17.))
                        .text_color(|| theme().card_foreground)
                        .label(r.title.clone())
                        .disabled(disabled)
                        .readonly(disabled)
                        .value(move || {
                            model.with(|m| {
                                m.find(&key)
                                    .map(|(_, r)| r.value.clone())
                                    .unwrap_or_default()
                            })
                        })
                        .on_change(move |v: &str| send(&id, ListAction::Input(v.into()))),
                );
            }
            ListKind::Switch(_) => {
                let key = id.clone();
                let checked = move || {
                    model.with(|m| {
                        m.find(&key)
                            .is_some_and(|(_, r)| r.kind == ListKind::Switch(true))
                    })
                };
                #[cfg(any(target_os = "ios", target_os = "android"))]
                if native {
                    row = row.child(ui::system_controls::switch_control(
                        &r.title,
                        checked,
                        disabled,
                        move |v| send(&id, ListAction::Switch(v)),
                    ));
                } else {
                    row = row.child(basic_switch(r, checked, disabled, send));
                }
                #[cfg(not(any(target_os = "ios", target_os = "android")))]
                {
                    row = row.child(basic_switch(r, checked, disabled, send));
                }
            }
            ListKind::Color(_) => {
                let key_bg = id.clone();
                let key_text = id.clone();
                row = row.child(
                    ui::item_actions()
                        .child(
                            view()
                                .size(px(18.))
                                .rounded_full()
                                .border_1()
                                .border_color(|| theme().border)
                                .bg(move || AdaptiveColor::from(rgb(color::hex(model, &key_bg)))),
                        )
                        .child(
                            text(move || format!("#{:06x}", color::hex(model, &key_text)))
                                .text_size(px(14.))
                                .text_color(|| theme().muted_foreground),
                        ),
                );
                if disabled {
                    return row.into_element();
                }
                let open = signal(false);
                let sheet = m.color_presentation.sheet(false);
                let title = r.title.clone();
                let panel = move || {
                    color::picker(
                        model,
                        id.clone(),
                        title.clone(),
                        sheet,
                        move || open.set(false),
                        send,
                    )
                };
                let pulse = animated_value(0.);
                let trigger = view().child(row).child(tap_layer(pulse));
                return if sheet {
                    view()
                        .child(
                            nsh_base::button()
                                .on_press(move || {
                                    play_tap(pulse);
                                    open.set(true);
                                })
                                .child(trigger),
                        )
                        .child(when(open, panel))
                        .into_element()
                } else {
                    ui::popover()
                        .trigger(trigger)
                        .on_open(move || play_tap(pulse))
                        .child(panel())
                        .into_element()
                };
            }
            ListKind::Picker(items) | ListKind::Dropdown(items) | ListKind::Wheel(items) => {
                return choice_row(row, r, items, disabled, native, send);
            }
            _ => {
                if !r.value.is_empty() {
                    row = row.child(
                        text(r.value.clone())
                            .max_w(relative(0.5))
                            .text_size(px(16.))
                            .text_color(|| theme().muted_foreground),
                    );
                }
                if r.kind == ListKind::Action {
                    row = row.child(when(
                        move || model.with(|m| m.find(&id).is_some_and(|(_, r)| r.checked)),
                        checkmark,
                    ));
                } else if r.checked {
                    row = row.child(checkmark());
                } else if r.kind == ListKind::Navigation {
                    row = row.child(
                        ui::icon()
                            .name(ui::IconName::ChevronRight)
                            .text_color(|| theme().muted_foreground.opacity(0.6)),
                    );
                }
            }
        }
    }
    if m.press(&r.id).is_none() {
        return row.into_element();
    }
    let key = r.id.clone();
    // 仅确认整行轻点后补足反馈，拖动、长按菜单和直接操作开关都不走这里。
    let pulse = (!m.editing && matches!(r.kind, ListKind::Action | ListKind::Switch(_)))
        .then(|| animated_value(0.));
    let mut button = nsh_base::button()
        .hover(|v| v.bg(|| theme().accent))
        .active(|v| v.bg(|| theme().card_foreground.opacity(0.14)))
        .focus_visible(|v| v.border_2().border_color(|| theme().ring))
        .on_press(move || {
            if let Some(action) = model.with_untracked(|m| m.press(&key)) {
                if let Some(pulse) = pulse {
                    play_tap(pulse);
                }
                if matches!(action, ListAction::Switch(_)) {
                    switch_feedback(model, &key);
                }
                send(&key, action);
            }
        });
    if let Some(pulse) = pulse {
        button = button.child(tap_layer(pulse));
    }
    if let Some(selected) = edit_selected {
        button = button
            .accessibility_label(r.title.clone())
            .selected(selected)
            .bg(move || edit_background(selected.get()));
    } else if r.kind == ListKind::Navigation {
        let key = r.id.clone();
        let selected = computed(move || model.with(|m| m.opened.as_ref() == Some(&key)));
        button = button
            .accessibility_label(r.title.clone())
            .selected(selected);
        #[cfg(target_os = "ios")]
        {
            button = button.child(ios::selection(move || selected.get()));
        }
        #[cfg(not(target_os = "ios"))]
        {
            button = button.bg(move || {
                if selected.get() {
                    theme().card_foreground.opacity(0.14)
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            });
        }
    }
    button.child(row).into_element()
}

fn checkmark() -> impl IntoElement {
    ui::icon()
        .name(ui::IconName::Check)
        .w(px(22.))
        .h(px(22.))
        .text_color(|| theme().primary)
}

fn tap_layer(pulse: AnimatedValue) -> View {
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .bg(|| theme().card_foreground.opacity(0.14))
        .bind_opacity(&pulse)
}

fn play_tap(pulse: AnimatedValue) {
    pulse.set(1.);
    pulse.timing_with(
        0.,
        Timing {
            delay_ms: 65.,
            ..Timing::new(160., Easing::EaseOut)
        },
    );
}

fn switch_feedback(model: Signal<ListModel>, id: &str) {
    if model.with_untracked(|m| m.find(id).is_some_and(|(_, r)| r.switch_haptics)) {
        #[cfg(target_os = "ios")]
        haptic(Haptic::Impact(HapticImpact::Light));
        #[cfg(not(target_os = "ios"))]
        haptic(Haptic::Selection);
    }
}

fn basic_switch(
    r: &ListRow,
    checked: impl Fn() -> bool + 'static,
    disabled: bool,
    send: impl Fn(&str, ListAction) + 'static,
) -> impl IntoElement {
    let id = r.id.clone();
    ui::switch()
        .checked(checked)
        .disabled(disabled)
        .accessibility_label(r.title.clone())
        .on_change(move |v: &bool| send(&id, ListAction::Switch(*v)))
}

fn edit_background(selected: bool) -> AdaptiveColor {
    if selected {
        theme().card_foreground.opacity(0.19)
    } else {
        AdaptiveColor::TRANSPARENT
    }
}

fn selection(selected: Memo<bool>, square: bool) -> impl IntoElement {
    view()
        .size(px(20.))
        .items_center()
        .justify_center()
        .border_1()
        .when(square, |v| v.rounded(px(5.)))
        .when(!square, |v| v.rounded_full())
        .border_color(move || {
            if selected.get() {
                theme().primary
            } else {
                theme().input
            }
        })
        .bg(move || {
            if selected.get() {
                theme().primary
            } else {
                AdaptiveColor::TRANSPARENT
            }
        })
        .child(when(
            move || selected.get(),
            move || {
                ui::icon()
                    .name(ui::IconName::Check)
                    .size(ui::Size::Xs)
                    .text_color(|| theme().primary_foreground)
            },
        ))
}

// 仅使用有对应含义的 NSH 图标，无法映射的 SF Symbol 留空。
fn symbol(name: &str) -> Option<ui::IconName> {
    use ui::IconName::*;
    Some(match name {
        "square.grid.2x2" | "rectangle.3.group" => LayoutDashboard,
        "rectangle.stack" | "macwindow.on.rectangle" => Copy,
        "info.circle" => Info,
        "person.2" | "person.crop.circle" => User,
        "slider.horizontal.3" => Settings,
        "calendar" => Calendar,
        "nosign" => X,
        "tag" => Tag,
        "magnifyingglass" => Search,
        "chevron.up.chevron.down" => ChevronsUpDown,
        "exclamationmark.triangle" => TriangleAlert,
        "checkmark.square" => Check,
        "trash" => Trash2,
        _ => return None,
    })
}

fn header(
    s: &ListSection,
    disabled: bool,
    native: bool,
    send: impl Fn(&str, ListAction) + Copy + 'static,
) -> View {
    let mut header = view()
        .flex_row()
        .items_center()
        .px_4()
        .min_h(px(41.))
        .child(
            text(s.title.clone())
                .flex_1()
                .min_w(px(0.))
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(|| theme().muted_foreground),
        );
    if let Some(menu) = &s.header_menu {
        let id = s.id.clone();
        let trigger = view()
            .flex_row()
            .items_center()
            .gap_1()
            .h(px(41.))
            .when(disabled, |v| v.opacity(0.45_f32))
            .child(
                text(menu.title.clone())
                    .text_size(px(15.))
                    .text_color(|| theme().primary),
            )
            .child(
                ui::icon()
                    .name(ui::IconName::ChevronsUpDown)
                    .size(ui::Size::Sm)
                    .text_color(|| theme().primary),
            );
        header = header.child(if disabled {
            trigger.into_element()
        } else {
            choice(
                ChoiceTrigger {
                    row: None,
                    content: trigger.into_element(),
                    label: menu.title.clone(),
                },
                &menu.items,
                Some(&menu.selected),
                &menu.title,
                native,
                ui::SelectMode::Auto,
                move |v| send(&id, ListAction::HeaderMenu(v)),
            )
        });
    }
    header
}

fn choice_row(
    row: ui::ItemElement,
    r: &ListRow,
    items: &[String],
    disabled: bool,
    native: bool,
    send: impl Fn(&str, ListAction) + Copy + 'static,
) -> AnyElement {
    let trigger = ui::item_actions()
        .gap_1()
        .child(
            text(r.value.clone())
                .flex_shrink(1.)
                .truncate()
                .text_size(px(17.))
                .text_color(|| theme().primary),
        )
        .child(
            ui::icon()
                .name(ui::IconName::ChevronsUpDown)
                .size(ui::Size::Sm)
                .text_color(|| theme().primary),
        );
    if disabled || items.is_empty() {
        return row.child(trigger.max_w(relative(0.55))).into_element();
    }
    let id = r.id.clone();
    let dropdown = matches!(r.kind, ListKind::Dropdown(_));
    let mode = if matches!(r.kind, ListKind::Wheel(_)) {
        ui::SelectMode::Wheel
    } else {
        ui::SelectMode::Auto
    };
    choice(
        ChoiceTrigger {
            row: Some(row),
            content: trigger.into_element(),
            label: r.value.clone(),
        },
        items,
        (!dropdown).then_some(&r.value),
        &r.title,
        native,
        mode,
        move |v| {
            send(
                &id,
                if dropdown {
                    ListAction::Dropdown(v)
                } else {
                    ListAction::Choose(v)
                },
            )
        },
    )
}

struct ChoiceTrigger {
    row: Option<ui::ItemElement>,
    content: AnyElement,
    label: String,
}

fn choice(
    trigger: ChoiceTrigger,
    items: &[String],
    value: Option<&String>,
    title: &str,
    native: bool,
    mode: ui::SelectMode,
    choose: impl Fn(String) + 'static,
) -> AnyElement {
    let selected = value.map(|s| SharedString::from(s.clone()));
    let open = signal(false);
    let header = trigger.row.is_none();
    let pulse = (mode == ui::SelectMode::Wheel).then(|| animated_value(0.));
    let tap = move || {
        if let Some(pulse) = pulse {
            play_tap(pulse);
        }
    };
    let wrap = |content: AnyElement| match trigger.row {
        Some(row) => row
            .opacity(move || if open.get() { 0.6_f32 } else { 1. })
            .child(view().max_w(relative(0.55)).child(content))
            .when_some(pulse, |row, pulse| row.child(tap_layer(pulse)))
            .into_element(),
        None => content,
    };
    if native {
        let current = signal(selected);
        let target = element_ref();
        let accessory = ui::native_select(
            items
                .iter()
                .map(|s| ui::SelectItem::new(s.clone(), s.clone()))
                .collect(),
        )
        .actions_only(value.is_none())
        .mode(if cfg!(target_os = "ios") {
            mode
        } else {
            ui::SelectMode::Auto
        })
        .placeholder(title.to_owned())
        .bind_content(
            #[cfg(any(target_os = "ios", target_os = "android"))]
            Some(ui::native_select::ListSelectTrigger {
                #[cfg(target_os = "android")]
                content: trigger.content,
                target,
                open,
                on_tap: pulse.map(|_| Box::new(tap) as Box<dyn Fn()>),
                label: trigger.label.clone(),
                header,
            }),
            move || current.get(),
            move |v| choose(v.to_string()),
        );
        if header {
            return accessory;
        }
        // 右侧原生按钮直接接收手势，正文轻点再请求同一按钮展开。
        return nsh_base::button()
            .accessibility_label(title.to_owned())
            .accessibility_value(Some(nsh_core::AccessibilityValue {
                text: Some(trigger.label.into()),
                ..Default::default()
            }))
            .child(wrap(accessory))
            .on_press(move || {
                if !open.get_untracked() {
                    target.command("open", nsh_core::JsonValue::Null);
                }
            })
            .into_element();
    }
    let trigger = wrap(
        view()
            .on_long_press(move || open.set(true))
            .on_press(move || {
                if !open.get_untracked() {
                    tap();
                    open.set(true);
                }
            })
            .child(trigger.content)
            .into_element(),
    );
    let mut menu = ui::dropdown_menu()
        .align(nsh_core::overlay::Align::End)
        .open(move || Some(open.get()))
        .trigger(trigger)
        .on_open_change(move |event: &nsh_longbridge::DropdownMenuEvent| {
            if let nsh_longbridge::DropdownMenuEvent::OpenChange(next, reason) = event {
                if *next
                    && !open.get_untracked()
                    && *reason == nsh_base::OpenChangeReason::TriggerPress
                {
                    tap();
                }
                open.set(*next);
            }
        });
    if let Some(value) = selected {
        let mut group = ui::dropdown_menu_radio_group()
            .value(Some(value))
            .on_change(move |v: &SharedString| choose(v.to_string()));
        for item in items {
            group = group.child(
                ui::dropdown_menu_radio_item()
                    .value(item.clone())
                    .child(item.clone()),
            );
        }
        menu = menu.child(group);
    } else {
        let choose = std::rc::Rc::new(choose);
        for item in items {
            let action = item.clone();
            let choose = choose.clone();
            menu = menu.child(
                ui::dropdown_menu_item()
                    .on_select(move || choose(action.clone()))
                    .child(item.clone()),
            );
        }
    }
    menu.into_element()
}
