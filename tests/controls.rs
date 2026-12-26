#![cfg(feature = "gallery")]
use nsh_components::{core::prelude::*, gallery, ui};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

#[component]
fn Buttons() -> impl IntoElement {
    gallery::page("button")
}

#[component]
fn Sliders() -> impl IntoElement {
    gallery::page("slider")
}

#[component]
fn Refusal() -> impl IntoElement {
    ui::system_switch("拒绝", || true, false, |_| {})
}

fn render<C: Component<Props = ()>>() -> Headless {
    let mut config = EngineConfig::new(nsh_testing::windowed_root::<C>());
    config.viewport = nsh_core::Size::new(px(480.), px(1600.));
    config.environment.os = nsh_components::core::platform::Os::MacOs;
    config.environment.idiom = nsh_components::core::platform::Idiom::Desktop;
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

#[test]
fn button_actions() {
    assert_eq!(
        ui::SystemButtonStyle::default(),
        ui::SystemButtonStyle::Standard
    );
    let mut a = render::<Buttons>();
    a.press("text:主要操作").unwrap();
    assert_eq!(a.screen().count("text:已完成 1 次操作").unwrap(), 1);
    assert!(!a.screen().enabled("role:button[暂无权限]").unwrap());
    a.press("text:Native Button").unwrap();
    a.press("text:Filled").unwrap();
    assert_eq!(a.screen().count("text:已完成 3 次操作").unwrap(), 1);
    a.press("text:原生点击震动").unwrap();
    assert_eq!(a.screen().count("text:已完成 4 次操作").unwrap(), 1);
    assert!(!a.screen().enabled("role:button[原生禁用]").unwrap());
}

#[test]
fn volume_presets() {
    let mut a = render::<Sliders>();
    for (selector, value) in [
        ("text:静音", 0),
        ("text:恢复", 50),
        ("text:最大 >> nth=0", 100),
    ] {
        a.press(selector).unwrap();
        assert_eq!(
            a.screen()
                .count(&format!("text:音量 {value} · 结束值 {value}"))
                .unwrap(),
            1
        );
    }
    assert!(!a.screen().enabled("label:锁定音量").unwrap());
}

#[test]
fn controlled_refusal() {
    let mut a = render::<Refusal>();
    a.press("text:拒绝").unwrap();
    assert_eq!(
        a.screen()
            .accessibility_state("role:switch[拒绝]")
            .unwrap()
            .checked,
        Some(nsh_components::core::Checked::True)
    );
}

#[test]
fn loading_disables_button_until_save_completes() {
    let mut app = render::<Buttons>();
    app.press("text:保存更改").unwrap();
    app.wait_for("text:正在保存…").unwrap();
    // Repeated press during loading must be ignored by nsh-ui::Button
    let _ = app.press("text:正在保存…");
    app.wait(std::time::Duration::from_millis(850)).unwrap();
    app.wait_for("text:保存更改").unwrap();
    assert_eq!(app.screen().count("text:已完成 1 次操作").unwrap(), 1);
}

#[test]
fn slider_keyboard_updates_volume() {
    let mut app = render::<Sliders>();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    app.wait_for("text:音量 31 · 结束值 30").unwrap();
    assert_eq!(app.screen().count("text:音量 31 · 结束值 30").unwrap(), 1);
}

#[component]
fn CustomSlider() -> impl IntoElement {
    let value = signal(10.);
    let ticks = nsh_components::haptics::slider();
    let end = ticks.clone();
    view()
        .child(
            ui::slider_with_haptics(ui::SliderHaptics::Off)
                .value(move || Some(ui::SliderValue::Single(value.get())))
                .on_change(move |v: &ui::SliderValue| {
                    ticks.tick(*v);
                    value.set(v.end());
                })
                .on_change_end(move |_: &ui::SliderValue| end.reset()),
        )
        .child(text(move || format!("当前值 {}", value.get())))
}

#[test]
fn manual_slider_feedback_preserves_value_changes() {
    let mut app = render::<CustomSlider>();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    app.wait_for("text:当前值 11").unwrap();
}
