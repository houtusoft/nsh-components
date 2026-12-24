//! 系统原生弹窗 / ActionSheet（iOS `UIAlertController` / Android `AlertDialog`）。
//! 通用跨平台 Dialog / AlertDialog 请直接使用 `ui::dialog` / `ui::alert_dialog`（来自 `nsh-longbridge`）。

/// 系统原生弹窗 / ActionSheet（iOS `UIAlertController` / Android `AlertDialog`），直接透传 `nsh_base::alert_dialog`。
pub use nsh_base::alert_dialog as native_dialog;

#[cfg(target_os = "android")]
mod android;

/// 展示带圆角按压反馈、纵向操作菜单的 Android 系统对话框。
/// 其他平台和输入弹窗沿用 NSH。需要手动 closer 时直接使用选项的 show()。
pub async fn show_native_dialog(
    options: nsh_base::AlertDialogOptions,
) -> Result<nsh_base::AlertDialogResult, String> {
    #[cfg(target_os = "android")]
    if options.input.is_none() && !options.actions.is_empty() {
        return android::show(options).await;
    }
    options.show().await
}
