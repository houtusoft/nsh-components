# 进度与验收

当前为工程骨架。安装和运行方式见[开发指南](development.md)，组件行为与平台分工见[完整设计](superpowers/specs/2026-12-17-nsh-components-design.md)。下表按已验证的能力记录，更新时区分公开接口、编译、实际运行和交互。

| 范围 | 当前可用 | 仍需验证或开发 |
| --- | --- | --- |
| 发布与依赖 | 单库默认关闭 gallery 和 full，两个示例通过 path 引用并启用两项 | 发布前复验 Git 引用、解包消费和原生源文件是否随包交付 |
| 上游 API | base、core 可访问已启用的上游 API，full 汇总 7 个功能，ui 透传 button、text、view | 逐族盘点 NSH 全部可视组件，补默认样式、保留 Builder 与示例 |
| 主题 | 沿用 NSH 主题和响应式读取，嵌入无需 Provider | 9 个预设、自定义主色、明暗生成、对比度、恢复宿主主题和系统控件同步 |
| 示例 | gallery::home() 提供主题绑定及计数，独立应用负责窗口 | 50 个参考入口与 NSH 扩展目录、按 key 打开单页、普通导航和 Sheet 内嵌入 |
| 原生接入 | owned 维护两端工程，standalone 走官方 CLI，两者都能发现主包的空注册入口 | 原生 Switch 事件、Objective-C 工厂及释放、JNI 回调、现有 NSH 能力复用 |
| 组件 | 交互目标和各平台回退规则已写入设计 | 首先验证 NativeList 转场，随后补齐 Button、Slider、Select、ContextMenu、Sheet、Toast、Dialog 等 |
| TSX 与业务 | 以纯 Rust 为主，库不依赖业务仓库 | Rust API 和跨平台回归稳定后统一增加可选 TSX，LonaNote 继续只用 Rust |

## 2026-12-17 自有工程升级

owned 两端已升级到模板 3、native 协议 2。doctor 和 inspect 均通过。使用共享 Scheme 构建了 arm64 模拟器 Debug 应用，使用 Gradle 离线构建了 arm64-v8a Debug APK。两端均保留 `com.luoluoqixi.nshcomponents.example.nshdebug` 与版本 0.1.0 (1)。本轮未安装应用，未验证签名分发。示例没有触发重定向声明恢复，该场景由 nsh_build 的依赖图测试单独覆盖。

## 2026-12-17 双示例核对

- 两个应用都通过 cargo check 和官方 nsh build。双示例配置检查通过。主库发布清单仍为 11 项，不含 examples。公开 API 测试、格式与全功能 Clippy 通过。
- 迁移至 examples/owned 后重新验证了 doctor、Xcode 模拟器 arm64 Debug 和 Gradle arm64-v8a Debug 构建。保留原应用名称、标识和模板协议。
- examples/standalone 由官方 CLI 打包，不依赖 owned 或 nsh_build。生成的 iOS 和 Android 入口均含主库注册调用。后续用同一应用验证拟议的托管模式，保留官方构建作为对照。
- 在同一台 iPhone 15 Pro 模拟器（iOS 18.1）同时安装并分别启动两套应用。核对 Info.plist 和 app.json 中的标识，owned Debug 使用 .example.nshdebug，standalone 使用 .standalone。两边均显示同一 Gallery 首页及初始计数 0。本轮未重复验证点击、外观切换或 iPhone 真机签名与安装。
- 两套示例的 Android arm64-v8a APK 均已生成。使用 aapt 和 ZIP 检查确认各自包名与 assets/nsh/app.json 一致，均含 lib/arm64-v8a/libnsh.so 和 classes.dex。standalone 首次打包由官方 CLI 自动安装 Android runtime。两份 APK 均使用调试签名，未验证 Android 界面交互、正式签名或商店分发。

## 2026-12-17 初始自有工程核对

- 对照 rn_ui_kit 8446d11，设计中的 50 个 key 与 catalog.ts 一致，9 个预设名称和颜色与 accent_theme.ts 一致。参考清单只代表覆盖目标。实际页面按分组、状态、操作反馈及平台差异逐页验收。
- 默认库和 gallery 的公开接口测试分别通过 1 项和 2 项。full、自有工程示例、格式和全功能 Clippy 检查通过。主包发布清单为 11 项，包含可选 gallery 源码，排除示例及其平台工程。
- nsh_build 0.1.0 的 doctor 识别两端模板 2、协议 1。iOS 选择器已列出真机和模拟器，选择取消后未向真机安装应用。两端生成的 Rust 入口均含主包注册调用。
- 官方 `nsh build` 生成示例描述成功。Xcode 和 Gradle 通过 nsh_build 的 native 回调完成 Debug 构建。iOS 模拟器、iPhone 均已验证 arm64 无签名链接和应用标识。Android arm64-v8a APK 含 libnsh.so、classes.dex 和匹配应用标识的 assets/nsh/app.json。
- 在 iPhone 15 Pro 模拟器（iOS 18.1）运行上述 Debug 应用，连续触摸两次计数从 0 到 1 再到 2。切换深色外观后背景、文字和按钮同步变化，计数仍为 2。iOS 26.4 临时模拟器首次启动时系统迁移未完成，未验证该版本的运行效果。
- 未覆盖 iPhone 签名及真机运行、Android 交互、桌面交互和 Release。现有首页只验证共享按钮、状态与主题绑定，不代表原生控件已完成。
- 当前示例不需要额外打包字段。官方 metadata、最终链接参数、Android 库与配置合并、可选托管宿主由 nsh_build 仓库的 `docs/mobile-requirements.md` 跟踪。

## 下一步验收

用最小原生控件证明单依赖接入能传递事件和释放资源，再验证 UIKit 分组列表的导航高亮。检查推入、完整返回、取消侧滑再返回、异步拒绝、滚动复用和 Sheet 内导航。Android 和桌面验证共享分组布局与相同的 Rust 回调。原生分支无法满足行为时记录缺口，保留共享路径供其他页面继续开发。
