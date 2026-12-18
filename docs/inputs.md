# 输入组件

组件在默认构建中可用，示例需要 gallery。桌面使用 NSH 输入后端，iOS 和 Android 由 NSH 的 Input 对接 UITextField、UITextView 和 EditText。标签、前后缀、错误说明、清除按钮与验证码格子采用共享布局，无需额外注册。

| 示例 key | ui 入口 | 主要行为 |
| --- | --- | --- |
| input | input() | 带主题颜色的单行 Input，保留 value、default_value 和事件 |
| text-area | text_area(rows) | 多行输入，按行数估算最小高度，示例按 UTF-16 计数 |
| input-group | input_group(editor) | 在同一边框内插入 prefix 与 suffix，支持交互按钮 |
| input-otp | input_otp(length) | 返回 OtpInputElement，支持分组、遮罩、粘贴、完成事件 |
| text-field | text_field(name, editor) | 标签、必填标记、辅助说明、动态校验和错误信息 |
| label | label(name, target) | 通过 ElementRef 将点击焦点交给输入框，组合字段自动关联 |
| search-field | search_field(query, editor, on_clear) | 输入和清除共享 Signal，提交由 editor.on_submit 处理 |

组合字段接收 base::input()，外层负责边框，内部输入保留键盘类型和多行配置。外层 disabled(true) 会同时禁止编辑。直接使用独立 Input 时，若需要彻底禁止输入，组合 disabled(true) 和 readonly(true)。只读搜索请同时调用 without_suffix() 隐藏清除按钮。required(true) 仅添加标记，业务校验交给 validation。

```rust
use nsh_components::{base, core::prelude::*, ui};

pub fn name_field() -> impl IntoElement {
    ui::text_field("工作区名称", base::input().placeholder("为工作区命名"))
        .required(true)
        .description("可在设置中随时修改。")
}
```

验证码遵循 NSH 的规范化规则，字母转为大写，连接符等非字母数字字符会被过滤。示例使用六位分组数字、四位 PIN 和六位邀请码。搜索示例在移动端清除时请求选择触觉反馈。

运行 `cargo test --features gallery --test inputs` 检查七页的预览、计数、粘贴、聚焦命令、密码显示切换、邮箱校验、搜索提交与清空、禁用和明暗切换。Headless 使用 320 点宽的 macOS 桌面环境。仍需在实际平台验证输入法、系统键盘避让、验证码自动填充、读屏、触觉反馈和密码切换时的光标位置。
