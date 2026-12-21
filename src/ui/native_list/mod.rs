//! 受控分组列表（`NativeList`）。行 ID 在列表内全局唯一，分组 ID 在同级唯一。
//! iOS 默认使用 UIKit `UICollectionView List`（含原生导航高亮转场）；
//! Android、桌面端及 `basic = true` 使用遵循 `nsh-longbridge` 视觉风格的共享分组列表。

use crate::{theme::theme, ui};
use nsh_core::prelude::*;
use std::collections::BTreeSet;
use ui::ScrollTouchExt;

mod color;
pub use color::ListColorPresentation;

#[cfg(target_os = "ios")]
mod ios;
#[cfg(target_os = "ios")]
pub(crate) use ios::register_ios;

/// 列表事件。仅 HeaderMenu 回调使用分组 ID，其余事件使用行 ID。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListAction {
    Press,
    Open,
    Select(bool),
    Switch(bool),
    Choose(String),
    /// 无选中状态的下拉操作，与长按菜单独立。
    Dropdown(String),
    Color(u32),
    Menu(String),
    HeaderMenu(String),
    Input(String),
}

/// 列表行类型。
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum ListKind {
    #[default]
    Action,
    Navigation,
    Switch(bool),
    Picker(Vec<String>),
    Dropdown(Vec<String>),
    Wheel(Vec<String>),
    Color(u32),
    Input(bool),
}

/// 单行模型。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListRow {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub value: String,
    pub symbol: String,
    pub kind: ListKind,
    pub disabled: bool,
    pub selectable: bool,
    pub checked: bool,
    pub switch_haptics: bool,
    pub menu: Option<Vec<String>>,
}

impl Default for ListRow {
    fn default() -> Self {
        Self {
            id: String::new(),
            title: String::new(),
            subtitle: String::new(),
            value: String::new(),
            symbol: String::new(),
            kind: ListKind::default(),
            disabled: false,
            selectable: false,
            checked: false,
            switch_haptics: true,
            menu: None,
        }
    }
}

fn labels(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

macro_rules! menu_builder {
    () => {
        pub fn menu(mut self, items: &[&str]) -> Self {
            self.menu = Some(labels(items));
            self
        }
    };
}

impl ListRow {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            selectable: true,
            ..Self::default()
        }
    }

    pub fn navigation(mut self) -> Self {
        self.kind = ListKind::Navigation;
        self
    }

    pub fn switch(mut self, v: bool) -> Self {
        self.kind = ListKind::Switch(v);
        self
    }

    /// 点按开关行的触觉反馈。直接拨动 UISwitch 时由系统处理。
    pub fn switch_haptics(mut self, enabled: bool) -> Self {
        self.switch_haptics = enabled;
        self
    }

    pub fn input(mut self, v: &str, multiline: bool) -> Self {
        self.kind = ListKind::Input(multiline);
        self.value = v.into();
        self.selectable = false;
        self
    }

    pub fn picker(mut self, items: &[&str], value: &str) -> Self {
        self.kind = ListKind::Picker(labels(items));
        self.value = value.into();
        self
    }

    /// 下拉操作只发出 Dropdown 事件，value 可用作固定的入口文案。
    pub fn dropdown(mut self, items: &[&str]) -> Self {
        self.kind = ListKind::Dropdown(labels(items));
        self
    }

    /// iOS 使用低位滚轮，其他平台使用单选菜单。
    pub fn wheel(mut self, items: &[&str], value: &str) -> Self {
        self.kind = ListKind::Wheel(labels(items));
        self.value = value.into();
        self
    }

    /// 颜色选择行：以 24 位 RGB 展示当前颜色并结合 `ColorPicker` 选色。
    pub fn color(mut self, hex: u32) -> Self {
        let rgb24 = hex & 0xffffff;
        self.kind = ListKind::Color(rgb24);
        self.value = format!("#{rgb24:06x}");
        self
    }

    pub fn value(mut self, s: impl Into<String>) -> Self {
        self.value = s.into();
        self
    }

    pub fn subtitle(mut self, s: &str) -> Self {
        self.subtitle = s.into();
        self
    }

    pub fn symbol(mut self, s: &str) -> Self {
        self.symbol = s.into();
        self
    }

    pub fn disabled(mut self, v: bool) -> Self {
        self.disabled = v;
        self
    }

    pub fn selectable(mut self, v: bool) -> Self {
        self.selectable = v;
        self
    }

    menu_builder!();
}

