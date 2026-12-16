//! 官方 NSH 宿主示例。应用不维护平台工程，页面与自有工程版共用。

use nsh_components::gallery;
use nsh_core::element::desktop::window;
use nsh_core::prelude::*;

#[native_module("nsh-components-standalone")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[component]
pub fn App() -> impl IntoElement {
    window()
        .id("main")
        .title("nsh-components · Standalone")
        .content(gallery::home)
}
