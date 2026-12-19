# 进度与验收

## 2026-12-19 升级 NSH 0.10.1 并重构为 `nsh-longbridge` 薄封装

- **底座升级与薄封装重构**：依赖升级至 `nsh-core`/`nsh-base`/`nsh-platform-*` 0.10.1（本机 CLI `nsh 0.10.1 (b799cb0)`），引入 `nsh-longbridge`（锁定 `e5a0b3eb`）作为标准样式与动效底座，通过 `nsh_components::longbridge` 与 `nsh_components::ui` 完整重导出全部 56 个标准组件（包含原有 50 项未覆盖的 `DataTable`、`Command`、`Tree`、`Calendar`、`DatePicker`、`Combobox`、`FileUpload`、`NumberInput`、`TimeField`、`DescriptionList`、`Empty`、`FilterChip`、`HoverCard`、`Kbd`、`Pagination`、`SelectionBar`、`Shimmer`、`Stepper`、`Table`、`ButtonGroup` 等）。
- **精简并增强自有原生与扩展能力**：
  - 删除已由 `nsh-longbridge` 或 NSH 0.10 原生覆盖的重复实现（`close-button`、`tag-group`、`text`、`surface`、`pressable-feedback`、`scroll-shadow`、`input-otp`、`menubar`），净精简代码超过 4,400 行。
  - 保留并精炼 6 项专属能力：`NativeList`（新增 `ListKind::Color` / `ListRow::color` / `ListAction::Color` 与 `ColorPicker` 联动，iOS `table.m` 新增色点与 Hex 右侧配件，修复输入框硬编码宽度）、`NativeDialog`、`GlassEffect`、`ColorPicker`（改用 `nsh-longbridge` 令牌并移除 144-View 色环 hack）、`Link`、`SearchField`（`InputGroup` 预设函数）。
  - 保留移动端原生扩展：`system_button`（含 iOS 26 `Glass` / `ProminentGlass`）、`system_switch`、`system_slider`、`native_select`（修复 `Select.m` `UITableViewCell` 复用，桌面端自动回退 `nsh-longbridge::Select`）、独立 `NativeSheet` / `native_sheet()`（iOS 原生 `PageSheet`/`FormSheet`，非 iOS 平台自动回退通用 `nsh-longbridge::Sheet`），并保留原生 Toast 扩展口子（`ui::native_toast_banner` / `nsh-components/toast`）供后续对标 Burnt，自绘 Toast 完全改用 `nsh-longbridge::Toaster`。
- **Gallery 重构（63 项）**：对标 `rn-ui-kit` 调试首页结构，提供「组件示例 / 组件总览 / 关于 / 主题切换 / 分区嵌套 NativeSheet / 以 NativeSheet 打开调试首页」，全部使用原生 `nav_stack` + `NativeList` + 顶部滚动边缘透明导航栏 + 全局 `ui::toaster()`。
- **本轮验证结果**：
  - 工作区配置与格式：`python3 examples/check.py`（2 项通过）、`cargo fmt --all --check` 通过、`nsh-build --project-root examples/gallery doctor` 通过（识别 NSH 0.10.1 与两端模板 3 / 协议 2）。
  - 单元与 Headless 集成测试：默认特性 10 项测试全部通过；开启 `gallery` 共 47 项测试全部通过（覆盖 63 项路由、桌面 `nav_stack` 与 `NativeSheet` 跨平台回退/iOS 原生通道、主题对比度、`NativeList` 推入/拒绝/编辑/`ColorPicker` 行联动、表单/弹层/菜单/原生弹窗请求等）。
  - 编译与静态分析：`--features full`、`nsh-components-example`、全工作区严格 `clippy --all-targets --all-features -- -D warnings`、iOS 模拟器目标（`aarch64-apple-ios-sim`）与 Android 目标（`aarch64-linux-android`）均零告警通过。
