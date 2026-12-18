#![cfg(feature = "gallery")]

use nsh_components::{
    core::{
        Checked, Size,
        platform::{Idiom, Os},
        prelude::*,
    },
    gallery,
};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

#[component]
fn Example() -> impl IntoElement {
    gallery::page("switch")
}

fn desktop<C: Component<Props = ()>>(os: Os, width: f32) -> Headless {
    let mut config = EngineConfig {
        viewport: Size::new(px(width), px(900.0)),
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = os;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

#[test]
fn desktop_gallery_switches_share_state_and_respect_disabled() {
    for (os, width) in [(Os::MacOs, 390.), (Os::Windows, 760.), (Os::Linux, 1200.)] {
        let mut app = desktop::<Example>(os, width);
        let state = |app: &Headless, label: &str| {
            app.screen()
                .accessibility_state(&format!("role:switch[{label}]"))
                .unwrap()
        };
        assert_eq!(state(&app, "接收通知").checked, Some(Checked::True));
        app.press("text:接收通知").unwrap();
        assert_eq!(state(&app, "接收通知").checked, Some(Checked::False));
        assert!(state(&app, "禁用且开启").disabled);
        assert_eq!(state(&app, "禁用且开启").checked, Some(Checked::True));
        app.press("text:SM").unwrap();
        for label in ["XS", "SM", "MD", "LG"] {
            assert_eq!(state(&app, label).checked, Some(Checked::False));
        }
    }
}
