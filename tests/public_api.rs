use nsh_components::{base, longbridge, theme, ui};

#[test]
fn public_types_match_upstream() {
    let _: fn() -> longbridge::ButtonElement = ui::button;
    let _: fn() -> longbridge::DialogElement = ui::dialog;
    let _: fn() -> longbridge::SheetElement = ui::sheet;
    let _: fn() -> longbridge::AvatarElement = ui::avatar;
    let _: fn() -> longbridge::BadgeElement = ui::badge;
    let _: fn() -> longbridge::ToasterElement = ui::toaster;
    let _: fn() -> base::LinkElement = ui::link;
    let _: fn() -> base::AlertDialogOptions = ui::native_dialog;
    let _: fn() -> std::sync::Arc<base::Theme> = theme::theme;
}

#[cfg(feature = "gallery")]
#[test]
fn gallery_exposes_embeddable_content() {
    fn accepts_content<T: nsh_components::core::prelude::IntoElement>(_: fn() -> T) {}
    accepts_content(nsh_components::gallery::home);
}
