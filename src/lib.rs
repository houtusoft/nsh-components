//! 基于 NSH 的 Rust 组件库。启用 `gallery` 可嵌入示例内容。

use nsh_core::prelude::{Registry, native_module};

pub use nsh_base as base;
pub use nsh_core as core;

pub mod theme;
pub mod ui;

#[cfg(feature = "gallery")]
pub mod gallery;

// NSH CLI 从 crate 根部发现模块。原生控件注册和可选 TSX 导出在后续阶段接入。
#[native_module("nsh-components")]
fn native(_registry: &mut Registry) {}
