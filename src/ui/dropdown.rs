//! 数据驱动的操作菜单。菜单项由宿主管理，选择后只返回稳定 ID。
use crate::{theme::theme, ui};
pub use nsh_base::MenuButtonItem as DropdownItem;
use nsh_core::{overlay::Align, prelude::*};

#[derive(Clone, Debug, PartialEq, Props)]
pub struct DropdownProps {
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub items: Prop<Vec<DropdownItem>>,
    /// 移动端默认使用系统菜单，桌面和 Web 使用 Basic。
    #[prop(default = true)]
    pub native: Prop<bool>,
    /// 使用主色文字与双箭头，和菜单的渲染方式独立。
    #[prop(default)]
    pub native_trigger: Prop<bool>,
    #[prop(default = true)]
    pub trigger_arrow: Prop<bool>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// 自定义触发器内容。label 仍用作原生按钮的无障碍名称。
    pub trigger: Prop<Option<Slot>>,
    #[prop(default)]
    pub placement: Prop<Placement>,
    /// 移动端默认相对触发器居中，桌面端默认靠尾部。
    #[prop(default = default_align())]
    pub align: Prop<Align>,
    /// Basic 菜单的最大高度。长列表使用可滚动的容器。
    #[prop(default = px(360.))]
    pub max_height: Prop<Points>,
    /// Basic 菜单将勾选标记放在文字前。
    #[prop(default)]
    pub check_start: Prop<bool>,
    /// Basic 菜单在勾选或单选后是否关闭。
    #[prop(default = true)]
    pub close_on_check: Prop<bool>,
}

fn mobile_menu() -> bool {
    use nsh_core::platform::Os;
    matches!(nsh_core::element::try_os(), Some(Os::Ios | Os::Android))
}

fn default_align() -> Align {
    if mobile_menu() {
        Align::Center
    } else {
        Align::End
    }
}

#[derive(Clone, Debug, PartialEq, Event)]
pub enum DropdownEvent {
    #[args(id)]
    Select(SharedString),
}

fn available(items: &[DropdownItem], id: &str) -> bool {
    items.iter().any(|item| {
        !item.disabled
            && if item.items.is_empty() {
                !id.is_empty() && item.id.as_str() == id
            } else {
                available(&item.items, id)
            }
    })
}

fn entries(
    items: &[DropdownItem],
    single: bool,
    parent_disabled: bool,
    close: bool,
    select: impl Fn(SharedString) + Copy + 'static,
) -> AnyElement {
    let mut rows = view();
    for (index, item) in items.iter().enumerate() {
        let disabled = parent_disabled || item.disabled;
        let icon = item.svg.as_ref().map(|markup| {
            svg(nsh_core::element::ImageSrc::svg_markup(markup))
                .size(px(16.))
                .flex_shrink_0()
                .accessibility_elements_hidden(true)
        });
        let id = item.id.clone();
        let label = item.label.clone();
        if !item.items.is_empty() {
            let children = entries(&item.items, item.single_selection, disabled, close, select);
            if item.inline {
                if index > 0 {
                    // 上游分隔线默认向两侧延伸到浮层边缘，负边距会撑宽滚动内容。
                    rows = rows.child(ui::dropdown_menu_separator().mx(px(0.)));
                }
                if !label.is_empty() {
                    rows = rows.child(ui::dropdown_menu_label().child(label));
                }
                rows = rows.child(children);
            } else {
                rows = rows.child(
                    ui::dropdown_menu_sub()
                        .disabled(disabled)
                        .trigger(
                            ui::dropdown_menu_sub_trigger()
                                .when_some(icon, |v, icon| v.child(icon))
                                .child(label),
                        )
                        .child(children),
                );
            }
        } else if single {
            rows = rows.child(
                ui::dropdown_menu_radio_item()
                    .disabled(disabled)
                    .close_on_select(close)
                    .value(id)
                    .when_some(icon, |v, icon| v.child(icon))
                    .child(label),
            );
        } else if let Some(checked) = item.checked {
            rows = rows.child(
                ui::dropdown_menu_checkbox_item()
                    .disabled(disabled)
                    .checked(checked)
                    .close_on_select(close)
                    .on_change(move |_: &bool| select(id.clone()))
                    .when_some(icon, |v, icon| v.child(icon))
                    .child(label),
            );
        } else {
            rows = rows.child(
                ui::dropdown_menu_item()
                    .disabled(disabled)
                    .when(item.destructive, |v| {
                        v.variant(ui::MenuItemVariant::Destructive)
                    })
                    .on_select(move || select(id.clone()))
                    .when_some(icon, |v, icon| v.child(icon))
                    .child(label)
                    .when_some(item.subtitle.clone(), |v, hint| {
                        v.child(ui::dropdown_menu_shortcut().child(hint))
                    }),
            );
        }
    }
    if single {
        let value = items
            .iter()
            .find(|i| i.checked == Some(true))
            .map(|i| i.id.clone());
        return ui::dropdown_menu_radio_group()
            .value(value)
            .on_change(move |id: &SharedString| select(id.clone()))
            .child(rows)
            .into_element();
    }
    rows.into_element()
}

