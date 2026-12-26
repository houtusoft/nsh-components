use nsh_components::{base, nsh_ui, theme, ui};

#[test]
fn public_types_match_upstream() {
    let _: fn() -> nsh_ui::ButtonElement = ui::button;
    let _: fn(bool) -> nsh_ui::ButtonElement = ui::button_with_haptics;
    let _: fn(bool) -> nsh_ui::CheckboxElement = ui::checkbox_with_haptics;
    let _: fn(bool) -> nsh_ui::RadioGroupElement = ui::radio_group_with_haptics;
    let _: fn(bool) -> nsh_ui::ToggleElement = ui::toggle_with_haptics;
    let _: fn() -> nsh_ui::ToggleGroupElement = ui::toggle_group;
    let _: fn(bool) -> nsh_ui::ToggleGroupElement = ui::toggle_group_with_haptics;
    let _: fn() -> ui::TabsElement = ui::tabs;
    let _: fn(bool) -> ui::TabsElement = ui::tabs_with_haptics;
    let _: fn() -> ui::TabsListElement = ui::tabs_list;
    let _: fn() -> ui::TabsTriggerElement = ui::tabs_trigger;
    let _: fn() -> ui::TabsContentElement = ui::tabs_content;
    let _: fn() -> nsh_ui::TabsElement = ui::nsh_tabs;
    let _: fn(bool) -> ui::NshTabsElement = ui::nsh_tabs_with_haptics;
    let _: fn() -> nsh_ui::TabsListElement = ui::nsh_tabs_list;
    let _: fn() -> nsh_ui::TabsTriggerElement = ui::nsh_tabs_trigger;
    let _: fn() -> nsh_ui::TabsContentElement = ui::nsh_tabs_content;
    let _: fn() -> nsh_ui::TabsCloseElement = ui::nsh_tabs_close;
    let _: fn() -> nsh_ui::DialogElement = ui::dialog;
    let _: fn() -> nsh_ui::SheetElement = ui::sheet;
    let _: fn() -> nsh_ui::AvatarElement = ui::avatar;
    let _: fn() -> nsh_ui::BadgeElement = ui::badge;
    let _: fn() -> nsh_ui::ToasterElement = ui::toaster;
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

#[test]
fn custom_haptics_use_the_public_component_api() {
    use nsh_components::haptics;
    let _: fn(haptics::Haptic) = haptics::play;
    let _: fn(haptics::HapticImpact) = haptics::impact;
    let _: [fn(); 5] = [
        haptics::button,
        haptics::selection,
        haptics::success,
        haptics::warning,
        haptics::error,
    ];
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        haptics::button();
        haptics::impact(haptics::HapticImpact::Light);
        haptics::success();
        haptics::warning();
        haptics::error();
        let ticks = haptics::slider();
        ticks.tick(2.);
        ticks.tick((2., 7.));
        ticks.reset();
        ui::haptics::SliderFeedback::new(ui::SliderHaptics::Interval(5.)).tick(10.);
    }
}
