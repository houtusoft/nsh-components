//! 系统原生弹窗 / ActionSheet（iOS `UIAlertController` / Android `AlertDialog`）。
//! 通用跨平台 Dialog / AlertDialog 请直接使用 `ui::dialog` / `ui::alert_dialog`（来自 `nsh-longbridge`）。

/// 系统原生弹窗 / ActionSheet（iOS `UIAlertController` / Android `AlertDialog`），直接透传 `nsh_base::alert_dialog`。
pub use nsh_base::alert_dialog as native_dialog;