#[component]
pub fn Dropdown(props: DropdownProps, cx: Scope<DropdownEvent>) -> impl IntoElement {
    let items = props.items;
    let label = props.label;
    let disabled = computed(move || props.disabled.get() || items.with(|v| v.is_empty()));
    let select = move |id: SharedString| {
        if !disabled.get_untracked() && items.with_untracked(|v| available(v, &id)) {
            cx.emit(DropdownEvent::Select(id));
        }
    };
    let open = signal(false);
    effect(move || {
        if disabled.get() {
            open.set(false);
        }
    });
    dynamic(move || {
        let minimal = props.native_trigger.get();
        let trigger = view()
            .opacity(move || {
                if disabled.get() {
                    0.45_f32
                } else if open.get() {
                    0.6
                } else {
                    1.
                }
            })
            .child(if props.trigger.get().is_some() {
                props.trigger.place(|slot| slot).into_element()
            } else {
                view()
                    .flex_row()
                    .min_h(px(40.))
                    .items_center()
                    .justify_center()
                    .gap_1()
                    .when(minimal, |v| v.text_color(|| theme().primary))
                    .when(!minimal, |v| {
                        v.px_3()
                            .rounded(|| theme().radius)
                            .border_1()
                            .border_color(|| theme().input)
                            .bg(|| theme().background)
                            .text_color(|| theme().foreground)
                    })
                    .child(
                        text(move || label.get())
                            .text_size(px(16.))
                            .flex_shrink(1.)
                            .truncate(),
                    )
                    .when(props.trigger_arrow.get(), |v| {
                        v.child(
                            ui::icon()
                                .name(if minimal {
                                    ui::IconName::ChevronsUpDown
                                } else {
                                    ui::IconName::ChevronDown
                                })
                                .size(ui::Size::Sm)
                                .text_color(move || {
                                    if minimal {
                                        theme().primary
                                    } else {
                                        theme().muted_foreground
                                    }
                                }),
                        )
                    })
                    .into_element()
            });
        if disabled.get() {
            return trigger.disabled(true).into_element();
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        if props.native.get() {
            return menu_anchor(
                trigger,
                open,
                {
                    let props = props.clone();
                    move || native_menu(&props)
                },
                select,
            );
        }
        let menu = ui::dropdown_menu()
            .trigger(trigger.on_long_press(move || open.set(true)))
            .placement(props.placement)
            .align(props.align)
            .content_style(move |s| {
                s.min_w(move || px(200.).min(nsh_core::element::window().width - px(24.)))
            })
            .open(move || Some(open.get()))
            .on_open_change(move |e: &ui::DropdownMenuEvent| {
                if let ui::DropdownMenuEvent::OpenChange(next, _) = e {
                    open.set(*next);
                }
            })
            .child(dynamic(move || {
                let rows = items.get();
                // 外层菜单按可用空间收缩，内层限制调用方指定的高度。
                ui::menu_scroll()
                    .bounces(mobile_menu())
                    .max_h(props.max_height.get())
                    .child(entries(
                        &rows,
                        false,
                        false,
                        props.close_on_check.get(),
                        select,
                    ))
            }));
        crate::theme::theme_scope()
            .tokens(
                crate::theme::ScopeTokens::new()
                    .set("menu-presentation", 1)
                    .set("menu-item-check-side", i32::from(props.check_start.get())),
            )
            .child(menu)
            .into_element()
    })
}

// MenuButton 根据触发器所在的屏幕半区选择左右边缘。所有层级改用
// NativeSelect 的 PopupWindow，让分组、图标和子菜单也遵循相同的对齐设置。
#[cfg(target_os = "android")]
fn native_menu(props: &DropdownProps) -> nsh_core::JsonValue {
    use serde_json::json;
    fn level(items: &[DropdownItem], radio: bool, disabled: bool) -> Vec<nsh_core::JsonValue> {
        let mut rows = Vec::new();
        let mut after_section = false;
        for item in items {
            let disabled = disabled || item.disabled;
            if item.inline && !item.items.is_empty() {
                let mut group = level(&item.items, item.single_selection, disabled);
                if let Some(first) = group.first_mut() {
                    first["divider"] = json!(!rows.is_empty());
                    first["group"] = json!(item.label.as_str());
                }
                rows.extend(group);
                after_section = true;
            } else {
                rows.push(json!({
                    "id": item.id.as_str(), "label": item.label.as_str(),
                    "svg": item.svg.as_deref(), "divider": after_section,
                    "checked": item.checked, "radio": radio, "disabled": disabled,
                    "destructive": item.destructive,
                    "children": level(&item.items, item.single_selection, disabled),
                }));
                after_section = false;
            }
        }
        rows
    }
    let mut state = menu_state(props);
    state["items"] = props.items.with(|items| level(items, false, false).into());
    state
}

#[cfg(target_os = "ios")]
fn native_menu(props: &DropdownProps) -> nsh_core::JsonValue {
    fn entry(item: &DropdownItem) -> nsh_core::JsonValue {
        serde_json::json!({
            "id": item.id.as_str(), "label": item.label.as_str(),
            "icon": item.icon.as_deref(), "subtitle": item.subtitle.as_deref(),
            "checked": item.checked, "disabled": item.disabled,
            "destructive": item.destructive, "inline": item.inline,
            "single": item.single_selection,
            "items": item.items.iter().map(entry).collect::<Vec<_>>(),
        })
    }
    let mut state = menu_state(props);
    state["actions"] = props.items.with(|items| items.iter().map(entry).collect());
    state
}

#[cfg(any(target_os = "ios", target_os = "android"))]
fn menu_state(props: &DropdownProps) -> nsh_core::JsonValue {
    let rgba = |c| nsh_core::Color::from(nsh_core::element::color(c)).0;
    let align = match props.align.get() {
        Align::Start => "start",
        Align::Center => "center",
        Align::End => "end",
    };
    serde_json::json!({
        "mode": "Dropdown", "actionsOnly": true,
        "title": props.label.get().as_str(), "align": align,
        "color": rgba(theme().primary), "foreground": rgba(theme().card_foreground),
        "background": rgba(theme().card), "danger": rgba(theme().destructive),
    })
}

// 复用 NativeSelect 的原生按钮与显隐事件。UIKit 展开前会结束窗口编辑，
// 也会在 iOS 26 提起自定义触发器，避免透明按钮的文字留在菜单下方。
#[cfg(any(target_os = "ios", target_os = "android"))]
fn menu_anchor(
    trigger: View,
    open: Signal<bool>,
    state: impl Fn() -> nsh_core::JsonValue + 'static,
    select: impl Fn(SharedString) + 'static,
) -> AnyElement {
    let anchor = native("nsh-components/select")
        .absolute()
        .inset_0()
        .prop("state", state)
        .on_native_event(
            move |e: &nsh_core::element::NativeEvent| match e.name.as_ref() {
                "open" => open.set(e.data == true),
                "change" => {
                    if let Some(id) = e.data.as_str() {
                        select(id.to_owned().into());
                    }
                }
                _ => {}
            },
        );
    view().child(trigger).child(anchor).into_element()
}