/// 分组标题尾部的单选菜单。选中值由调用方更新。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListHeaderMenu {
    pub title: String,
    pub items: Vec<String>,
    pub selected: String,
}

/// 分组模型。
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ListSection {
    pub id: String,
    pub title: String,
    pub footer: String,
    pub header_menu: Option<ListHeaderMenu>,
    pub rows: Vec<ListRow>,
    pub menu: Option<Vec<String>>,
}

impl ListSection {
    pub fn new(id: &str, title: &str) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            ..Self::default()
        }
    }

    pub fn row(mut self, r: ListRow) -> Self {
        self.rows.push(r);
        self
    }

    /// 设置标题右侧的菜单，独立于行长按菜单。选项为空时不显示。
    pub fn header_menu(mut self, title: &str, items: &[&str], selected: &str) -> Self {
        self.header_menu = (!items.is_empty()).then(|| ListHeaderMenu {
            title: title.into(),
            items: labels(items),
            selected: selected.into(),
        });
        self
    }

    pub fn footer(mut self, s: &str) -> Self {
        self.footer = s.into();
        self
    }

    menu_builder!();
}

/// 完整列表受控模型。
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ListModel {
    pub sections: Vec<ListSection>,
    pub menu: Option<Vec<String>>,
    pub selected: BTreeSet<String>,
    pub editing: bool,
    pub disabled: bool,
    /// 宿主接受导航请求后设置，返回或拒绝时清空。
    pub opened: Option<String>,
    pub plain: bool,
    pub square_selection: bool,
    pub color_presentation: ListColorPresentation,
}

impl ListModel {
    menu_builder!();

    pub fn section(mut self, s: ListSection) -> Self {
        self.sections.push(s);
        self
    }

    pub fn row_mut(&mut self, id: &str) -> Option<&mut ListRow> {
        self.sections
            .iter_mut()
            .flat_map(|s| &mut s.rows)
            .find(|r| r.id == id)
    }

    fn find(&self, id: &str) -> Option<(&ListSection, &ListRow)> {
        self.sections
            .iter()
            .find_map(|s| s.rows.iter().find(|r| r.id == id).map(|r| (s, r)))
    }

    fn actions<'a>(&'a self, s: &'a ListSection, r: &'a ListRow) -> &'a [String] {
        // 表单控件保留自身的长按交互，只响应行上显式指定的菜单。
        if matches!(
            r.kind,
            ListKind::Input(_) | ListKind::Picker(_) | ListKind::Dropdown(_) | ListKind::Wheel(_)
        ) {
            return r.menu.as_deref().unwrap_or_default();
        }
        r.menu
            .as_ref()
            .or(s.menu.as_ref())
            .or(self.menu.as_ref())
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    pub fn press(&self, id: &str) -> Option<ListAction> {
        let (_, r) = self.find(id)?;
        if self.disabled || r.disabled {
            return None;
        }
        if self.editing {
            return r
                .selectable
                .then(|| ListAction::Select(!self.selected.contains(id)));
        }
        match r.kind {
            ListKind::Action => Some(ListAction::Press),
            ListKind::Navigation => self.opened.is_none().then_some(ListAction::Open),
            ListKind::Switch(v) => Some(ListAction::Switch(!v)),
            _ => None,
        }
    }

    pub fn accepts(&self, id: &str, a: &ListAction) -> bool {
        if let ListAction::HeaderMenu(value) = a {
            return !self.disabled
                && !self.editing
                && self
                    .sections
                    .iter()
                    .find(|s| s.id == id)
                    .and_then(|s| s.header_menu.as_ref())
                    .is_some_and(|menu| menu.items.contains(value));
        }
        let Some((s, r)) = self.find(id) else {
            return false;
        };
        if self.disabled || r.disabled {
            return false;
        }
        match a {
            ListAction::Menu(v) => !self.editing && self.actions(s, r).contains(v),
            ListAction::Choose(v) => {
                !self.editing
                    && matches!(&r.kind, ListKind::Picker(items) | ListKind::Wheel(items) if items.contains(v))
            }
            ListAction::Dropdown(v) => {
                !self.editing && matches!(&r.kind, ListKind::Dropdown(items) if items.contains(v))
            }
            ListAction::Color(_) => !self.editing && matches!(r.kind, ListKind::Color(_)),
            ListAction::Input(_) => !self.editing && matches!(r.kind, ListKind::Input(_)),
            _ => self.press(id).as_ref() == Some(a),
        }
    }

    fn validate(&self) {
        let mut sections = BTreeSet::new();
        let mut rows = BTreeSet::new();
        for s in &self.sections {
            assert!(sections.insert(&s.id), "重复分组 ID {}", s.id);
            for r in &s.rows {
                assert!(rows.insert(&r.id), "重复行 ID {}", r.id);
            }
        }
    }
}

