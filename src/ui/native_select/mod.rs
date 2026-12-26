//! 移动端原生单选选择器（支持 iOS Dropdown / Wheel / Native Sheet 与 Android Dropdown / Dialog）。
//! Basic 保留上游触发器与桌面弹出菜单，手机上的选项与共享 Sheet 共用可拖动面板。

use crate::theme::theme;
use nsh_core::{overlay::Align, prelude::*};
pub use nsh_ui::SelectItem;
use std::rc::Rc;

#[cfg(target_os = "ios")]
mod ios;
#[cfg(target_os = "ios")]
pub(crate) use ios::register_ios;
#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
pub(crate) use android::register_android;

/// 选择器弹出模式。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectMode {
    #[default]
    Auto,
    Basic,
    Dropdown,
    Sheet,
    /// 强制使用共享 Sheet，包括 iOS。
    CustomSheet,
    Wheel,
    Dialog,
}

impl SelectMode {
    pub fn resolved(self) -> Self {
        match self {
            Self::Sheet | Self::CustomSheet => self,
            Self::Auto | Self::Dropdown if cfg!(any(target_os = "ios", target_os = "android")) => {
                Self::Dropdown
            }
            Self::Wheel if cfg!(target_os = "ios") => Self::Wheel,
            Self::Dialog if cfg!(target_os = "android") => Self::Dialog,
            _ => Self::Basic,
        }
    }

    pub fn unsupported_reason(self) -> Option<&'static str> {
        if self == Self::Auto || self.resolved() == self {
            return None;
        }
        Some(match self {
            Self::Wheel => "Wheel 仅在 iOS 可用",
            Self::Dialog => "Dialog 仅在 Android 可用",
            _ => "原生下拉菜单仅在移动端可用",
        })
    }
}

/// 移动端原生增强选择器配置。
pub struct NativeSelect {
    items: Vec<SelectItem>,
    swatches: std::collections::BTreeMap<String, u32>,
    placeholder: SharedString,
    mode: SelectMode,
    disabled: bool,
    native_trigger: bool,
    actions_only: bool,
    searchable: bool,
    clear: Option<Rc<dyn Fn()>>,
    dropdown_align: Option<Align>,
    dropdown_edge_offset: Option<Points>,
    android_dropdown_width: Points,
    sheet_max_height: Option<Points>,
    sheet_fraction: f32,
    sheet_expandable: bool,
    sheet_title: bool,
    dialog_title: bool,
    group_titles: bool,
    arrow: bool,
    trigger: Option<AnyElement>,
}

/// 创建移动端原生增强选择器。桌面端的 Basic 模式使用上游 Select。
pub fn native_select(items: Vec<SelectItem>) -> NativeSelect {
    NativeSelect {
        items,
        swatches: Default::default(),
        placeholder: "请选择".into(),
        mode: SelectMode::Auto,
        disabled: false,
        native_trigger: false,
        actions_only: false,
        searchable: false,
        clear: None,
        dropdown_align: None,
        dropdown_edge_offset: None,
        android_dropdown_width: px(208.),
        sheet_max_height: None,
        sheet_fraction: 0.5,
        sheet_expandable: false,
        sheet_title: true,
        dialog_title: true,
        group_titles: true,
        arrow: true,
        trigger: None,
    }
}

#[cfg(any(target_os = "ios", target_os = "android"))]
/// 分组标题或行尾的独立触发器，行正文也可请求它展开。
pub(super) struct ListSelectTrigger {
    #[cfg(target_os = "android")]
    pub content: AnyElement,
    pub target: nsh_core::element::ElementRef,
    pub label: String,
    pub header: bool,
    pub open: Signal<bool>,
    pub on_tap: Option<Box<dyn Fn()>>,
}

