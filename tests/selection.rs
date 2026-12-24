use nsh_components::{
    core::prelude::*,
    ui::{self, SelectItem, SelectMode as Mode},
};

#[test]
fn platform_modes() {
    assert_eq!(Mode::Basic.resolved(), Mode::Basic);
    assert_eq!(Mode::Sheet.resolved(), Mode::Sheet);
    assert_eq!(Mode::CustomSheet.resolved(), Mode::CustomSheet);
    if !cfg!(target_os = "ios") {
        assert_eq!(Mode::Wheel.resolved(), Mode::Basic)
    }
    if !cfg!(target_os = "android") {
        assert_eq!(Mode::Dialog.resolved(), Mode::Basic)
    }
    if !cfg!(any(target_os = "android", target_os = "ios")) {
        assert_eq!(Mode::Auto.resolved(), Mode::Basic);
        assert_eq!(Mode::Dropdown.resolved(), Mode::Basic);
    }
}

#[test]
fn controlled_selection() {
    let s = ui::native_select(vec![
        SelectItem::new("a", "浅色").group("主题"),
        SelectItem::new("b", "深色").disabled(true),
    ])
    .placeholder("选择主题")
    .mode(Mode::Sheet)
    .dropdown_align(nsh_core::overlay::Align::Center)
    .dropdown_edge_offset(px(8.))
    .android_dropdown_width(px(248.))
    .sheet_max_height(px(260.))
    .native_trigger(true);
    assert_eq!(s.label(None), "选择主题");
    assert_eq!(s.label(Some("a")), "浅色");
    assert_eq!(s.label(Some("deleted")), "选择主题");
    assert!(!s.can_choose("b"));
    assert!(!s.can_choose("unknown"));
    assert!(s.can_choose("a"));
    assert!(!s.disabled(true).can_choose("a"));
}

#[cfg(feature = "gallery")]
#[test]
fn example_api() {
    #[component]
    fn Example() -> impl IntoElement {
        nsh_components::gallery::page("select")
    }
    let mut cfg = nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<Example>());
    cfg.viewport = nsh_core::Size::new(px(420.), px(1200.));
    let mut app = nsh_testing::Headless::start(cfg).unwrap();
    app.first_render().unwrap();
    for title in [
        "Select（nsh-longbridge 标准选择器）",
        "NativeSelect（移动端系统菜单 / Wheel / Sheet / Dialog）",
        "当前选择：ocean",
        "带色点的选择器",
        "Auto/Wheel：system · Sheet：未选择",
    ] {
        assert!(app.screen().texts().contains(&title), "{title}");
    }
    app.long_press("text:海洋蓝").unwrap();
    app.wait_for("text:青碧色").unwrap();
    assert!(app.shows("当前选择：ocean"));
}

#[component]
fn Controlled() -> impl IntoElement {
    let count = signal(0u32);
    let value = signal(Some(SharedString::from("a")));
    view()
        .w(px(300.))
        .gap_3()
        .child(
            ui::native_select(vec![
                SelectItem::new("a", "Alpha"),
                SelectItem::new("b", "Blocked").disabled(true),
                SelectItem::new("c", "Charlie"),
            ])
            .swatch("a", 0x000000)
            .swatch("c", 0xffffff)
            .mode(Mode::Basic)
            .bind(
                move || value.get(),
                move |id| {
                    count.update(|c| *c += 1);
                    if count.get() > 1 {
                        value.set(Some(id))
                    }
                },
            ),
        )
        .child(text(move || format!("count={}", count.get())))
        .child(
            ui::native_select(vec![
                SelectItem::new("one", "First"),
                SelectItem::new("two", "Second"),
            ])
            .mode(Mode::CustomSheet)
            .swatch("one", 0xff00ff)
            .placeholder("Pick")
            .bind(|| None, move |_| count.update(|c| *c += 1)),
        )
}

use nsh_core::platform::Os;

fn app(os: Os) -> nsh_testing::Headless {
    let mut config = nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<Controlled>());
    config.environment.idiom = nsh_core::platform::Idiom::Desktop;
    config.environment.os = os;
    let mut app = nsh_testing::Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

#[test]
fn desktop_basic_fallback_can_pick_and_sheet_can_pick() {
    for os in [Os::MacOs, Os::Linux, Os::Windows] {
        let mut app = app(os);
        app.press("text:Alpha >> nth=0").unwrap();
        app.wait_for("text:Charlie").unwrap();
        app.press("text:Charlie").unwrap();
        app.wait_for("text:count=1").unwrap();
        // First click was refused by controlled state, second click accepts Charlie
        app.press("text:Alpha >> nth=0").unwrap();
        app.wait_for("text:Charlie").unwrap();
        app.press("text:Charlie").unwrap();
        app.wait_for("text:count=2").unwrap();
    }

    let mut app = app(Os::MacOs);
    app.press("text:Pick").unwrap();
    app.wait_for("text:Second").unwrap();
    app.press("text:Second").unwrap();
    app.wait_for("text:count=1").unwrap();
}

#[test]
fn held_fallback_trigger_opens_without_committing() {
    for (trigger, option) in [("Alpha", "Charlie"), ("Pick", "Second")] {
        let mut app = app(Os::MacOs);
        app.long_press(&format!("text:{trigger}")).unwrap();
        app.wait_for(&format!("text:{option}")).unwrap();
        assert!(app.shows("count=0"));
        app.press(&format!("text:{option}")).unwrap();
        app.wait_for("text:count=1").unwrap();
    }
}

#[test]
fn moving_before_hold_cancels_fallback_menu() {
    use nsh_testing::{TouchAction, TouchPointer};
    let mut app = app(Os::MacOs);
    app.touch(&[TouchPointer::new(
        1,
        vec![
            TouchAction::Down {
                target: "text:Alpha".into(),
                position: Some(point(px(6.), px(6.))),
            },
            TouchAction::Move {
                position: point(px(6.), px(50.)),
            },
            TouchAction::Pause {
                duration: Some(std::time::Duration::from_millis(650)),
            },
            TouchAction::Up,
        ],
    )])
    .unwrap();
    assert!(!app.shows("Charlie"));
    assert!(app.shows("count=0"));
}
