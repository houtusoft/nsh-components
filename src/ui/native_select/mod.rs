//! 移动端原生单选选择器（支持 iOS Dropdown / Wheel / Native Sheet 与 Android Dropdown / Dialog）。
//! 桌面端或 `SelectMode::Basic` 直接委托 `nsh-longbridge::select()`；共享 Sheet 模式委托 `nsh_base::sheet()`。

use crate::theme::theme;
use nsh_core::{overlay::Align, prelude::*};
pub use nsh_longbridge::SelectItem;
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
    dropdown_align: Option<Align>,
    dropdown_edge_offset: Option<Points>,
    android_dropdown_width: Points,
    sheet_max_height: Option<Points>,
    sheet_fraction: f32,
    sheet_expandable: bool,
    sheet_title: bool,
    group_titles: bool,
    arrow: bool,
    trigger: Option<AnyElement>,
}

/// 创建移动端原生增强选择器（桌面端与 Basic 模式自动委托给 `nsh-longbridge::select()`）。
pub fn native_select(items: Vec<SelectItem>) -> NativeSelect {
    NativeSelect {
        items,
        swatches: Default::default(),
        placeholder: "请选择".into(),
        mode: SelectMode::Auto,
        disabled: false,
        native_trigger: false,
        actions_only: false,
        dropdown_align: None,
        dropdown_edge_offset: None,
        android_dropdown_width: px(208.),
        sheet_max_height: None,
        sheet_fraction: 0.5,
        sheet_expandable: false,
        sheet_title: true,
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

// 共享触发器的开关统一受控，继续由上游处理键盘、搜索和选值。
pub(crate) fn basic_select(select: nsh_longbridge::SelectElement, disabled: bool) -> AnyElement {
    let open = signal(false);
    #[cfg(target_os = "android")]
    let select = select.item_class("selected:bg-primary/20");
    let content = hold_to_open(open, disabled)
        .opacity(move || if open.get() { 0.6_f32 } else { 1. })
        .child(
            select
                .w_full()
                .disabled(disabled)
                .open(move || Some(open.get()))
                .on_open_change(move |event: &nsh_longbridge::SelectEvent| {
                    if let nsh_longbridge::SelectEvent::OpenChange(next, _) = event {
                        open.set(*next);
                    }
                }),
        )
        .into_element();
    #[cfg(target_os = "android")]
    return crate::theme::theme_scope()
        .w_full()
        .tokens(
            crate::theme::ScopeTokens::new()
                .set("menu-item-check-size-md", 0)
                .set("menu-item-check-size-xs", 0)
                .set("menu-item-check-size-sm", 0)
                .set("menu-item-check-size-lg", 0)
                .set("menu-list-presentation", 1),
        )
        .child(content)
        .into_element();
    #[cfg(not(target_os = "android"))]
    content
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
        self.items
            .chunk_by(|a, b| a.group == b.group)
            .enumerate()
            .map(|(i, group)| {
                let titled =
                    self.group_titles && group[0].group.as_deref().is_some_and(|n| !n.is_empty());
                group.len() as f32 * 48.
                    + if i == 0 { 0. } else { 14. }
                    + if titled { 28. } else { 0. }
            })
            .sum()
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

        if mode == SelectMode::Basic {
            let item_data = data.clone();
            let value_data = data.clone();
            let mut select = nsh_longbridge::select().align(data.dropdown_align.unwrap_or(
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
                select = select.variant(nsh_longbridge::InputVariant::Unstyled);
            }
            if !data.swatches.is_empty() {
                select = select
                    .render_item(move |e| item_data.entry(e))
                    .render_value(move |e| value_data.entry(e));
            }
            return basic_select(
                select
                    .items(data.items.clone())
                    .placeholder(data.placeholder.clone())
                    .accessibility_label(data.placeholder.clone())
                    .value(move || nsh_longbridge::SelectValue::Controlled(value()))
                    .on_change(move |v: &Option<SharedString>| {
                        if let Some(id) = v {
                            choose(id.clone());
                        }
                    }),
                disabled,
            );
        }

        let open = signal(false);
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
                        nsh_longbridge::icon()
                            .name(if minimal {
                                nsh_longbridge::IconName::ChevronsUpDown
                            } else {
                                nsh_longbridge::IconName::ChevronDown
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
                        "groupTitles": snapshot.group_titles,
                        "sheetHeight": snapshot.sheet_list_height(),
                        "maxHeight": snapshot.sheet_max_height.map(|height| height.0),
                        "maxFraction": snapshot.sheet_fraction,
                        "expandable": snapshot.sheet_expandable,
                        "radius": theme().radius.0,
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

        let trigger = trigger();
        let mut list = view().px_3().gap(px(14.));
        for group in data.items.chunk_by(|a, b| a.group == b.group) {
            let mut block = view();
            if data.group_titles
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
                        .when_some(data.swatches.get(item.value.as_str()), |v, hex| {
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
                            move || selected.get(),
                            || {
                                nsh_longbridge::icon()
                                    .name(nsh_longbridge::IconName::Check)
                                    .w(px(21.))
                                    .h(px(21.))
                                    .text_color(|| theme().primary)
                            },
                        )),
                );
            }
            list = list.child(block.child(card));
        }
        let show_title = data.sheet_title && !data.placeholder.is_empty();
        let height = data.sheet_list_height();
        let limit = data.sheet_max_height;
        let fraction = data.sheet_fraction;
        let trigger_el = nsh_base::button()
            .w_full()
            .disabled(disabled)
            .accessibility_label(data.placeholder.clone())
            .on_press(move || open.set(true))
            .child(trigger);
        let sheet = super::native_sheet::bottom_sheet()
            .open(move || Some(open.get()))
            .accessibility_label(data.placeholder.clone())
            .on_open_change(move |_: &nsh_base::SheetEvent| open.set(false))
            .popup_style(|s| super::native_sheet::panel_style(s).bg(theme().muted))
            .child(super::native_sheet::handle())
            .when(show_title, |v| {
                v.child(
                    view().h(px(36.)).items_center().child(
                        text(data.placeholder.clone())
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(17.))
                            .truncate(),
                    ),
                )
            })
            .child(
                scroll()
                    .h(move || {
                        let safe = nsh_core::element::safe_area();
                        let available =
                            (nsh_core::element::window().height - safe.top - safe.bottom).0;
                        let cap = limit.map_or(available * fraction, |h| h.0).min(available);
                        let chrome = if show_title { 72. } else { 36. };
                        px(height.min((cap - chrome).max(48.)))
                    })
                    .mb_3()
                    .child(list),
            );
        view()
            .w_full()
            .child(hold_to_open(open, disabled).child(trigger_el))
            .child(sheet)
            .into_element()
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