// 共享 Select 的轻点由内部触发器处理。观察同一触摸序列，滚动或多指时放弃，
// 识别长按后取消内层点击，防止松手又把已打开的菜单关掉。
fn hold_to_open(open: Signal<bool>, disabled: bool) -> View {
    use nsh_core::{TouchEvent, TouchPhase};
    let anchor = element_ref();
    let hold = stored(None::<(Point<Points>, Spawned<()>)>);
    view().w_full().element_ref(&anchor).when(!disabled, |v| {
        v.on_touch(move |e: &TouchEvent| {
            if let [p] = e.points.as_slice()
                && e.phase == TouchPhase::Move
                && hold.with(|task| {
                    task.as_ref().is_some_and(|(start, _)| {
                        let delta = p.page - *start;
                        delta.x.0.hypot(delta.y.0) <= 10.
                    })
                })
            {
                return;
            }
            if let Some((_, timer)) = hold.replace(None) {
                timer.cancel();
            }
            if e.phase == TouchPhase::Start
                && let [p] = e.points.as_slice()
                && !open.get_untracked()
            {
                let task = set_timeout(std::time::Duration::from_millis(400), move || {
                    hold.replace(None);
                    anchor.cancel_press();
                    open.set(true);
                });
                hold.replace(Some((p.page, task)));
            }
        })
    })
}

pub(super) fn swatch(hex: u32) -> View {
    view()
        .size(px(16.))
        .flex_shrink(0.)
        .rounded_full()
        .bg(rgb(hex & 0xffffff))
        .border_1()
        .border_color(|| theme().foreground.opacity(0.16))
}

impl NativeSelect {
    /// 按选项 value 设置圆形颜色标记，颜色为 24 位 RGB。
    pub fn swatch(mut self, value: impl Into<String>, rgb: u32) -> Self {
        self.swatches.insert(value.into(), rgb & 0xffffff);
        self
    }

    /// 下拉菜单的水平对齐方式。Android 独立原生菜单默认居中，列表配件和桌面默认贴尾端。
    pub fn dropdown_align(mut self, align: Align) -> Self {
        self.dropdown_align = Some(align);
        self
    }

    /// 原生下拉菜单锚点从首端或尾端向内偏移的距离，居中时忽略。
    pub fn dropdown_edge_offset(mut self, offset: Points) -> Self {
        self.dropdown_edge_offset = Some(px(offset.0.max(0.)));
        self
    }

    /// Android 原生下拉菜单的期望宽度，默认 208 dp，实际值受窗口宽度限制。
    pub fn android_dropdown_width(mut self, width: Points) -> Self {
        if width.0.is_finite() && width.0 > 0. {
            self.android_dropdown_width = width;
        }
        self
    }

    /// 设定 Sheet 高度上限（含标题与抓手，不含底部安全区）。
    pub fn sheet_max_height(mut self, height: Points) -> Self {
        if height.0.is_finite() && height.0 > 0. {
            self.sheet_max_height = Some(height);
        }
        self
    }

    /// 按可用高度限制面板，默认 0.5。和固定高度上限取最后设置的值。
    pub fn sheet_max_fraction(mut self, fraction: f32) -> Self {
        if fraction > 0. && fraction <= 1. {
            self.sheet_fraction = fraction;
            self.sheet_max_height = None;
        }
        self
    }

    /// iOS 原生 Sheet 增加可拖到全高的第二档。
    pub fn sheet_expandable(mut self, enabled: bool) -> Self {
        self.sheet_expandable = enabled;
        self
    }

    /// 是否显示 Sheet 主标题。隐藏时仍保留无障碍名称。
    pub fn sheet_title(mut self, visible: bool) -> Self {
        self.sheet_title = visible;
        self
    }

    /// Android 单选对话框默认显示占位文案作为标题。隐藏时保留触发器文案。
    pub fn dialog_title(mut self, visible: bool) -> Self {
        self.dialog_title = visible;
        self
    }

    /// 隐藏 Sheet 分组标题时仍保留分组间距。
    pub fn sheet_group_titles(mut self, visible: bool) -> Self {
        self.group_titles = visible;
        self
    }

    /// 是否显示触发器尾部的箭头。
    pub fn trigger_arrow(mut self, visible: bool) -> Self {
        self.arrow = visible;
        self
    }

    fn sheet_list_height(&self) -> f32 {
        self.height_through(None)
    }

