use nsh_components::{base, theme, ui};

#[test]
fn public_types_match_upstream() {
    let _: fn() -> base::ButtonElement = ui::button;
    let _: fn() -> std::sync::Arc<base::Theme> = theme::theme;
}

#[cfg(feature = "gallery")]
#[test]
fn gallery_exposes_embeddable_content() {
    fn accepts_content<T: nsh_components::core::prelude::IntoElement>(_: fn() -> T) {}
    accepts_content(nsh_components::gallery::home);
}
