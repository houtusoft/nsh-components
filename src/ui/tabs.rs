//! 水平选项卡。复用 nsh-ui 的主题令牌，指示器由 nsh-base 的列表统一跟踪。

use nsh_core::{
    element::{Style, StyleRefinement},
    geometry::Axis,
    prelude::*,
};
use nsh_ui::{
    Size,
    components::tabs as tokens,
    foundation::{
        focus_ring, provide_icon_size, provide_text_color, shadow,
        typography::{font_size_token, font_weight, line_height},
    },
    theme::{
        Theme,
        seeds::SPACING,
        semantic::{BORDER_WIDTH, OPACITY_DISABLED, PRIMARY},
        theme,
    },
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum TabsVariant {
    /// 胶囊背景跟随选中项。
    #[default]
    Default,
    /// 底部短线跟随选中项。
    Line,
}

nsh_core::static_reactive!(TabsVariant: TabsVariant);

#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsProps {
    /// 传入时由调用方在 on_change 中决定是否切换。
    pub value: Prop<Option<SharedString>>,
    /// 非受控模式的初始值。
    pub default_value: Prop<Option<SharedString>>,
    /// 移动端用户请求切换时的选择触感。
    #[prop(default = true)]
    pub haptics: Prop<bool>,
    pub children: Prop<Children>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabsEvent {
    #[args(value)]
    Change(SharedString),
}

#[derive(Clone, Copy)]
struct Selection {
    selected: Memo<Option<SharedString>>,
    controlled: Prop<Option<SharedString>>,
    local: Signal<Option<SharedString>>,
    haptics: Prop<bool>,
    cx: Scope<TabsEvent>,
}

impl Selection {
    fn is_selected(self, value: Prop<SharedString>) -> bool {
        self.selected.with(|v| v.as_ref() == Some(&value.get()))
    }

    fn select(self, value: SharedString) {
        if self.selected.get_untracked().as_ref() == Some(&value) {
            return;
        }
        if self.controlled.get_untracked().is_none() {
            self.local.set(Some(value.clone()));
        }
        if cfg!(any(target_os = "ios", target_os = "android")) && self.haptics.get_untracked() {
            crate::ui::haptics::play(Haptic::Selection);
        }
        self.cx.emit(TabsEvent::Change(value));
    }
}

/// 设置水平选项卡的移动端选择触感，等同于 `tabs().haptics(enabled)`。
pub fn tabs_with_haptics(enabled: bool) -> TabsElement {
    tabs().haptics(enabled)
}

/// 组合 tabs_list 与可选的 tabs_content，支持受控和非受控选择。
#[component]
pub fn Tabs(props: TabsProps, cx: Scope<TabsEvent>) -> impl IntoElement {
    let t = theme();
    let local = signal(props.default_value.get_untracked());
    provide_context(Selection {
        selected: computed(move || props.value.get().or_else(|| local.get())),
        controlled: props.value,
        local,
        haptics: props.haptics,
        cx,
    });
    view()
        .flex_col()
        .gap(move || t.length(tokens::TABS_GAP))
        .child(props.children)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsListProps {
    #[prop(default)]
    pub variant: Prop<TabsVariant>,
    #[prop(default)]
    pub size: Prop<Size>,
    pub accessibility_label: Prop<Option<SharedString>>,
    pub children: Prop<Children>,
}

fn indicator(t: Theme, line: bool, height: Points) -> Style {
    let style = StyleRefinement::default();
    if line {
        return style
            .bottom(px(0.))
            .h(t.length(tokens::TABS_LINE_INDICATOR_WIDTH))
            .bg(t.color(PRIMARY))
            .into();
    }
    let inset = t.length(tokens::TABS_LIST_PADDING);
    let radius = t
        .length(tokens::TABS_TRIGGER_RADIUS)
        .clamp(px(0.), (height / 2. - inset).max(px(0.)));
    let level = shadow::level(t.number(tokens::TABS_TRIGGER_SELECTED_SHADOW));
    style
        .top(inset)
        .bottom(inset)
        .rounded(radius)
        .bg(t.color(tokens::TABS_TRIGGER_SELECTED))
        .border(t.length(BORDER_WIDTH))
        .border_color(t.color(tokens::TABS_TRIGGER_SELECTED_BORDER))
        .shadow(shadow::box_shadows(t, level))
        .into()
}

/// 同一个指示器始终跟随列表当前选中的标签，切换时各标签无需先清空再设置目标。
#[component]
pub fn TabsList(props: TabsListProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let line = move || props.variant.get() == TabsVariant::Line;
    let height = move || t.length(tokens::list_height_token(props.size.get()));
    provide_context(ListSize(props.size));
    // indicator_style 的 Builder 只构造一次样式，直接绑定属性才能跟随主题、变体和尺寸。
    nsh_base::Tabs::element(nsh_base::TabsProps {
        orientation: Some(Axis::Horizontal).into(),
        accessibility_label: props.accessibility_label,
        indicator_style: Prop::bind(move || indicator(t, line(), height())),
        ..Default::default()
    })
    .child(props.children)
    .app_class(Some(SharedString::from("w-fit")))
    .flex_row()
    .flex_shrink_0()
    .items_center()
    .justify_center()
    .h(height)
    .p(move || t.length(tokens::TABS_LIST_PADDING))
    .gap(move || {
        if line() {
            t.length(tokens::TABS_LINE_GAP)
        } else {
            px(0.)
        }
    })
    .style_when(
        move || !line(),
        move |s| {
            s.bg(move || t.color(tokens::TABS_LIST))
                .rounded(move || t.length(tokens::TABS_LIST_RADIUS))
        },
    )
}

#[derive(Clone, Copy)]
struct ListSize(Prop<Size>);

#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsTriggerProps {
    #[prop(default)]
    pub value: Prop<SharedString>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    pub accessibility_label: Prop<Option<SharedString>>,
    pub children: Prop<Children>,
}

/// 标签文字直接读取当前选中状态，不对半透明前景叠加全属性过渡。
#[component]
pub fn TabsTrigger(props: TabsTriggerProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let tabs = use_context::<Selection>();
    let list = use_context::<ListSize>();
    let size = move || list.map(|s| s.0.get()).unwrap_or_default();
    let selected = move || tabs.is_some_and(|tabs| tabs.is_selected(props.value));
    let font = move || t.length(font_size_token(size()));
    provide_text_color();
    provide_icon_size(size);

    nsh_base::tab()
        .selected(selected)
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .on_press(move |_: &()| {
            if let Some(tabs) = tabs
                && !props.disabled.get_untracked()
            {
                tabs.select(props.value.get_untracked());
            }
        })
        .flex_row()
        .flex_auto()
        .items_center()
        .justify_center()
        .gap(move || t.length(SPACING) * size().pick(1., 1., 2., 2.))
        .h(move || {
            t.length(tokens::list_height_token(size())) - t.length(tokens::TABS_LIST_PADDING) * 2.
        })
        .px(move || t.length(tokens::TABS_TRIGGER_PADDING_X))
        .rounded(move || t.length(tokens::TABS_TRIGGER_RADIUS).max(px(0.)))
        .border(move || t.length(BORDER_WIDTH))
        .border_color(AdaptiveColor::TRANSPARENT)
        .text_size(font)
        .line_height(move || line_height(font()))
        .font_weight(font_weight(t, tokens::TABS_TRIGGER_FONT_WEIGHT))
        .style_when(selected, move |s| {
            s.font_weight(font_weight(t, tokens::TABS_TRIGGER_SELECTED_FONT_WEIGHT))
        })
        .text_color(move || {
            t.color(if selected() {
                tokens::TABS_TRIGGER_SELECTED_FOREGROUND
            } else {
                tokens::TABS_TRIGGER_FOREGROUND
            })
        })
        .whitespace_nowrap()
        .focus_visible(move |s| {
            focus_ring(
                s,
                t,
                move || t.color(tokens::TABS_TRIGGER_RING),
                Some(tokens::TABS_TRIGGER_BORDER_FOCUS),
            )
        })
        .disabled_style(move |s| s.opacity(move || t.number(OPACITY_DISABLED)))
        .child(props.children)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsContentProps {
    #[prop(default)]
    pub value: Prop<SharedString>,
    pub accessibility_label: Prop<Option<SharedString>>,
    pub children: Prop<Children>,
}

/// 只挂载与当前值匹配的内容。
#[component]
pub fn TabsContent(props: TabsContentProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let tabs = use_context::<Selection>();
    let selected = computed(move || tabs.is_some_and(|tabs| tabs.is_selected(props.value)));
    view()
        .flex_col()
        .role(AccessibilityRole::TabPanel)
        .focusable(true)
        .optional_label(props.accessibility_label)
        .style_when(move || !selected.get(), |s| s.hidden())
        .child(dynamic(move || selected.get().then_some(props.children)))
}
