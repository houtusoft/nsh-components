//! 复用 NSH 当前主题。组件库不主动覆盖宿主的主题设置。

pub use nsh_base::{DEFAULT_THEME, Theme, ThemeError, theme, theme_overrides, tokens_of};
pub use nsh_core::element::{Tokens, set_color_scheme, set_tokens, tokens};
