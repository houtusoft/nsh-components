//! 受控分组列表（`NativeList`）。行 ID 在列表内全局唯一，分组 ID 在同级唯一。
//! iOS 默认使用 UIKit `UICollectionView List`（含原生导航高亮转场）；
//! Android、桌面端及 `basic = true` 使用基于 NSH Item 的 Basic 分组列表。

use crate::{theme::theme, ui};
use nsh_core::prelude::*;
use std::collections::BTreeSet;
use ui::ScrollTouchExt;

#[cfg(target_os = "android")]
mod android;
mod basic;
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
    pub glyph: Option<(String, u32)>,
    pub trailing_menu: Option<(String, Vec<String>)>,
    pub picker_dialog: bool,
    pub dialog_title: bool,
    pub kind: ListKind,
    pub disabled: bool,
    pub selectable: bool,
    pub checked: bool,
    pub switch_haptics: bool,
    pub android_switch_style: ui::AndroidSwitchStyle,
    pub swatches: std::collections::BTreeMap<String, u32>,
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
            glyph: None,
            trailing_menu: None,
            picker_dialog: false,
            dialog_title: true,
            kind: ListKind::default(),
            disabled: false,
            selectable: false,
            checked: false,
            switch_haptics: true,
            android_switch_style: Default::default(),
            swatches: Default::default(),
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

    /// 控制整行与开关的附加反馈，包括旧款 iPhone 的降级反馈。UISwitch 自带触感由 iOS 管理。
    pub fn switch_haptics(mut self, enabled: bool) -> Self {
        self.switch_haptics = enabled;
        self
    }

    pub fn android_switch_style(mut self, style: ui::AndroidSwitchStyle) -> Self {
        self.android_switch_style = style;
        self
    }

    /// 为指定选项添加 RGB 色点，键与 picker 或 wheel 的选项名一致。
    pub fn swatch(mut self, key: impl Into<String>, rgb: u32) -> Self {
        self.swatches.insert(key.into(), rgb & 0xffffff);
        self
    }

    pub fn input(mut self, v: &str, multiline: bool) -> Self {
        self.kind = ListKind::Input(multiline);
        self.value = v.into();
        self.selectable = false;
        self
    }

    /// Android 使用原生单选对话框。其他平台或关闭原生控件时沿用普通选择行。
    pub fn dialog_picker(self, items: &[&str], value: &str) -> Self {
        Self {
            picker_dialog: true,
            ..self.picker(items, value)
        }
    }

    /// Android 原生单选对话框默认显示行标题。此设置不影响列表中的行名。
    pub fn dialog_title(mut self, visible: bool) -> Self {
        self.dialog_title = visible;
        self
    }

    pub fn picker(mut self, items: &[&str], value: &str) -> Self {
        self.picker_dialog = false;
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

    /// 跨平台的单字符图标与 RGB 颜色，优先于系统符号。
    pub fn glyph(mut self, glyph: &str, rgb: u32) -> Self {
        self.glyph = Some((glyph.into(), rgb & 0xffffff));
        self
    }

    /// 普通操作行的独立尾部菜单，点击正文仍发出 Press。
    pub fn trailing_menu(mut self, glyph: &str, items: &[&str]) -> Self {
        self.trailing_menu = Some((glyph.into(), labels(items)));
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
    pub hide_header_arrow: bool,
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

    /// 设置分组菜单是否显示箭头，默认显示。
    pub fn header_menu_arrow(mut self, visible: bool) -> Self {
        self.hide_header_arrow = !visible;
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
                !self.editing
                    && match &r.kind {
                        ListKind::Dropdown(items) => items.contains(v),
                        ListKind::Action => r
                            .trailing_menu
                            .as_ref()
                            .is_some_and(|(_, items)| items.contains(v)),
                        _ => false,
                    }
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

// 仅供库内示例启用。弹出控件只在打开时反馈，不在选值、改色或输入时重复触发。
#[derive(Clone, Copy, Default)]
struct RowFeedback(Option<Signal<bool>>);

impl RowFeedback {
    fn tick(self) {
        if cfg!(any(target_os = "ios", target_os = "android"))
            && self.0.is_some_and(|enabled| enabled.get_untracked())
        {
            crate::ui::haptics::play(Haptic::Selection);
        }
    }
}

type RefreshTask = std::pin::Pin<Box<dyn Future<Output = ()>>>;

/// 控件与滚动行为。默认沿用系统触摸延迟，不启用下拉刷新。
#[derive(Default)]
pub struct NativeListOptions {
    navigation_inset: bool,
    feedback: RowFeedback,
    native_controls: Option<Reactive<bool>>,
    separator_left: Option<Reactive<Points>>,
    separator_right: Option<Reactive<Points>>,
    delays: Option<Reactive<bool>>,
    refresh: Option<Box<dyn Fn() -> RefreshTask>>,
}

// 仅在透明导航栏下的 Android 页面使用，避免在带工具栏的列表里重复避让。
#[component]
fn NavigationInset(cx: Scope<NoEvent>) -> impl IntoElement {
    view().flex_shrink_0().h(move || {
        let top = cx.insets().top;
        // Android 首次回报覆盖范围前，先预留标准工具栏，避免首行短暂落在栏下。
        if top == px(0.) { px(56.) } else { top }
    })
}

impl NativeListOptions {
    #[cfg(feature = "gallery")]
    pub(crate) fn navigation_inset(mut self) -> Self {
        self.navigation_inset = nsh_core::element::os() == nsh_core::platform::Os::Android;
        self
    }

    #[cfg(feature = "gallery")]
    pub(crate) fn demo_feedback(mut self, enabled: Signal<bool>) -> Self {
        self.feedback = RowFeedback(Some(enabled));
        self
    }

    /// Basic 列表在 iOS 和 Android 默认优先使用原生开关、选择器和上下文菜单。
    /// 设为 false 使用 NSH 开关与菜单，不改变 UIKit 列表及独立的取色方式。
    pub fn native_controls(mut self, enabled: impl IntoReactive<bool>) -> Self {
        self.native_controls = Some(enabled.into_reactive());
        self
    }

    /// Basic 分割线距分组左边缘的留白，默认与上一行标题对齐。传入 px(0.) 可贴边。
    pub fn separator_inset_left(mut self, inset: impl IntoReactive<Points>) -> Self {
        self.separator_left = Some(inset.into_reactive());
        self
    }

    /// Basic 分割线距分组右边缘的留白，默认与行右内边距一致。
    pub fn separator_inset_right(mut self, inset: impl IntoReactive<Points>) -> Self {
        self.separator_right = Some(inset.into_reactive());
        self
    }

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

/// iOS 默认使用 UIKit `UICollectionView List`。`basic` 为 `true` 或非 iOS 平台使用基于 NSH Item 的 Basic 分组布局。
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
    #[cfg(not(target_os = "ios"))]
    let _ = basic;
    let NativeListOptions {
        navigation_inset: inset,
        feedback,
        native_controls,
        separator_left,
        separator_right,
        delays,
        refresh,
    } = options;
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
            if matches!(
                a,
                ListAction::Press | ListAction::Open | ListAction::Select(_) | ListAction::Menu(_)
            ) {
                feedback.tick();
            }
            // 旧机型的原生列表将整行点击和 UISwitch 变更合并到同一条已校验的事件。
            #[cfg(target_os = "ios")]
            if !basic && matches!(a, ListAction::Switch(_)) && ui::haptics::legacy_ios() {
                basic::switch_feedback(model, id);
            }
            on(id, a);
        }
    };
    #[cfg(target_os = "ios")]
    if !basic {
        return ios::table(model, send, delays, refreshing, on_refresh, feedback);
    }
    let make_list = move || {
        let mut list = ui::page_scroll(scroll()).flex_1().when(inset, |v| {
            let top = signal(px(56.));
            ui::follow_sheet_header(v)
                .scrollbar_inset(move || EdgeInsets {
                    top: top.get(),
                    ..Default::default()
                })
                .child(navigation_inset().on_layout(move |frame: &Bounds<Points>| {
                    top.set(frame.size.height);
                }))
        });
        if let Some(delays) = &delays {
            list = list.delays_content_touches(delays.clone());
        }
        list.child(basic::body(
            model,
            native_controls.clone(),
            separator_left.clone(),
            separator_right.clone(),
            feedback,
            send,
        ))
    };
    let Some(refresh) = on_refresh else {
        return make_list().into_element();
    };
    // NSH 依据 Refresh 监听器启用下拉手势。只在可刷新性改变时重建滚动容器，
    // 保留当前位置，刷新任务跟随列表而非临时的 Scroll。
    let enabled = computed(move || model.with(|m| !m.disabled && !m.editing));
    let offset = stored(px(0.));
    let owner = nsh_core::element::Owner::current();
    let refresh = std::rc::Rc::new(refresh);
    dynamic(move || {
        let list = make_list()
            .content_offset(point(px(0.), offset.get()))
            .on_scroll(move |event: &nsh_core::element::ScrollEvent| {
                offset.replace(event.offset.y.max(px(0.)));
            });
        if enabled.get() {
            let refresh = refresh.clone();
            let pull = animated_value(0.);
            let list = list
                .pull_value(&pull)
                .refresh_indicator(Some(px(64.)))
                .refreshing(refreshing)
                .on_refresh(move |_: &()| owner.run(|| refresh()));
            view()
                .flex_1()
                .overflow_hidden()
                .child(list)
                .child(
                    view()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .h(px(64.))
                        .pointer_events(PointerEvents::None)
                        .items_center()
                        .justify_center()
                        .bind_translate_y(&pull.interpolate(&[0., 64.], &[-40., 0.]))
                        .bind_opacity(&pull.interpolate(&[0., 40.], &[0., 1.]))
                        .child(
                            when(refreshing, || {
                                ui::spinner()
                                    .w(px(24.))
                                    .h(px(24.))
                                    .text_color(|| theme().primary)
                                    .accessibility_label("正在刷新")
                            })
                            .otherwise(move || {
                                view()
                                    .bind_rotate(&pull.interpolate(&[0., 64.], &[0., 300.]))
                                    .child(
                                        ui::icon()
                                            .name(ui::IconName::LoaderCircle)
                                            .size_6()
                                            .text_color(|| theme().primary),
                                    )
                            }),
                        ),
                )
                .into_element()
        } else {
            list.into_element()
        }
    })
    .into_element()
}