    // 仅计入目标行及其前面的分组，首行前不加组间距。
    fn height_through(&self, selected: Option<&str>) -> f32 {
        let mut height = 0.;
        for (index, group) in self.items.chunk_by(|a, b| a.group == b.group).enumerate() {
            if index > 0 {
                height += 14.;
            }
            if self.group_titles && group[0].group.as_deref().is_some_and(|n| !n.is_empty()) {
                height += 28.;
            }
            if let Some(id) = selected
                && let Some(row) = group.iter().position(|item| item.value.as_str() == id)
            {
                return height + (row + 1) as f32 * 48.;
            }
            height += group.len() as f32 * 48.;
        }
        if selected.is_some() { 0. } else { height }
    }

    fn entry(&self, entry: &nsh_base::SelectEntry) -> View {
        view()
            .flex_row()
            .items_center()
            .gap_2()
            .when_some(self.swatches.get(entry.value.as_str()), |v, hex| {
                v.child(swatch(*hex))
            })
            .child(text(entry.title.clone()).flex_shrink(1.).truncate())
    }

    /// Basic 模式和共享 Sheet 中按标题与关键词搜索。
    pub fn searchable(mut self, enabled: bool) -> Self {
        self.searchable = enabled;
        self
    }

    /// Basic 触发器有值时显示清除按钮。宿主在回调中将受控值设为 None。
    pub fn on_clear(mut self, clear: impl Fn() + 'static) -> Self {
        self.clear = Some(Rc::new(clear));
        self
    }

    pub fn mode(mut self, m: SelectMode) -> Self {
        self.mode = m;
        self
    }