type RefreshTask = std::pin::Pin<Box<dyn Future<Output = ()>>>;

/// 可选的滚动行为。默认沿用系统触摸延迟，不启用下拉刷新。
#[derive(Default)]
pub struct NativeListOptions {
    delays: Option<Reactive<bool>>,
    refresh: Option<Box<dyn Fn() -> RefreshTask>>,
}

impl NativeListOptions {
    /// iOS 上设为 false 可让按下反馈更早出现，起手拖动时也可能高亮。
    pub fn delays_content_touches(mut self, delays: impl IntoReactive<bool>) -> Self {
        self.delays = Some(delays.into_reactive());
        self
    }

    /// 下拉时运行异步任务。任务结束自动收起指示器，执行期间忽略重复请求。
    pub fn on_refresh<F: Future<Output = ()> + 'static>(
        mut self,
        refresh: impl Fn() -> F + 'static,
    ) -> Self {
        self.refresh = Some(Box::new(move || Box::pin(refresh())));
        self
    }
}

/// iOS 默认使用 UIKit `UICollectionView List`。`basic` 为 `true` 或非 iOS 平台使用遵循 `nsh-longbridge` 风格的共享分组布局。
pub fn native_list(
    model: Signal<ListModel>,
    basic: bool,
    on: impl Fn(&str, ListAction) + Copy + 'static,
) -> AnyElement {
    native_list_with_options(model, basic, NativeListOptions::default(), on)
}