- **iOS 18 交互返回临时补丁与真机核对**：针对 iOS 18.7.8 真机（iPhone 13 Pro）上 `headerLargeTitle` 页面滚动折叠后交互侧滑返回时大标题提前弹出与导航栏失透的问题（已提交上游 [longbridge/nsh#6855](https://github.com/longbridge/nsh/issues/6855)），在 `houtusoft/nsh` 基于 `v0.10.1` 维护极简补丁分支 `patch/v0.10.1-ios18-nav`（仅将 `RootView::observe_keyboard` 对 `keyboardLayoutGuide` 的访问限定在 iOS 26+，并保持内部 `nsh-*` 依赖指向 crates.io `0.10.1` 避免重复 crate），根 `Cargo.toml` 通过 `[patch.crates-io]` 引用，且 `nsh-build` 会透传至移动端生成的 `Cargo.toml`。此前同份 `surface.rs` 补丁已在 iPhone 13 Pro（iOS 18.7.8）真机验证修复有效；切换为远程 git 补丁后已验证 `cargo check`（`aarch64-apple-ios-sim` / `aarch64-apple-ios`）、`nsh-build inspect ios`（生成 `Cargo.lock` 中所有 `nsh-*` 零重复且解析至 `#b5c32b9f`）、`python3 examples/check.py`、`cargo fmt --all --check`、默认与 `gallery` 测试、全工作区严格 `clippy` 均通过。
- **组织迁移与标识更新**：已将仓库、`nsh-build`、`app-scripts` 与临时 `nsh` 补丁仓统一迁至 `houtusoft` 组织，`examples/gallery` 应用标识更新为 `com.houtusoft.nshcomponents.example`（Debug 为 `com.houtusoft.nshcomponents.example.nshdebug`），并通过 `nsh-build init` 隔离生成同步了受管脚本与 `LICENSE`。
- **未覆盖范围**：切换为远程 git 补丁与新应用标识后本轮未重新向 iOS 真机/模拟器安装运行，亦未在 Android 真机及桌面真实窗口中启动运行态 UI。

---

[首批计划](superpowers/plans/2026-12-17-wave1.md)对应 50 个 key。首版实现与示例已接入，页面可达、交互和视觉对标分别验收。

## 组件分组

[controls](controls.md) · [lists](lists.md) · [inputs](inputs.md) · [choices](choices.md) · [display](display.md) · [layout](layout.md) · [feedback](feedback.md) · [menus](menus.md) · [dialogs](dialogs.md) · [selection](selection.md)

## 首版集成

- iOS 通过 WDA 触摸依次打开 50 页并检查返回入口，另点按 NativeList 的导航行进入详情，点击返回列表后重新出现导航行。WDA 从左边缘横滑到 64 点后仍在详情页，再滑至 399 点后回到列表。另用模拟器录屏以每秒 8 帧抽查，导航行由白变灰，返回转场中逐渐恢复白色。

- 开启 gallery 的 61 项测试通过。全工作区 Clippy 严格检查通过。三种桌面环境采用 Headless，仍需真实窗口检查。
- iOS 模拟器和 Android arm64 Debug 构建、安装、启动成功。Android 真机锁屏，未确认交互。iOS 26.4.1 使用 WDA 16.15.3，设备 4ECC28CC-9EF9-4A24-8C0F-E2660D2EE168，应用 com.luoluoqixi.nshcomponents.example.nshdebug。
- 主色采用 OKLab 混色，测试检查明暗文字对比度及保留宿主扩展令牌。原生色彩、触感、侧滑取消后的选中颜色、读屏和输入法仍需逐项核对。
- NativeList 部分示例以菜单替代选色与滚轮，缺少下拉刷新等场景。玻璃组合未实现融合，按压涟漪从中心开始。具体差异见各组文档。

## 2026-12-17 统一示例入口

仓库只保留 `examples/gallery` 自有工程示例。主库的可嵌入页面仍在 `src/gallery`，默认关闭。迁移后通过工作区配置检查、两端 doctor 和 inspect、iOS arm64 模拟器 Debug 无签名构建及 Android arm64-v8a Debug 构建。两端应用资源中的标识均为 `com.luoluoqixi.nshcomponents.example.nshdebug`。本轮未安装应用或验证真机签名。

## 2026-12-17 自有工程升级

示例应用两端已升级到模板 3、native 协议 2。doctor 和 inspect 均通过。使用共享 Scheme 构建了 arm64 模拟器 Debug 应用，使用 Gradle 离线构建了 arm64-v8a Debug APK。两端均保留 `com.luoluoqixi.nshcomponents.example.nshdebug` 与版本 0.1.0 (1)。本轮未安装应用，未验证签名分发。示例没有触发重定向声明恢复，该场景由 nsh-build 的依赖图测试单独覆盖。

## 2026-12-17 初始自有工程核对

- 对照 rn_ui_kit 8446d11，设计中的 50 个 key 与 catalog.ts 一致，9 个预设名称和颜色与 accent_theme.ts 一致。参考清单只代表覆盖目标。实际页面按分组、状态、操作反馈及平台差异逐页验收。
- 默认库和 gallery 的公开接口测试分别通过 1 项和 2 项。full、自有工程示例、格式和全功能 Clippy 检查通过。主包发布清单为 11 项，包含可选 gallery 源码，排除示例及其平台工程。
- nsh-build 0.1.0 的 doctor 识别两端模板 2、协议 1。iOS 选择器已列出真机和模拟器，选择取消后未向真机安装应用。两端生成的 Rust 入口均含主包注册调用。
- 官方 `nsh build` 生成示例描述成功。Xcode 和 Gradle 通过 nsh-build 的 native 回调完成 Debug 构建。iOS 模拟器、iPhone 均已验证 arm64 无签名链接和应用标识。Android arm64-v8a APK 含 libnsh.so、classes.dex 和匹配应用标识的 assets/nsh/app.json。
- 在 iPhone 15 Pro 模拟器（iOS 18.1）运行上述 Debug 应用，连续触摸两次计数从 0 到 1 再到 2。切换深色外观后背景、文字和按钮同步变化，计数仍为 2。iOS 26.4 临时模拟器首次启动时系统迁移未完成，未验证该版本的运行效果。
- 未覆盖 iPhone 签名及真机运行、Android 交互、桌面交互和 Release。现有首页只验证共享按钮、状态与主题绑定，不代表原生控件已完成。
- 当前示例不需要额外打包字段。官方 metadata、最终链接参数、Android 库与配置合并由 nsh-build 仓库的 `docs/mobile-requirements.md` 跟踪。

## 下一步验收

用最小原生控件证明单依赖接入能传递事件和释放资源，再验证 UIKit 分组列表的导航高亮。检查推入、完整返回、取消侧滑再返回、异步拒绝、滚动复用和 Sheet 内导航。Android 和桌面验证共享分组布局与相同的 Rust 回调。原生分支无法满足行为时记录缺口，保留共享路径供其他页面继续开发。
