use nsh_components::{base, longbridge, theme, ui};

#[test]
fn public_types_match_upstream() {
    let _: fn() -> longbridge::ButtonElement = ui::button;
    let _: fn(bool) -> longbridge::ButtonElement = ui::button_with_haptics;
    let _: fn(bool) -> longbridge::CheckboxElement = ui::checkbox_with_haptics;
    let _: fn(bool) -> longbridge::RadioGroupElement = ui::radio_group_with_haptics;
    let _: fn(bool) -> longbridge::ToggleElement = ui::toggle_with_haptics;
    let _: fn() -> longbridge::ToggleGroupElement = ui::toggle_group;
    let _: fn(bool) -> longbridge::ToggleGroupElement = ui::toggle_group_with_haptics;
    let _: fn(bool) -> longbridge::TabsElement = ui::tabs_with_haptics;
    let _: fn() -> longbridge::DialogElement = ui::dialog;
    let _: fn() -> longbridge::SheetElement = ui::sheet;
    let _: fn() -> longbridge::AvatarElement = ui::avatar;
    let _: fn() -> longbridge::BadgeElement = ui::badge;
    let _: fn() -> longbridge::ToasterElement = ui::toaster;
    let _: fn() -> base::LinkElement = ui::link;
    let _: fn() -> base::AlertDialogOptions = ui::native_dialog;
    let _: fn() -> std::sync::Arc<base::Theme> = theme::theme;
    let _: fn(theme::LaunchAppearanceOptions) = theme::install_launch_appearance;
    let _: fn(theme::Appearance) = theme::set_appearance;
    let _: fn(theme::Appearance) = theme::sync_launch_appearance;
    let _: fn(
        &'static str,
        &'static str,
        fn() -> nsh_components::core::prelude::View,
    ) -> nsh_components::core::prelude::AnyElement = ui::app_window;
    theme::install_launch_appearance(theme::LaunchAppearanceOptions::default());
    theme::sync_launch_appearance(theme::Appearance::System);
}

#[cfg(feature = "gallery")]
#[test]
fn gallery_exposes_embeddable_content() {
    fn accepts_content<T: nsh_components::core::prelude::IntoElement>(_: fn() -> T) {}
    accepts_content(nsh_components::gallery::home);
}

#[test]
fn scroll_touch_delay_keeps_the_upstream_builder() {
    use nsh_components::{core::prelude::*, ui::ScrollTouchExt};
    let _: Scroll = scroll().delays_content_touches(false).child(text("按钮"));
    let _: Scroll = scroll().horizontal().delays_content_touches(|| true);
}