/// 带触摸和下拉刷新选项的受控列表，行事件与 `native_list` 相同。
pub fn native_list_with_options(
    model: Signal<ListModel>,
    basic: bool,
    options: NativeListOptions,
    on: impl Fn(&str, ListAction) + Copy + 'static,
) -> AnyElement {
    let NativeListOptions { delays, refresh } = options;
    let refreshing = signal(false);
    let on_refresh = refresh.map(|refresh| {
        move || {
            if refreshing.get_untracked() {
                return;
            }
            // 共享滚动容器在松手时已显示指示器。即使任务同步结束或请求过期，
            // 也要让开始和结束分属两帧，以便平台收到关闭指令。
            refreshing.set(true);
            let task = model
                .with_untracked(|m| !m.disabled && !m.editing)
                .then(&refresh);
            spawn(async move {
                let _ = next_frame().await;
                if let Some(task) = task {
                    task.await;
                }
                refreshing.set(false);
            });
        }
    });
    let send = move |id: &str, a: ListAction| {
        if model.with_untracked(|m| m.accepts(id, &a)) {
            if (basic || !cfg!(target_os = "ios"))
                && matches!(a, ListAction::Switch(_))
                && model.with_untracked(|m| m.find(id).is_some_and(|(_, r)| r.switch_haptics))
            {
                #[cfg(target_os = "ios")]
                haptic(Haptic::Impact(HapticImpact::Light));
                #[cfg(not(target_os = "ios"))]
                haptic(Haptic::Selection);
            }
            on(id, a);
        }
    };
    #[cfg(target_os = "ios")]
    if !basic {
        return ios::table(model, send, delays, refreshing, on_refresh);
    }
    // 输入与取色时避免整树重建导致丢失焦点或关闭弹窗。
    let structure = computed(move || {
        let mut m = model.get();
        m.validate();
        for r in m.sections.iter_mut().flat_map(|s| &mut s.rows) {
            if matches!(r.kind, ListKind::Input(_)) {
                r.value.clear();
            } else if let ListKind::Color(_) = r.kind {
                r.kind = ListKind::Color(0);
                r.value.clear();
            }
        }
        m
    });
    let mut list = scroll();
    if let Some(delays) = delays {
        list = list.delays_content_touches(delays);
    }
    if let Some(refresh) = on_refresh {
        list = list
            .refreshing(refreshing)
            .on_refresh(move |_: &()| refresh());
    }
    list.flex_1()
        .child(dynamic(move || {
            let m = structure.get();
            let mut body = view().gap_4().p_3();
            for s in &m.sections {
                let mut card = view()
                    .bg(|| theme().card)
                    .text_color(|| theme().card_foreground)
                    .border_1()
                    .border_color(|| theme().border)
                    .when(!m.plain, |v| v.rounded(px(12.)).overflow_hidden());
                let total = s.rows.len();
                for (row_idx, r) in s.rows.iter().enumerate() {
                    let disabled = m.disabled || r.disabled;
                    let mut label = view()
                        .flex_1()
                        .min_w(px(0.))
                        .gap(px(2.))
                        .child(text(r.title.clone()).text_size(px(14.)));
                    if !r.subtitle.is_empty() {
                        label = label.child(
                            text(r.subtitle.clone())
                                .text_color(|| theme().muted_foreground)
                                .text_size(px(12.)),
                        );
                    }
                    let mut row = view()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .px_3()
                        .py_2()
                        .min_h(px(44.))
                        .when(row_idx + 1 < total, |v| {
                            v.border_b_1().border_color(|| theme().border)
                        })
                        .when(disabled, |v| v.opacity(0.45_f32));
                    if m.editing && r.selectable {
                        let selected = m.selected.contains(&r.id);
                        let box_view = view()
                            .size(px(20.))
                            .items_center()
                            .justify_center()
                            .border_1()
                            .when(m.square_selection, |v| v.rounded(px(5.)))
                            .when(!m.square_selection, |v| v.rounded_full())
                            .border_color(move || {
                                if selected {
                                    theme().primary
                                } else {
                                    theme().input
                                }
                            })
                            .bg(move || {
                                if selected {
                                    theme().primary
                                } else {
                                    AdaptiveColor::TRANSPARENT
                                }
                            })
                            .when(selected, |v| {
                                v.child(
                                    ui::icon()
                                        .name(ui::IconName::Check)
                                        .size(ui::Size::Xs)
                                        .text_color(|| theme().primary_foreground),
                                )
                            });
                        row = row.child(box_view);
                    }
                    row = row.child(label);
                    let id = r.id.clone();
                    if !m.editing {
                        match &r.kind {
                            ListKind::Input(multi) => {
                                let key = id.clone();
                                if *multi {
                                    row = row.child(
                                        ui::textarea()
                                            .flex_1()
                                            .disabled(disabled)
                                            .value(move || {
                                                Some(SharedString::from(
                                                    model
                                                        .get()
                                                        .find(&key)
                                                        .map(|(_, r)| r.value.clone())
                                                        .unwrap_or_default(),
                                                ))
                                            })
                                            .on_change(move |v: &String| {
                                                send(&id, ListAction::Input(v.clone()));
                                            }),
                                    );
                                } else {
                                    row = row.child(
                                        ui::input()
                                            .flex_1()
                                            .size(ui::Size::Sm)
                                            .disabled(disabled)
                                            .value(move || {
                                                Some(SharedString::from(
                                                    model
                                                        .get()
                                                        .find(&key)
                                                        .map(|(_, r)| r.value.clone())
                                                        .unwrap_or_default(),
                                                ))
                                            })
                                            .on_change(move |v: &String| {
                                                send(&id, ListAction::Input(v.clone()));
                                            }),
                                    );
                                }
                            }
                            ListKind::Switch(v) => {
                                row = row.child(
                                    ui::switch()
                                        .checked(*v)
                                        .disabled(disabled)
                                        .accessibility_label(r.title.clone())
                                        .on_change(move |v: &bool| {
                                            send(&id, ListAction::Switch(*v));
                                        }),
                                );
                            }
                            ListKind::Color(_) => {
                                let key_bg = id.clone();
                                let key_text = id.clone();
                                let open = signal(false);
                                let sheet = m.color_presentation.sheet(false);
                                let title = r.title.clone();
                                let read_hex = move |key: &str| color::hex(model, key);
                                let trigger = ui::button()
                                    .variant(ui::ButtonVariant::Outline)
                                    .size(ui::Size::Sm)
                                    .disabled(disabled)
                                    .child(
                                        view()
                                            .flex_row()
                                            .items_center()
                                            .gap_2()
                                            .child(
                                                view()
                                                    .size(px(14.))
                                                    .rounded_full()
                                                    .border_1()
                                                    .border_color(|| theme().border)
                                                    .bg(move || {
                                                        AdaptiveColor::from(rgb(read_hex(&key_bg)))
                                                    }),
                                            )
                                            .child(text(move || {
                                                format!("#{:06x}", read_hex(&key_text))
                                            })),
                                    );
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
                                row = if sheet {
                                    row.child(trigger.on_press(move |_: &_| open.set(true)))
                                        .child(when(open, panel))
                                } else {
                                    row.child(ui::popover().trigger(trigger).child(panel()))
                                };
                            }
                            ListKind::Picker(_) | ListKind::Dropdown(_) | ListKind::Wheel(_) => {}
                            _ => {
                                if !r.value.is_empty() {
                                    row = row.child(
                                        text(r.value.clone())
                                            .text_size(px(13.))
                                            .text_color(|| theme().muted_foreground),
                                    );
                                }
                                if r.checked {
                                    row = row.child(
                                        ui::icon()
                                            .name(ui::IconName::Check)
                                            .size(ui::Size::Sm)
                                            .text_color(|| theme().primary),
                                    );
                                } else if r.kind == ListKind::Navigation {
                                    row = row.child(
                                        ui::icon()
                                            .name(ui::IconName::ChevronRight)
                                            .size(ui::Size::Sm)
                                            .text_color(|| theme().muted_foreground),
                                    );
                                }
                            }
                        }
                    }
                    let mut content = if !m.editing
                        && let ListKind::Picker(items)
                        | ListKind::Dropdown(items)
                        | ListKind::Wheel(items) = &r.kind
                    {
                        choice_row(row, r, items, disabled, send)
                    } else if let Some(a) = m.press(&r.id) {
                        let key = r.id.clone();
                        nsh_base::button()
                            .hover(|v| v.bg(|| theme().accent))
                            .active(|v| v.opacity(0.7_f32))
                            .focus_visible(|v| v.border_2().border_color(|| theme().ring))
                            .on_press(move || send(&key, a.clone()))
                            .child(row)
                            .into_element()
                    } else {
                        row.into_element()
                    };
                    let actions = m.actions(s, r);
                    if !m.editing && !disabled && !actions.is_empty() {
                        let mut menu = ui::context_menu().trigger(content);
                        for action in actions {
                            let value = action.clone();
                            let key = r.id.clone();
                            menu = menu.child(
                                ui::dropdown_menu_item()
                                    .on_select(move || {
                                        send(&key, ListAction::Menu(value.clone()));
                                    })
                                    .child(action.clone()),
                            );
                        }
                        content = menu.into_element();
                    }
                    card = card.child(content);
                }
                if !s.title.is_empty() || s.header_menu.is_some() {
                    let title = text(s.title.clone())
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(|| theme().muted_foreground);
                    let mut header = view().flex_row().items_center().px_1().child(title);
                    if let Some(menu) = &s.header_menu {
                        let id = s.id.clone();
                        let mut group = ui::dropdown_menu_radio_group()
                            .value(Some(SharedString::from(menu.selected.clone())))
                            .on_change(move |item: &SharedString| {
                                send(&id, ListAction::HeaderMenu(item.to_string()));
                            });
                        for item in &menu.items {
                            group = group.child(
                                ui::dropdown_menu_radio_item()
                                    .value(item.clone())
                                    .child(item.clone()),
                            );
                        }
                        header = header.child(
                            ui::dropdown_menu()
                                .trigger(
                                    ui::button()
                                        .variant(ui::ButtonVariant::Ghost)
                                        .size(ui::Size::Sm)
                                        .disabled(m.disabled || m.editing)
                                        .icon_end(ui::IconName::ChevronsUpDown)
                                        .child(menu.title.clone()),
                                )
                                .child(group),
                        );
                    }
                    body = body.child(header);
                }
                body = body.child(card);
                if !s.footer.is_empty() {
                    body = body.child(
                        text(s.footer.clone())
                            .px_1()
                            .text_size(px(12.))
                            .text_color(|| theme().muted_foreground),
                    );
                }
            }
            body
        }))
        .into_element()
}

