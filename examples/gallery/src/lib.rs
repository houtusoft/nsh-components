//! 独立 NSH 示例宿主。可嵌入内容来自根包的公开接口。

use nsh_components::gallery;
use nsh_core::element::desktop::window;
use nsh_core::prelude::*;

#[native_module("nsh-components-example")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[component]
pub fn App() -> impl IntoElement {
    window()
        .id("main")
        .title("nsh-components")
        .content(gallery::home)
}
