use super::*;
use block2::{DynBlock, RcBlock};
use nsh_core::JsonValue;
use nsh_platform_ios::{ComponentContext, Components, NativeComponent};
use objc2::rc::Retained;
use objc2_foundation::NSString;
use objc2_ui_kit::UIView;
use serde_json::json;
use std::{
    ffi::{CStr, c_char, c_void},
    rc::Rc,
};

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
    register_basic(c);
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
    delays: Option<Reactive<bool>>,
    refreshing: Signal<bool>,
    on_refresh: Option<impl Fn() + 'static>,
    feedback: RowFeedback,
) -> AnyElement {
    let revision = signal(0u32);
    let picking_color = signal(None::<(String, [f32; 4])>);

    effect(move || {
        if let Some((id, _)) = picking_color.get()
            && !model.with(|m| m.accepts(&id, &ListAction::Color(0)))
        {
            picking_color.set(None);
        }
    });

    let refreshable = on_refresh.is_some();
    // 旧机型在 Rust 侧统一反馈，关闭 table.m 的整行轻触。
    let use_impact = !ui::haptics::legacy_ios();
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
                            ListKind::Dropdown(_) => "dropdown",
                            ListKind::Wheel(_) => "wheel",
                            ListKind::Color(_) => "color",
                            ListKind::Input(false) => "input",
                            ListKind::Input(true) => "area",
                        };
                        let options = if let ListKind::Picker(options)
                        | ListKind::Dropdown(options)
                        | ListKind::Wheel(options) = &r.kind
                        {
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
                            "glyph": r.glyph,
                            "trailing": r.trailing_menu,
                            "kind": if m.editing { "select" } else { kind },
                            "options": options,
                            "swatches": r.swatches,
                            "haptics": use_impact && r.switch_haptics,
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
                        "arrow": !s.hide_header_arrow,
                        "items": menu.items,
                        "selected": menu.selected,
                        "disabled": m.disabled || m.editing,
                    })),
                    "rows": rows,
                })
            })
            .collect::<Vec<_>>();
        json!({
            "revision": revision.get(),
            "notifyActivation": feedback.0.is_some(),
            "delaysContentTouches": delays.as_ref().map(Reactive::get),
            "refreshable": refreshable && !m.disabled && !m.editing,
            "refreshing": refreshing.get(),
            "sections": sections,
            "opened": m.opened,
            "editing": m.editing,
            "plain": m.plain,
            "dark": nsh_core::element::dark(),
            "color": nsh_core::Color::from(nsh_core::element::color(theme().primary)).0,
        })
    };

    let receive = move |e: &nsh_core::element::NativeEvent| {
        let v = &e.data;
        if v == "refresh" {
            if let Some(refresh) = &on_refresh {
                refresh();
            }
            return;
        }
        let Some(id) = v[0].as_str() else { return };
        match v[1].as_str().unwrap_or_default() {
            "activate" => {
                feedback.tick();
                return;
            }
            "color" => {
                feedback.tick();
                if let Ok(rect) = serde_json::from_value(v[2].clone()) {
                    picking_color.set(Some((id.to_owned(), rect)));
                }
                return;
            }
            "dismissColor" => {
                if picking_color.with_untracked(|p| p.as_ref().is_some_and(|(key, _)| key == id)) {
                    picking_color.set(None);
                }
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
            "dropdown" => send(
                id,
                ListAction::Dropdown(v[2].as_str().unwrap_or_default().into()),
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
        .child(dynamic(move || {
            let Some((id, [x, y, w, h])) = picking_color.get() else {
                return view().absolute().into_element();
            };
            let (title, sheet) = model.with_untracked(|m| {
                let title = m
                    .find(&id)
                    .map(|(_, r)| r.title.clone())
                    .unwrap_or_default();
                (title, m.color_presentation.sheet(nsh_core::element::os()))
            });
            let close = move || picking_color.set(None);
            let panel = color::picker(model, id, title, sheet, || true, close, send);
            if sheet {
                return panel;
            }
            // UIKit 传回配件在列表容器中的实际位置，交由 Popover 自动避让边界。
            view()
                .absolute()
                .left(px(x))
                .top(px(y))
                .child(
                    ui::popover()
                        .align(nsh_core::overlay::Align::End)
                        .trigger(view().w(px(w)).h(px(h)))
                        .open(Some(true))
                        .on_open_change(move |event: &ui::PopoverEvent| {
                            if matches!(event, ui::PopoverEvent::OpenChange(false, _)) {
                                close();
                            }
                        })
                        .child(panel),
                )
                .into_element()
        }))
        .into_element()
}

unsafe extern "C" {
    fn nsh_basic_menu_create(callback: &DynBlock<dyn Fn(*const c_char)>) -> *mut UIView;
    fn nsh_basic_menu_update(view: &UIView, items: &NSString);
    fn nsh_basic_menu_detach(view: &UIView);
    fn nsh_basic_selection_create() -> *mut UIView;
    fn nsh_basic_selection_update(view: &UIView, selected: bool, rgba: u32);
}

struct RowMenu(Retained<UIView>);

impl NativeComponent for RowMenu {
    fn view(&self) -> &UIView {
        &self.0
    }
    fn set_prop(&mut self, name: &str, value: Option<&JsonValue>) {
        if name == "actions" {
            let items = value.map_or_else(|| "[]".into(), JsonValue::to_string);
            unsafe { nsh_basic_menu_update(&self.0, &NSString::from_str(&items)) }
        }
    }
}

impl Drop for RowMenu {
    fn drop(&mut self) {
        unsafe { nsh_basic_menu_detach(&self.0) }
    }
}

struct Selection(Retained<UIView>);

impl NativeComponent for Selection {
    fn view(&self) -> &UIView {
        &self.0
    }
    fn set_prop(&mut self, name: &str, value: Option<&JsonValue>) {
        if name == "color" {
            let rgba = value.and_then(JsonValue::as_u64);
            unsafe {
                nsh_basic_selection_update(&self.0, rgba.is_some(), rgba.unwrap_or_default() as u32)
            }
        }
    }
}

impl Drop for Selection {
    fn drop(&mut self) {
        unsafe { nsh_basic_selection_update(&self.0, false, 0) }
    }
}

fn register_basic(c: &Components) {
    c.register(
        "nsh-components/list-menu",
        Rc::new(|ctx| {
            let callback = RcBlock::new(move |title: *const c_char| {
                // UIKit 在主线程调用，返回前复制操作标题。
                if !title.is_null() {
                    ctx.emit(
                        "menu",
                        JsonValue::from(
                            unsafe { CStr::from_ptr(title) }.to_string_lossy().as_ref(),
                        ),
                    );
                }
            });
            let view = unsafe { Retained::from_raw(nsh_basic_menu_create(&callback)) }.unwrap();
            Box::new(RowMenu(view))
        }),
    );
    c.register(
        "nsh-components/list-selection",
        Rc::new(|_| {
            let view = unsafe { Retained::from_raw(nsh_basic_selection_create()) }.unwrap();
            Box::new(Selection(view))
        }),
    );
}

pub(super) fn row_menu(
    actions: &[String],
    id: String,
    send: impl Fn(&str, ListAction) + 'static,
) -> impl IntoElement {
    native("nsh-components/list-menu")
        .absolute()
        .size(px(0.))
        .prop("actions", json!(actions))
        .on_native_event(move |e: &nsh_core::element::NativeEvent| {
            if let Some(action) = e.data.as_str() {
                send(&id, ListAction::Menu(action.into()));
            }
        })
}

pub(super) fn selection(selected: impl Fn() -> bool + 'static) -> impl IntoElement {
    native("nsh-components/list-selection")
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .prop("color", move || {
            if selected() {
                let color = theme().card_foreground.opacity(0.14);
                JsonValue::from(nsh_core::Color::from(nsh_core::element::color(color)).0)
            } else {
                JsonValue::Null
            }
        })
}
