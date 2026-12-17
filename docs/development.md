# 开发指南

## 准备与启动

库开发需要支持 Edition 2024 的 Rust 工具链。示例以 [NSH CLI 0.9.0](https://github.com/longbridge/nsh) 和 [nsh_build 0.1.0](https://github.com/luoluoqixi/nsh_build) 为基线。移动端使用 Rust nightly。只构建库时无需安装移动端 SDK、JS 工具链或检出其他业务仓库。

以下命令均从仓库根目录执行。两个应用可分别构建，采用同一套组件和主题。请勿在 standalone 下执行 nsh_build init。

## 无自有工程 · examples/standalone

使用官方 NSH CLI，应用 ID 为 `com.luoluoqixi.nshcomponents.standalone`。根据目标准备对应 SDK。首次打包某个平台时，官方 CLI 可能会联网安装对应 runtime。前两条只检查 Rust 和生成描述，后两条用平台工具生成安装产物，不自动安装。

```sh
cargo check -p nsh-components-standalone
(cd examples/standalone && nsh build)
(cd examples/standalone && nsh package --target ios-simulator -o dist/ios-simulator)
(cd examples/standalone && nsh package --target android --abi arm64-v8a -o dist/android)
```

在该目录执行 `nsh run` 启动桌面，`nsh run --target ios` 使用模拟器，`nsh run --target android` 使用 Android 设备。官方 CLI 可以打包 iOS 应用，0.9.0 的 run 命令不提供 iPhone 真机选择。使用支持托管 Debug 的 nsh_build 时，也可从仓库根运行 `nsh_build --project-root examples/standalone dev ios --managed` 或将 ios 换为 android。

## 自有工程 · examples/owned

已安装 nsh_build 时可以跳过第一条。

```sh
cargo +nightly install --locked --git https://github.com/luoluoqixi/nsh_build.git
nsh --version
nsh_build --version
rustup target list --installed --toolchain nightly
nsh_build --project-root examples/owned doctor
```

`examples/owned/` 是含 nsh.json 的应用根目录。进入该目录后可省略 `--project-root examples/owned`。两端已有模板 3、native 协议 2 的工程，请使用支持该协议的 nsh_build，不需要再次运行 init。doctor 检查工具环境和受管脚本校验值，签名与设备可用性另外验证。

### iOS 真机与模拟器

在 macOS 安装 Xcode、相应的模拟器运行时和所需的 Rust 目标。Apple Silicon 模拟器使用 aarch64-apple-ios-sim，iPhone 使用 aarch64-apple-ios。

```sh
rustup target add --toolchain nightly aarch64-apple-ios-sim aarch64-apple-ios
nsh_build --project-root examples/owned dev ios
```

- 用方向键选择真机或模拟器，回车确认后构建、安装并启动 Debug 应用，默认跟随日志。按 Esc 或 q 取消。只需启动可追加 `--no-logs`。
- 真机需要在 Xcode 中完成配对，按系统要求打开开发者模式，准备 Debug 标识 `com.luoluoqixi.nshcomponents.example.nshdebug` 的签名和描述文件。可通过本机环境变量 `NSH_IOS_TEAM` 指定团队，或在已忽略的 `examples/owned/platform/ios/Local.xcconfig` 中写入 `DEVELOPMENT_TEAM = 你的团队ID`。不要把本地团队信息写入共享工程。
- 从 Xcode 打开 `examples/owned/platform/ios/nsh-components-example.xcodeproj`，使用同名 Scheme。真机架构的无签名构建仅验证编译和链接，无法验证安装、启动、手势和系统外观。

### Android

准备 JDK 17、Android SDK 36、Platform Tools、NDK 27.0.12077973 以及目标 ABI 对应的 Rust 工具链。以下以 arm64 为例。

```sh
rustup target add --toolchain nightly aarch64-linux-android
nsh_build --project-root examples/owned dev android
```

选择已授权且在线的 adb 设备。Debug 只构建所选设备的 ABI。也可在 Android Studio 打开 `examples/owned/platform/android/`，使用随工程提供的 Gradle Wrapper。两端 IDE 找不到工具时，可将 `NSH_BUILD_BIN` 设置为本机 nsh_build 可执行文件的绝对路径。

### 只编译与官方 CLI

```sh
nsh_build --project-root examples/owned build ios --no-install
nsh_build --project-root examples/owned build android --no-install
```

以上命令编译 Release 并跳过安装。iOS 目标为 iphoneos，仍可能需要签名。交互终端中省略 `--no-install` 会进入设备选择，可能安装同标识的 Release 应用。构建缓存和导出的分发包分别位于 `examples/owned/target/`、`examples/owned/dist/`，Android 工程另有自己的 build 目录。

```sh
(cd examples/owned && nsh build)
(cd examples/owned && nsh run)
(cd examples/owned && nsh run --target ios)
```

第一条生成应用描述和资源，不能证明最终链接或界面交互正确。第二条在桌面运行，也可使用 `nsh_build --project-root examples/owned dev`。第三条在 NSH 0.9.0 使用 iOS 模拟器。官方 CLI 使用自己的构建流程，验证自有工程时请走 nsh_build 或 IDE。切换构建方式前等待上一轮结束，避免同时生成同一应用的描述文件。

启动后检查窗口出现「组件示例」，按钮第一次点击显示 1，后续每次增加 1，切换系统明暗外观后文字仍可读。

## 日常验证

以下命令从仓库根目录执行。可选的双示例检查使用 Python 3 标准库和 Cargo metadata，检查应用标识、功能开关、平台目录和默认发布范围。

```sh
python3 examples/check.py
cargo fmt --all --check
cargo test -p nsh-components
cargo test -p nsh-components --features gallery
cargo check -p nsh-components --features full
cargo check -p nsh-components-example
cargo check -p nsh-components-standalone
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

先核对目标 Cargo 依赖图、NSH CLI 生成的注册调用，再核对应用最终链接和打包结果。只读查看生成物。库的原生注册、Cargo 编译和 Xcode 或 Gradle 最终打包需要分别验证。owned 使用 nsh_build 调用官方 CLI 生成 Rust 入口，再由 Xcode 或 Gradle 完成打包。检查 `examples/owned/.nsh/mobile/` 中的注册调用和最终应用中的资源。standalone 通过官方 CLI 打包后对照相同页面的行为，确认组件没有依赖 owned 中手工添加的源文件、链接项或资源。若新增 `package.metadata.nsh` 声明，需对照[兼容边界](superpowers/specs/2026-12-17-nsh-components-design.md#nsh_build-的兼容边界)逐项验证。nsh_build 仓库的 `docs/native-inputs.md` 记录字段与预检方法。对 NSH 0.9.0 的重定向包，工具核实原始来源后可补回缺失的声明。用 `inspect --json` 查看条目的 `recovered` 标记。
