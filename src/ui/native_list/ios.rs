use super::*;
use nsh_core::JsonValue;
use nsh_platform_ios::{ComponentContext, Components, NativeComponent};
use objc2::rc::Retained;
use objc2_ui_kit::UIView;
use serde_json::json;
use std::{ffi::c_void, rc::Rc};

unsafe extern "C" {
    fn nsh_table_create(
        ctx: *mut c_void,
        emit: extern "C" fn(*mut c_void, *const u8, usize),
    ) -> *mut UIView;
    fn nsh_table_update(view: &UIView, data: *const u8, len: usize);
    fn nsh_table_detach(view: &UIView);
}

struct Table {
    view: Retained<UIView>,
    _context: Box<ComponentContext>,
}

impl Drop for Table {
    fn drop(&mut self) {
        unsafe { nsh_table_detach(&self.view) }
    }
}

impl NativeComponent for Table {
    fn view(&self) -> &UIView {
        &self.view
    }

    fn set_prop(&mut self, name: &str, value: Option<&JsonValue>) {
        if name == "model"
            && let Some(v) = value
        {
            let data = v.to_string();
            unsafe { nsh_table_update(&self.view, data.as_ptr(), data.len()) }
        }
    }
}

// UIKit 只在主线程调用；detach 先清除回调再释放 Box。
extern "C" fn emit(ctx: *mut c_void, data: *const u8, len: usize) {
    let bytes = unsafe { std::slice::from_raw_parts(data, len) };
    if let Ok(event) = serde_json::from_slice(bytes) {
        unsafe { &*ctx.cast::<ComponentContext>() }.emit("action", event)
    }
}

pub(crate) fn register_ios(c: &Components) {
    c.register(
        "nsh-components/list",
        Rc::new(|ctx| {
            let mut context = Box::new(ctx);
            let view = unsafe {
                Retained::from_raw(nsh_table_create(
                    std::ptr::from_mut(&mut *context).cast(),
                    emit,
                ))
            }
            .unwrap();
            Box::new(Table {
                view,
                _context: context,
            })
        }),
    )
}

pub(super) fn table(
    model: Signal<ListModel>,
    send: impl Fn(&str, ListAction) + Copy + 'static,
) -> AnyElement {
    let revision = signal(0u32);
    let picking_color = signal(None::<String>);

    let snapshot = move || {
        let m = model.get();
        m.validate();
        let sections = m
            .sections
            .iter()
            .map(|s| {
                let rows = s
                    .rows
                    .iter()
                    .map(|r| {
                        let kind = match r.kind {
                            ListKind::Navigation => "open",
                            ListKind::Action => "press",
                            ListKind::Switch(_) => "switch",
                            ListKind::Picker(_) => "choose",
                            ListKind::Color(_) => "color",
                            ListKind::Input(false) => "input",
                            ListKind::Input(true) => "area",
                        };
                        let options = if let ListKind::Picker(ref options) = r.kind {
                            options.as_slice()
                        } else {
                            &[]
                        };
                        let swatch = match r.kind {
                            ListKind::Color(hex) => Some(hex & 0xffffff),
                            _ => None,
                        };
                        json!({
                            "id": r.id,
                            "title": r.title,
                            "subtitle": r.subtitle,
                            "value": r.value,
                            "symbol": r.symbol,
                            "kind": if m.editing { "select" } else { kind },
                            "options": options,
                            "swatch": swatch,
                            "menu": m.actions(s, r),
                            "checked": if m.editing {
                                m.selected.contains(&r.id)
                            } else {
                                r.checked || matches!(r.kind, ListKind::Switch(true))
                            },
                            "disabled": m.disabled || r.disabled || (m.editing && !r.selectable),
                            "selectable": r.selectable,
                        })
                    })
                    .collect::<Vec<_>>();
                json!({
                    "id": s.id,
                    "title": s.title,
                    "footer": s.footer,
                    "headerMenu": s.header_menu.as_ref().map(|menu| json!({
                        "title": menu.title,
                        "items": menu.items,
                        "selected": menu.selected,
                        "disabled": m.disabled,
                    })),
                    "rows": rows,
                })
            })
            .collect::<Vec<_>>();
        json!({
            "revision": revision.get(),
            "sections": sections,
            "opened": m.opened,
            "plain": m.plain,
            "dark": nsh_core::element::dark(),
            "color": nsh_core::Color::from(nsh_core::element::color(theme().primary)).0,
        })
    };

    let receive = move |e: &nsh_core::element::NativeEvent| {
        let v = &e.data;
        let Some(id) = v[0].as_str() else { return };
        match v[1].as_str().unwrap_or_default() {
            "color" => {
                picking_color.set(Some(id.to_owned()));
                return;
            }
            "headerMenu" => {
                let Some(value) = v[2].as_str() else { return };
                send(id, ListAction::HeaderMenu(value.into()));
            }
            "press" => send(id, ListAction::Press),
            "open" => send(id, ListAction::Open),
            "switch" => send(id, ListAction::Switch(v[2] == true)),
            "select" => send(id, ListAction::Select(v[2] == true)),
            "menu" => send(
                id,
                ListAction::Menu(v[2].as_str().unwrap_or_default().into()),
            ),
            "choose" => send(
                id,
                ListAction::Choose(v[2].as_str().unwrap_or_default().into()),
            ),
            "input" => send(
                id,
                ListAction::Input(v[2].as_str().unwrap_or_default().into()),
            ),
            _ => return,
        }
        revision.update(|n| *n = n.wrapping_add(1));
    };

    view()
        .flex_1()
        .child(
            native("nsh-components/list")
                .flex_1()
                .prop("model", snapshot)
                .on_native_event(receive),
        )
        .child(when(
            move || picking_color.get().is_some(),
            move || {
                let target_id = picking_color.get().unwrap_or_default();
                let id_for_read = target_id.clone();
                let id_for_write = target_id.clone();
                let title = model
                    .get_untracked()
                    .find(&target_id)
                    .map(|(_, r)| r.title.clone())
                    .unwrap_or_else(|| "选择颜色".into());
                let current_hex = move || {
                    model
                        .get()
                        .find(&id_for_read)
                        .and_then(|(_, r)| match r.kind {
                            ListKind::Color(hex) => Some(hex),
                            _ => None,
                        })
                        .unwrap_or(0x3b82f6)
                };
                ui::native_sheet()
                    .open(true)
                    .detents(vec![SheetDetent::Medium])
                    .on_open_change(move |open: &bool| {
                        if !*open {
                            picking_color.set(None);
                        }
                    })
                    .child(
                        view()
                            .flex_1()
                            .p_4()
                            .gap_3()
                            .bg(|| theme().background)
                            .text_color(|| theme().foreground)
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        text(title)
                                            .text_size(px(16.))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(
                                        ui::button()
                                            .variant(ui::ButtonVariant::Ghost)
                                            .size(ui::Size::Sm)
                                            .on_press(move |_: &_| picking_color.set(None))
                                            .child("完成"),
                                    ),
                            )
                            .child(ui::color_picker_panel(
                                move || ui::hex_to_hsla(current_hex()),
                                move |hsla| {
                                    send(&id_for_write, ListAction::Color(ui::hsla_to_hex(hsla)));
                                },
                            )),
                    )
            },
        ))
        .into_element()
}