    pub fn placeholder(mut self, s: impl Into<SharedString>) -> Self {
        self.placeholder = s.into();
        self
    }

    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self
    }

    /// 使用无底色的紧凑触发器，菜单和面板仍由 mode 决定。
    pub fn native_trigger(mut self, n: bool) -> Self {
        self.native_trigger = n;
        self
    }

    /// 自定义触发器内容由外层承接按压。iOS 系统触发器优先显示原生按钮标题。
    pub fn trigger(mut self, t: impl IntoElement) -> Self {
        self.trigger = Some(t.into_element());
        self
    }

    pub fn label(&self, id: Option<&str>) -> &str {
        self.items
            .iter()
            .find(|i| Some(i.value.as_ref()) == id)
            .map_or(&self.placeholder, |i| &i.title)
    }

    pub fn can_choose(&self, id: &str) -> bool {
        !self.disabled
            && self
                .items
                .iter()
                .any(|i| !i.disabled && i.value.as_ref() == id)
    }

    pub fn bind(
        self,
        value: impl Fn() -> Option<SharedString> + Copy + 'static,
        change: impl Fn(SharedString) + 'static,
    ) -> AnyElement {
        self.bind_content(
            #[cfg(any(target_os = "ios", target_os = "android"))]
            None,
            value,
            change,
        )
    }

    pub(super) fn actions_only(mut self, actions: bool) -> Self {
        self.actions_only = actions;
        self
    }

    // 列表已提供完整的标题、值和边距，使用行自身的点击事件。
    pub(super) fn bind_content(
        mut self,
        #[cfg(any(target_os = "ios", target_os = "android"))] mut row: Option<ListSelectTrigger>,
        value: impl Fn() -> Option<SharedString> + Copy + 'static,
        change: impl Fn(SharedString) + 'static,
    ) -> AnyElement {
        let mode = self.mode.resolved();
        let custom = self.trigger.take();
        let data = Rc::new(self);
        let disabled = data.disabled || !data.items.iter().any(|i| !i.disabled);
        let lookup = data.clone();
        let choose = Rc::new(move |id: SharedString| {
            if lookup.can_choose(&id) && value().as_ref() != Some(&id) {
                change(id);
            }
        });

        let open = signal(false);
        if mode == SelectMode::Basic {
            let item_data = data.clone();
            let value_data = data.clone();
            let mut select = nsh_ui::select().align(data.dropdown_align.unwrap_or(
                if cfg!(any(target_os = "android", target_os = "ios")) {
                    Align::Start
                } else {
                    Align::End
                },
            ));
            if !data.arrow {
                select = select.icon_class("hidden");
            }
            if data.native_trigger {
                select = select.variant(nsh_ui::InputVariant::Unstyled);
            } else {
                // 上游输入框在深色下使用半透明填充，普通触发器统一跟随页面背景令牌。
                select = select.trigger_style(|s| s.bg(theme().background));
            }
            if !data.swatches.is_empty() {
                select = select
                    .render_item(move |e| item_data.entry(e))
                    .render_value(move |e| value_data.entry(e));
            }
            // 手机上只借用上游触发器（含清除按钮），不同时挂出它的不可拖动弹层。
            let mobile = matches!(
                nsh_core::element::os(),
                nsh_core::platform::Os::Ios | nsh_core::platform::Os::Android
            );
            let clear = data.clear.clone();
            let pick = choose.clone();
            let select = select
                .items(data.items.clone())
                .placeholder(data.placeholder.clone())
                .accessibility_label(data.placeholder.clone())
                .searchable(data.searchable && !mobile)
                .search_placeholder("搜索选项")
                .cleanable(clear.is_some())
                .value(move || nsh_ui::SelectValue::Controlled(value()))
                .on_change(move |v: &Option<SharedString>| {
                    if let Some(id) = v {
                        pick(id.clone());
                    } else if let Some(clear) = &clear {
                        clear();
                    }
                })
                .w_full()
                .disabled(disabled)
                .open(move || Some(!mobile && open.get()))
                .on_open_change(move |event: &nsh_ui::SelectEvent| {
                    if let nsh_ui::SelectEvent::OpenChange(next, _) = event {
                        open.set(*next);
                    }
                });
            let trigger = hold_to_open(open, disabled)
                .opacity(move || if open.get() { 0.6_f32 } else { 1. })
                .child(select);
            if !mobile {
                return trigger.into_element();
            }
            return view()
                .w_full()
                .child(trigger)
                .child(data.shared_panel(open, value, choose))
                .into_element();
        }

        let display = data.clone();

        let trigger = || {
            let minimal = data.native_trigger;
            view()
                .w_full()
                .min_h(px(44.))
                .flex_row()
                .items_center()
                .gap_2()
                .when(minimal, |v| {
                    v.justify_center().text_color(|| theme().primary)
                })
                .when(!minimal, |v| {
                    v.px_3()
                        .py_2()
                        .justify_between()
                        .rounded(|| theme().radius)
                        .border_1()
                        .border_color(|| theme().input)
                        .bg(|| theme().background)
                        .text_color(|| theme().foreground)
                })
                .focus_visible(|s| s.border_color(|| theme().ring))
                .opacity(move || {
                    if disabled {
                        0.5_f32
                    } else if open.get() {
                        0.6
                    } else {
                        1.
                    }
                })
                .when(!data.swatches.is_empty(), |v| {
                    let colors = data.clone();
                    v.child(dynamic(move || {
                        value()
                            .and_then(|id| colors.swatches.get(id.as_str()).copied())
                            .map(swatch)
                    }))
                })
                .child(custom.unwrap_or_else(|| {
                    text(move || display.label(value().as_deref()).to_owned())
                        .when(!minimal, |v| v.flex_1())
                        .flex_shrink(1.)
                        .truncate()
                        .into_element()
                }))
                .when(data.arrow, |v| {
                    v.child(
                        nsh_ui::icon()
                            .name(if minimal {
                                nsh_ui::IconName::ChevronsUpDown
                            } else {
                                nsh_ui::IconName::ChevronDown
                            })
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
        };

        #[cfg(any(target_os = "android", target_os = "ios"))]
        if !matches!(
            mode,
            SelectMode::Basic | SelectMode::Sheet | SelectMode::CustomSheet
        ) || (mode == SelectMode::Sheet && cfg!(target_os = "ios"))
        {
            let snapshot = data.clone();
            let system = cfg!(target_os = "ios") && data.native_trigger;

            let on_tap = row.as_mut().and_then(|r| r.on_tap.take());
            let row_open = row.as_ref().map(|r| r.open);
            let label = row.as_ref().map(|r| r.label.clone());
            let align = snapshot.dropdown_align.unwrap_or(
                if cfg!(target_os = "android") && row.is_none() {
                    Align::Center
                } else {
                    Align::End
                },
            );
            let header = row.as_ref().is_some_and(|r| r.header);
            let items: Vec<_> = snapshot
                .items
                .iter()
                .map(|item| {
                    serde_json::json!({
                        "id": item.value.as_ref() as &str,
                        "label": item.title.as_ref() as &str,
                        "disabled": item.disabled,
                        "swatch": snapshot.swatches.get(item.value.as_str()),
                        "group": item.group.as_deref().unwrap_or(""),
                    })
                })
                .collect();
            let anchor = native("nsh-components/select")
                .w_full()
                .h(px(44.))
                .prop("state", move || {
                    let id = value();
                    serde_json::json!({
                        "items": items,
                        "swatch": id.as_deref().and_then(|id|snapshot.swatches.get(id)),
                        "background": nsh_core::Color::from(nsh_core::element::color(theme().card)).0,
                        "foreground": nsh_core::Color::from(nsh_core::element::color(theme().card_foreground)).0,
                        "title": label.as_deref().unwrap_or_else(|| snapshot.label(id.as_deref())),
                        "plain": label.is_some(),
                        "arrow": snapshot.arrow,
                        "sheetTitle": snapshot.sheet_title,
                        "dialogTitle": snapshot.dialog_title,
                        "groupTitles": snapshot.group_titles,
                        "sheetHeight": snapshot.sheet_list_height(),
                        "maxHeight": snapshot.sheet_max_height.map(|height| height.0),
                        "maxFraction": snapshot.sheet_fraction,
                        "expandable": snapshot.sheet_expandable,
                        "header": header,
                        "value": id.as_deref(),
                        "prompt": snapshot.placeholder.as_ref() as &str,
                        "mode": format!("{mode:?}"),
                        "disabled": disabled,
                        "system": system,
                        "align": match align {
                            Align::Start => "start", Align::Center => "center", Align::End => "end",
                        },
                        "edgeOffset": snapshot.dropdown_edge_offset.map(|p| p.0),
                        "width": snapshot.android_dropdown_width.0,
                        "actionsOnly": snapshot.actions_only,
                        "color": nsh_core::Color::from(nsh_core::element::color(theme().primary)).0,
                    })
                })
                .on_native_event(
                    move |e: &nsh_core::element::NativeEvent| match e.name.as_ref() {
                        "change" => {
                            if let Some(id) = e.data.as_str() {
                                choose(id.to_owned().into());
                            }
                        }
                        "tap" => {
                            if let Some(tap) = &on_tap {
                                tap();
                            }
                        }
                        "open" => {
                            if let Some(next) = e.data.as_bool() {
                                row_open.unwrap_or(open).set(next);
                            }
                        }
                        _ => {}
                    },
                );
            return if let Some(row) = row {
                let anchor = anchor
                    .accessibility_elements_hidden(!header)
                    .element_ref(&row.target);
                #[cfg(target_os = "ios")]
                {
                    let font = if header {
                        "15px sans-serif"
                    } else {
                        "17px sans-serif"
                    };
                    anchor
                        .w(nsh_core::element::measure_text(font, &row.label)
                            + px(if data.swatches.contains_key(&row.label) {
                                50.
                            } else {
                                26.
                            }))
                        .max_w(relative(1.))
                        .h(px(if header { 41. } else { 28. }))
                        .into_element()
                }
                #[cfg(target_os = "android")]
                {
                    view()
                        .child(row.content)
                        .child(anchor.absolute().inset_0().h_full())
                        .into_element()
                }
            } else if system {
                view()
                    .w_full()
                    .opacity(move || if open.get() { 0.6_f32 } else { 1. })
                    .child(anchor)
                    .into_element()
            } else {
                view()
                    .w_full()
                    .child(trigger())
                    .child(anchor.absolute().inset_0().h_full())
                    .into_element()
            };
        }

        let trigger_el = nsh_base::button()
            .w_full()
            .disabled(disabled)
            .accessibility_label(data.placeholder.clone())
            .on_press(move || open.set(true))
            .child(trigger());
        view()
            .w_full()
            .child(hold_to_open(open, disabled).child(trigger_el))
            .child(data.shared_panel(open, value, choose))
            .into_element()
    }

    fn shared_panel(
        self: Rc<Self>,
        open: Signal<bool>,
        value: impl Fn() -> Option<SharedString> + Copy + 'static,
        choose: Rc<dyn Fn(SharedString)>,
    ) -> impl IntoElement {
        let query = signal(String::new());
        let basic = self.mode.resolved() == SelectMode::Basic;
        let title = !basic && self.sheet_title && !self.placeholder.is_empty();
        let search = self.searchable;
        // 搜索时保持面板位置稳定，过滤只重建选项，不重建输入框。
        let height = self.sheet_list_height();
        let limit = self.sheet_max_height;
        let fraction = self.sheet_fraction;
        let chrome = 24. + if title { 28. } else { 0. } + if search { 56. } else { 0. };
        let available = move || {
            let safe = nsh_core::element::safe_area();
            let screen = (nsh_core::element::window().height - safe.top - safe.bottom).0;
            let cap = limit.map_or(screen * fraction, |h| h.0).min(screen);
            (cap - chrome - 12.).max(48.)
        };
        let viewport = element_ref();
        let panel = self.clone();
        let sheet = super::native_sheet::bottom_sheet();
        #[cfg(target_os = "android")]
        let sheet = sheet.child(super::native_sheet::back_anchor(
            move || open.get(),
            || false,
            move || open.set(false),
        ));
        sheet
            .open(move || Some(open.get()))
            .accessibility_label(self.placeholder.clone())
            .on_open_change(move |_: &nsh_base::SheetEvent| open.set(false))
            .on_close(move || query.set(String::new()))
            .when(basic, |sheet| {
                sheet.on_open(move || {
                    if let Some(id) = value() {
                        let offset = panel.height_through(Some(&id)) - available();
                        if offset > 0. {
                            viewport.scroll_to(point(px(0.), px(offset)), false);
                        }
                    }
                })
            })
            .popup_style(|s| super::native_sheet::panel_style(s).pb_0().bg(theme().muted))
            .child(super::native_sheet::handle())
            .when(title, |v| {
                v.child(
                    view()
                        .h(px(28.))
                        .flex_shrink_0()
                        .items_center()
                        .px_3()
                        .child(
                            text(self.placeholder.clone())
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_size(px(15.))
                                .truncate(),
                        ),
                )
            })
            .when(search, |v| {
                v.child(
                    view()
                        .h(px(56.))
                        .flex_shrink_0()
                        .justify_center()
                        .px_3()
                        .child(super::search_field(
                            query,
                            "搜索选项",
                            |_| nsh_core::element::dismiss_keyboard(),
                            || {},
                        )),
                )
            })
            .child(
                scroll()
                    .element_ref(&viewport)
                    .when(
                        nsh_core::element::os() == nsh_core::platform::Os::Ios,
                        |v| {
                            // 单独内收滚动条，保持列表宽度、底部留白和安全区不变。
                            v.scrollbar_inset(EdgeInsets {
                                left: px(2.),
                                right: px(2.),
                                ..Default::default()
                            })
                        },
                    )
                    .min_h(px(0.))
                    .flex_shrink(1.)
                    .keyboard_taps(KeyboardTaps::Handled)
                    // 末端留白随内容一起滚动，视口一直延伸到屏幕底部。
                    .h(move || {
                        px(height.min(available()) + 12.) + nsh_core::element::safe_area().bottom
                    })
                    .child(dynamic(move || {
                        let filter = query.get().trim().to_lowercase();
                        let items: Vec<_> = self
                            .items
                            .iter()
                            .filter(|item| {
                                filter.is_empty()
                                    || item.title.to_lowercase().contains(&filter)
                                    || item
                                        .keywords
                                        .iter()
                                        .any(|k| k.to_lowercase().contains(&filter))
                            })
                            .collect();
                        self.panel_rows(&items, open, value, choose.clone())
                    })),
            )
    }

    fn panel_rows(
        &self,
        items: &[&SelectItem],
        open: Signal<bool>,
        value: impl Fn() -> Option<SharedString> + Copy + 'static,
        choose: Rc<dyn Fn(SharedString)>,
    ) -> View {
        let tint_selection = self.mode.resolved() == SelectMode::Basic
            && nsh_core::element::os() == nsh_core::platform::Os::Android;
        if items.is_empty() {
            return view()
                .p_4()
                .items_center()
                .child(text("没有匹配的选项").text_color(|| theme().muted_foreground));
        }
        let mut list = view()
            .w_full()
            .px_3()
            .pb_safe_area_plus(px(12.))
            .gap(px(14.));
        for group in items.chunk_by(|a, b| a.group == b.group) {
            let mut block = view();
            if self.group_titles
                && let Some(name) = group[0].group.as_ref().filter(|name| !name.is_empty())
            {
                block = block.child(
                    view().h(px(28.)).justify_center().px_3().child(
                        text(name.clone())
                            .truncate()
                            .text_size(px(13.))
                            .text_color(|| theme().muted_foreground),
                    ),
                );
            }
            let mut card = view()
                .rounded(|| theme().radius)
                .overflow_hidden()
                .bg(|| theme().card);
            for (index, item) in group.iter().enumerate() {
                let id = item.value.clone();
                let check = id.clone();
                let selected = computed(move || value().as_ref() == Some(&check));
                let choose = choose.clone();
                card = card.child(
                    nsh_base::button()
                        .h(px(48.))
                        .px_4()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .disabled(item.disabled)
                        .selected(selected)
                        .when(tint_selection, |v| {
                            v.bg(move || {
                                if selected.get() {
                                    theme().primary.opacity(0.16)
                                } else {
                                    AdaptiveColor::TRANSPARENT
                                }
                            })
                        })
                        .accessibility_label(item.title.clone())
                        .when(item.disabled, |v| v.opacity(0.4_f32))
                        .when(index > 0, |v| {
                            v.child(
                                view()
                                    .absolute()
                                    .top_0()
                                    .left_4()
                                    .right_0()
                                    .h(px(0.5))
                                    .bg(|| theme().muted_foreground.opacity(0.28)),
                            )
                        })
                        .active(|v| v.bg(|| theme().card_foreground.opacity(0.12)))
                        .hover(|v| v.bg(|| theme().accent))
                        .focus_visible(|v| v.border_1().border_color(|| theme().ring))
                        .on_press(move || {
                            open.set(false);
                            choose(id.clone());
                        })
                        .when_some(self.swatches.get(item.value.as_str()), |v, hex| {
                            v.child(swatch(*hex))
                        })
                        .child(
                            text(item.title.clone())
                                .flex_1()
                                .truncate()
                                .text_size(px(16.))
                                .text_color(|| theme().card_foreground),
                        )
                        .child(when(
                            move || !tint_selection && selected.get(),
                            || {
                                nsh_ui::icon()
                                    .name(nsh_ui::IconName::Check)
                                    .w(px(21.))
                                    .h(px(21.))
                                    .text_color(|| theme().primary)
                            },
                        )),
                );
            }
            list = list.child(block.child(card));
        }
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheet_measures_adjacent_groups_and_optional_titles() {
        let select = native_select(vec![
            SelectItem::new("1", "一").group("A"),
            SelectItem::new("2", "二").group("A"),
            SelectItem::new("3", "三").disabled(true),
            SelectItem::new("4", "四").group("A"),
        ]);
        assert_eq!(select.sheet_list_height(), 4. * 48. + 2. * 14. + 2. * 28.);
        assert_eq!(select.height_through(Some("3")), 3. * 48. + 14. + 28.);
        assert_eq!(select.height_through(Some("4")), select.sheet_list_height());
        assert_eq!(select.height_through(Some("missing")), 0.);
        let select = select.sheet_group_titles(false);
        assert_eq!(select.sheet_list_height(), 4. * 48. + 2. * 14.);
        assert_eq!(select.sheet_fraction, 0.5);
        let select = select
            .sheet_max_height(px(280.))
            .sheet_max_fraction(f32::NAN);
        assert_eq!(select.sheet_max_height, Some(px(280.)));
        let select = select.sheet_max_fraction(0.65);
        assert_eq!(select.sheet_max_height, None);
        assert_eq!(select.sheet_fraction, 0.65);
    }
}
