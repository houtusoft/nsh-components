# 开发指南

## 准备与启动

库开发需要支持 Edition 2024 的 Rust 工具链。示例以 [NSH CLI 0.11.0](https://github.com/longbridge/nsh) 和 [nsh-build 0.1.0](https://github.com/ploytoy-org/nsh-build) 为基线。移动端使用 Rust nightly。只构建库时无需安装移动端 SDK、JS 工具链或检出其他业务仓库。

以下命令从仓库根目录执行。唯一示例应用位于 `examples/gallery`，移动端使用自有 Xcode 和 Gradle 工程，桌面使用官方 NSH CLI。

## NSH 0.11 依赖

[上游修复 #6855](https://github.com/longbridge/nsh/issues/6855) 已包含在 crates.io 的 `nsh-platform-ios 0.11.0` 中。升级到 0.11 的应用可以移除原有的 iOS 18 导航栏补丁。

组件库直接使用 [nsh-ui 0.2.0 的官方提交](https://github.com/native-shell/nsh-ui/commit/a76fd460eb052afaca003ace4aa7ac48a66b3372)，与应用共享同一套 NSH 0.11 类型。首次构建需要访问 GitHub。发布到 crates.io 前需确认兼容版本已发布并切换到注册表依赖。`ui::tabs()` 在 nsh-base 上独立实现水平选项卡，`ui::nsh_tabs()` 保留上游实现。Gallery 和本库默认主题已设置 `dialog-from-press` 为 0。直接使用上游主题的宿主可调用 `tokens.set_number("dialog-from-press", 0.)`。

升级 NSH CLI 后，使用支持 `upgrade` 的 nsh-build 核对两个自有工程并同步版本记录。该操作不会更新 Cargo 依赖。

```sh
nsh-build --project-root examples/gallery upgrade --dry-run
nsh-build --project-root examples/gallery upgrade
nsh-build --project-root examples/gallery doctor
```

Android 的原生滚动容器会把顶部 `content_inset` 转成平台内边距，NSH 浮层锚点计算不会包含这段位移。Gallery 详情页把顶部避让设在滚动内容的 `padding` 上。iOS 继续使用 `content_inset`，NSH 回报的顶部安全区已经扣除导航栏占用的布局高度。

Gallery 在 iOS 15 上保留调试首页和「组件示例」目录的大标题滚动效果。大标题折叠后仍由 UIKit 管理。使用小标题的详情页和 Sheet 内页面关闭 `header_transparent` 与 `header_background_on_scroll`，设置标题前景色，保留 UIKit 默认背景材质。NSH 0.11 在仅设置 tint 时会让系统自行决定滚动边缘的外观，指定标题色后会为常规和滚动边缘显式设置相同材质。iOS 16 起保留原有滚动行为。升级 NSH 时在 iOS 15 上检查首页、Select、主题切换和 Stack Sheet 的顶部留白、上下滚动和侧滑返回。

## Gallery 示例应用

已安装 nsh-build 时可以跳过第一条。

```sh
cargo +nightly install --locked --git https://github.com/ploytoy-org/nsh-build.git
nsh --version
nsh-build --version
rustup target list --installed --toolchain nightly
nsh-build --project-root examples/gallery doctor
```

`examples/gallery/` 是含 nsh.json 的应用根目录。进入该目录后可省略 `--project-root examples/gallery`。两端已有模板 3、native 协议 2 的工程，请使用支持该协议的 nsh-build，不需要再次运行 init。doctor 检查工具环境和受管脚本校验值，签名与设备可用性另外验证。

### iOS 真机与模拟器

在 macOS 安装 Xcode、相应的模拟器运行时和所需的 Rust 目标。Apple Silicon 模拟器使用 aarch64-apple-ios-sim，iPhone 使用 aarch64-apple-ios。

```sh
rustup target add --toolchain nightly aarch64-apple-ios-sim aarch64-apple-ios
nsh-build --project-root examples/gallery dev ios
```

- 用方向键选择真机或模拟器，回车确认后构建、安装并启动 Debug 应用，默认跟随日志。按 Esc 或 q 取消。只需启动可追加 `--no-logs`。
- 真机需要在 Xcode 中完成配对，按系统要求打开开发者模式，准备 Debug 标识 `com.ploytoyorg.nshcomponents.example.nshdebug` 的签名和描述文件。可通过本机环境变量 `NSH_IOS_TEAM` 指定团队，或在已忽略的 `examples/gallery/platform/ios/Local.xcconfig` 中写入 `DEVELOPMENT_TEAM = 你的团队ID`。不要把本地团队信息写入共享工程。
- 从 Xcode 打开 `examples/gallery/platform/ios/nsh-components-example.xcodeproj`，使用同名 Scheme。真机架构的无签名构建仅验证编译和链接，无法验证安装、启动、手势和系统外观。

### Android

准备 JDK 17、Android SDK 36、Platform Tools、NDK 27.0.12077973 以及目标 ABI 对应的 Rust 工具链。以下以 arm64 为例。

```sh
rustup target add --toolchain nightly aarch64-linux-android
nsh-build --project-root examples/gallery dev android
```

选择已授权且在线的 adb 设备。Debug 只构建所选设备的 ABI。也可在 Android Studio 打开 `examples/gallery/platform/android/`，使用随工程提供的 Gradle Wrapper。两端 IDE 找不到工具时，可将 `NSH_BUILD_BIN` 设置为本机 nsh-build 可执行文件的绝对路径。

Gallery 在 Android 主清单启用 `android:enableOnBackInvokedCallback="true"`。使用支持该字段的 nsh-build 时，即使 NSH 版本不变，也可以用 `nsh-build --project-root examples/gallery upgrade android` 补齐缺省值。Android 13 起 NSH 处理系统返回回调，Android 14 起支持手势预览。验收时从子页侧滑回首页，再滑一次应能回到桌面。Sheet 内有子页时，应先返回上一级，弹窗或菜单打开时应先关闭弹层。Android 14 及以上分别检查 Stack Sheet 子页、根页和 Select 面板。子页返回预览期间面板应保持原位，根页和 Select 确认关闭时应继续向下退出。取消后恢复原位。另测键盘展开时先收起键盘。

### 只编译与官方 CLI

```sh
nsh-build --project-root examples/gallery build ios --no-install
nsh-build --project-root examples/gallery build android --no-install
```

以上命令编译 Release 并跳过安装。iOS 目标为 iphoneos，仍可能需要签名。交互终端中省略 `--no-install` 会进入设备选择，可能安装同标识的 Release 应用。构建缓存和导出的分发包分别位于 `examples/gallery/target/`、`examples/gallery/dist/`，Android 工程另有自己的 build 目录。

移动端 `build` 默认从应用中剥离非必要的原生符号。调试时可追加 `--keep-symbols`，Android 通用 APK 的体积会显著增加。需要发布包和匹配的独立符号时直接执行以下命令。

```sh
nsh-build --project-root examples/gallery package android
nsh-build --project-root examples/gallery package ios
```

Android 默认在 `examples/gallery/dist/android/local/` 导出通用 `app-release.apk`、arm64-v8a、armeabi-v7a、x86_64 三个独立 APK、AAB 和 `native-debug-symbols.zip`。开发签名用于本地验收和默认的 Gallery 示例发布，跨构建可能需要卸载重装。配置正式签名后改用 `dist/android/distribution/` 的 APK 分发，AAB 供 Google Play 使用，调试符号单独归档。iOS 默认使用 debugging 导出，只有描述文件允许的设备可安装 IPA。保留对应的 xcarchive 和 dSYM。

```sh
(cd examples/gallery && nsh build)
(cd examples/gallery && nsh run)
(cd examples/gallery && nsh run --target ios)
```

第一条生成应用描述和资源，不能证明最终链接或界面交互正确。第二条在桌面运行，也可使用 `nsh-build --project-root examples/gallery dev`。第三条在 NSH 0.11.0 使用 iOS 模拟器。官方 CLI 使用自己的构建流程，验证自有工程时请走 nsh-build 或 IDE。切换构建方式前等待上一轮结束，避免同时生成同一应用的描述文件。

启动后检查窗口出现「组件示例」，进入 Switch 后点击 SM，检查 MD 和 LG 同步切换，返回后可再次进入，切换系统明暗外观后文字仍可读。

GitHub Actions 发布 Gallery 的步骤、签名要求和产物清单见[发布指南](release.md)。

## 日常验证

以下命令从仓库根目录执行。示例配置检查使用 Python 3 标准库和 Cargo metadata，检查应用标识、功能开关、平台目录和默认发布范围。

```sh
python3 examples/check.py
cargo fmt --all --check
cargo test -p nsh-components
cargo test -p nsh-components --features gallery
cargo check -p nsh-components --features full
cargo check -p nsh-components-example
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo package --allow-dirty -p nsh-components --list
```

最后一条仅列出发布内容。检查包含 gallery 源码，排除 examples、.agents、内部设计和临时文件。正式发布前在工作区外解包验证，确认全新消费者只依赖主包即可调用所需 API。

| 功能组合 | 可访问 gallery | 主包请求上游 7 个扩展功能 |
| --- | --- | --- |
| 默认 | 否 | 否 |
| gallery | 是 | 否 |
| full | 否 | 是 |
| gallery、full | 是 | 是 |

应用和 CLI 生成的 runner 也可能开启上游功能。Cargo 会合并同一次构建中对相同依赖启用的功能，示例应用开启了 gallery 和 full，检查默认库时单独指定 `-p nsh-components`。需要追踪来源时用 `cargo tree -p nsh-components -e features`，并对照宿主的实际构建图。

## 添加组件

1. 在 [设计清单](superpowers/specs/2026-12-17-nsh-components-design.md) 查找对应示例和平台策略。先检查 `base` 或 `core` 是否已有同等能力。以可观察的行为和公开类型确定测试。
2. 在 `src/ui/` 导出公开入口。可沿用外观时透传，增加默认样式时尽量返回上游 Builder。使用 NSH 响应式绑定读主题，覆盖禁用、选中、焦点、键盘和触摸状态。
3. 在 `src/gallery/` 添加可嵌入示例。使用稳定 key，目录与实际页面遵循相同的 feature 和平台条件。共享实现与原生实现要能区分。保持普通应用无需初始化示例。
4. 在 `tests/` 验证消费者可调用的接口。交互另外通过示例或 NSH 测试验证。涉及原生控件时记录系统版本、运行目标、转场取消、卸载和资源释放情况。
5. 同步 README、结构说明和必要的设计记录。区分已完成、计划中和仅验证编译的能力。

## 原生与打包排查

先核对目标 Cargo 依赖图、NSH CLI 生成的注册调用，再核对应用最终链接和打包结果。只读查看生成物。库的原生注册、Cargo 编译和 Xcode 或 Gradle 最终打包需要分别验证。Gallery 应用使用 nsh-build 调用官方 CLI 生成 Rust 入口，再由 Xcode 或 Gradle 完成打包。检查 `examples/gallery/.nsh/mobile/` 中的注册调用和最终应用中的资源。组件所需的源文件、链接项和资源应由主库交付，避免仅在示例工程中手工添加。若新增 `package.metadata.nsh` 声明，需对照[兼容边界](superpowers/specs/2026-12-17-nsh-components-design.md#nsh_build-的兼容边界)逐项验证。nsh-build 仓库的 `docs/native-inputs.md` 记录字段与预检方法。对 NSH 0.9.0 的重定向包，工具核实原始来源后可补回缺失的声明。用 `inspect --json` 查看条目的 `recovered` 标记。