fn choice_row(
    row: View,
    r: &ListRow,
    items: &[String],
    disabled: bool,
    send: impl Fn(&str, ListAction) + Copy + 'static,
) -> AnyElement {
    let disabled = disabled || items.is_empty();
    let row = row
        .child(
            text(r.value.clone())
                .text_size(px(14.))
                .text_color(|| theme().primary),
        )
        .child(
            ui::icon()
                .name(ui::IconName::ChevronsUpDown)
                .size(ui::Size::Xs)
                .text_color(|| theme().primary),
        );
    if disabled {
        return row.into_element();
    }
    let id = r.id.clone();
    let value = SharedString::from(r.value.clone());
    #[cfg(target_os = "ios")]
    if matches!(r.kind, ListKind::Wheel(_)) {
        let current = signal(value);
        return ui::native_select(
            items
                .iter()
                .map(|s| ui::SelectItem::new(s.clone(), s.clone()))
                .collect(),
        )
        .mode(ui::SelectMode::Wheel)
        .placeholder(format!("选择{}", r.title))
        .bind_content(
            Some(row.into_element()),
            move || Some(current.get()),
            move |v| send(&id, ListAction::Choose(v.to_string())),
        );
    }
    let open = signal(false);
    let mut menu = ui::dropdown_menu()
        .trigger(row.opacity(move || if open.get() { 0.6_f32 } else { 1. }))
        .on_open_change(move |event: &nsh_longbridge::DropdownMenuEvent| {
            if let nsh_longbridge::DropdownMenuEvent::OpenChange(next, _) = event {
                open.set(*next);
            }
        });
    if matches!(r.kind, ListKind::Dropdown(_)) {
        for item in items {
            let key = id.clone();
            let action = item.clone();
            menu = menu.child(
                ui::dropdown_menu_item()
                    .on_select(move || send(&key, ListAction::Dropdown(action.clone())))
                    .child(item.clone()),
            );
        }
    } else {
        let mut group = ui::dropdown_menu_radio_group()
            .value(Some(value))
            .on_change(move |v: &SharedString| send(&id, ListAction::Choose(v.to_string())));
        for item in items {
            group = group.child(
                ui::dropdown_menu_radio_item()
                    .value(item.clone())
                    .child(item.clone()),
            );
        }
        menu = menu.child(group);
    }
    menu.into_element()
}
