//! 独立 NSH 示例宿主。可嵌入内容来自根包的公开接口。

use nsh_components::{gallery, theme, ui};
use nsh_core::prelude::*;

#[native_module("nsh-components-example")]
fn native(registry: &mut Registry) {
    theme::install_launch_appearance(theme::LaunchAppearanceOptions::default());
    registry.register::<App>();
}

#[component]
pub fn App() -> impl IntoElement {
    ui::app_window("main", "nsh-comp", gallery::home_with_persisted_theme)
}
