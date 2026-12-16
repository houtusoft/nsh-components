# nsh-components 组件库设计

2026-12-17 · 单库方案 · 依据 NSH 0.9.0（24aaed6）、rn_ui_kit（8446d11）与 nsh_build（18fea10）。本文描述目标架构，实际完成范围以仓库 README 和代码为准。上游源码链接固定到上述 NSH 版本。

## 目标与约束

先在独立仓库把组件、主题和示例做成熟，再接入 LonaNote。应用通过一个 Cargo 依赖获得公开 Rust API，使用 NSH CLI 的纯 Rust standalone 入口。开发时用 path，发布验证 Git 和打包后的 crate。普通接入无需应用复制组件源码、编辑生成文件、逐个注册组件或依赖 LonaNote。手写宿主绕过 NSH CLI 时需要显式注册，不承诺 Cargo 本身能触发 UI 注册。

对标 rn_ui_kit 的 50 个示例入口、分组和交互场景，保留原生与共享模式的选择。补齐 NSH 公开组件的访问、主题样式和示例。初始验证平台为 iOS 15+、Android API 26+、macOS、Windows、Linux。Web 与 TUI 暂不列入五端验收。沿用 NSH 语义、类型和交互约定，允许界面细节因系统、字号和输入方式而不同。无需复刻 RN 内部实现或另建布局和导航框架。官方可选 TSX 接口放到最后阶段。

## 实现方案

已选择 B。A 全 Rust 使集成简单，复杂 UIKit 委托和控制器的维护成本较高。B 用 Rust 实现组件和大多数原生适配，复杂 UIKit 由 Objective-C 实现，随 crate 静态编译。C 独立 Swift Package 与 Android Library 适合依赖复杂 SDK 的场景，消费者可能需要配置多套工具。默认采用 B，确有 SDK 需求时再评估 Swift、Java 或 Kotlin，保留单包接入的验收条件。

### 包与依赖方向

采用一个可发布的库包和两个 `publish = false` 的示例应用，同属 Cargo workspace。根目录默认构建库，显式选择示例应用时才启用其依赖的功能。单库只维护一套版本号、文档、依赖和原生注册入口。原三库方案能将示例源码排除在主包之外，但需要维护跨包导出和发布顺序。独立应用独占示例页面会导致其他应用无法嵌入，故选择单库的条件编译模块。

```text
nsh-components/
  Cargo.toml + src/lib.rs   唯一可发布库、公开模块和原生注册入口
  src/ui/                  带样式的组件与组合 API
  src/theme/               NSH 主题及主色生成
  src/gallery/             可选示例目录、页面和小型样例数据
  src/native/              按需增加的原生适配层
  native/ios/ + build.rs   首个 Objective-C 组件接入时增加
  examples/owned/          自有工程示例，含 platform/ios 和 platform/android
  examples/standalone/     无自有工程示例，仅有应用清单和 Rust 入口
  docs/                    项目结构、开发文档、设计和计划
  .agents/skills/          仓库内独立维护的 Superpowers-ZH
```

依赖方向为 `owned、standalone 或其他应用 → nsh-components → nsh-base / nsh-core / 平台后端`。库内 `gallery → ui / theme`，核心代码不反向引用 gallery，也不依赖示例应用。示例使用公开 API，宿主负责窗口、返回与关闭、偏好持久化、平台标识、权限和打包。嵌入时默认继承宿主主题。通过独立消费者测试验证主包导出。

- `gallery` 默认关闭，用 `#[cfg(feature = "gallery")]` 控制整个模块。先提供 `gallery::home()`，随后增加目录和按稳定 key 打开的页面，拟用 `gallery::page(key)`。宿主可在已有导航栈或 Sheet 内打开单页，负责 push、返回和关闭。目录对未知 key 或已关闭的 feature 给出不可用结果，不创建空白页面。专属依赖标记 optional，静态资源引用也受同一条件控制。发布的 crate 包含可选模块源码，体积较大的展示资源留在应用侧，嵌入页面使用可独立工作的轻量内容。
- 根包对 nsh-base 使用 `default-features = false`，转发 editor、rich-editor、term、plot、highlight、emoji-picker、math，`full` 聚合这七项。full 不启用 gallery，gallery 也不隐含 full。页面及目录条目遵循相同 feature 和平台条件。两套示例均打开两者。
- 业务应用可以设置 `ui-gallery = ["nsh-components/gallery"]`。分别检查默认、gallery、full 和组合构建，不能用 workspace 全量构建代替单独的消费测试。Cargo 会合并同一构建图中的 feature，宿主或 NSH runner 可能额外启用上游功能。上线前检查实际产物。

两个示例应用在各自的 `Cargo.toml` 中的接入方式如下。LonaNote 现有 `app/Cargo.toml` 开发时可将路径改为 `../../nsh-components`，默认省略 features。单依赖指在既有 NSH 应用上新增这一个依赖，应用本身仍保留 NSH 入口、宏和平台依赖。

```toml
[dependencies]
nsh-components = { path = "../..", features = ["gallery", "full"] }
```

根包直接依赖 nsh-core，在 src/lib.rs 声明 `#[native_module("nsh-components")]`。当前模块入口为空。实现原生控件时再加入平台 `#[native_components(ios)]`、`#[native_components(android)]`，由小型注册函数委托本包的原生模块。按目标引入匹配版本的平台 crate，关闭其默认 feature，避免意外引入 JS 引擎。只在根包声明本库的模块入口，其他模块由普通 Rust 调用访问。使用独立命名空间如 `nsh-components/list`，避开保留的 `nsh/`。无需将每个纯 Rust Builder 注册成 TSX 组件。NSH CLI 会查找 Cargo 依赖中的模块入口并生成各平台注册调用。两个示例必须通过这条路径运行。正式验证同时检查根库、生成的 runner 和示例应用是否共享同一份 nsh-core、平台后端和组件类型。

## 主题与应用状态

使用 NSH 自己的 `Theme`、`Tokens`、`AdaptiveColor`。静态主题由应用的 nsh.json 配置 theme，使用官方 cssVars 格式。运行时绑定 `.bg(move || theme().primary)`，通过 `set_tokens` 更新当前界面的主题，`set_color_scheme(Appearance::System / Light / Dark)` 控制明暗。组件默认读取当前主题，没有初始化步骤也能使用。组件库不在启动或挂载时重置应用主题。

沿用九个预设名和起始色，具体明暗色由同一套生成器计算。两套示例建议首次展示 ocean，宿主未选择时沿用其原主题。

| mono | ocean | sakura | lavender | sunset | forest | ruby | golden | aqua |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| #52525b | #2563eb | #db2777 | #7c3aed | #d97706 | #059669 | #e11d48 | #ca8a04 | #0891b2 |

- 主操作采用 primary / primary-foreground，菜单与列表悬停采用 accent / accent-foreground，焦点用 ring，弱文字用 muted-foreground。用 card、popover、destructive、input、border、radius、字体等现有令牌。仅缺失的语义如 success、warning 增加可选 token 和默认值。自定义 iOS 控件显式传必要的主色与外观变化，系统选中背景留给 UIKit。
- 提议提供纯函数 `theme::from_seed(seed)` 返回一组覆盖令牌。应用从原始配置取得稳定的基础 tokens，每次以 `overrides.over(&base)` 生成完整主题再调用 set_tokens，复原时直接恢复 base。保留九种预设与不透明 RGB 自定义主色，生成明暗主操作、前景、焦点环和轻强调背景，保持中性容器、字体与应用扩展值。支持显式应用覆盖最后叠加。避免在订阅同一 tokens 的响应式计算中反复写回。优先验证 material-colors 的 HCT 和 tonal palette，算法可替换。用典型颜色、中性灰和极端亮暗种子测试可读性，普通字号主按钮文字对比度目标至少 4.5:1。
- NSH 有 `provide_context / use_context`。只在子树确需共享状态时使用，例如同一组控件、菜单、Toast 展示范围。共享 Toast 需要实际挂载绘制层，提供可选 `toast_host` 和与窗口关联的句柄，不要求每个页面套 Provider。不把窗口状态放到进程级静态单例。原生与共享弹层中的展示目标、队列和销毁按窗口及弹层实例隔离。

## 组件公开面与覆盖

重导出 `pub use nsh_base as base` 以及 `pub use nsh_core as core`，应用可随时访问对应版本及已编译 feature 的完整公开 API。组件库样式版本放在 `nsh_components::ui`，可用 `use nsh_components::ui as ui` 搭配 nsh_core 的 prelude，避免 text、input、button、theme 同名冲突。只做 pub use 无法改变默认样式。

1. 没有视觉外观或完全采用系统表现的 API 直接重导出，例如 nav_stack、nav_page、系统 alert_dialog。
2. 单一外观层能满足需求的组件使用带样式的构造函数，尽量返回原具体 Element 类型，保留事件、插槽、响应式绑定与原 Builder 方法。按键、焦点、禁用、选中与部件样式按需补充，保留调用方覆盖入口。
3. 复杂控件用组合组件或部件样式预设，例如表格、编辑器、Select。新 API 只补上真正的使用差异，复杂业务仍能直接访问 base。原生组件按能力选择 Auto / Basic，确有意义时提供显式 Native 和专用表现枚举，记录不支持的模式和回退。

### 示例目录与验收口径

以 rn_ui_kit 的 src/debug/pages/component_examples/catalog.ts 及 examples 下每页为准，保留以下稳定 key。Tooltip 原版限定 Web，本库提供桌面悬停和键盘示例。平台特有内容在相应平台展示并说明限制。

- 基础与展示：text、icon、surface、separator、link、avatar、badge、chip、card、alert、list-group。
- 操作与输入：button、close-button、pressable-feedback、toggle、toggle-group、input、input-group、input-otp、label、text-field、text-area、search-field。
- 选择：checkbox、radio-group、switch、slider、select、color-picker、tag-group。
- 反馈与浮层：progress、spinner、skeleton、toast、alert-dialog、dialog、native-dialog、sheet、popover、tooltip。
- 菜单、布局与系统：dropdown、context-menu、menubar、accordion、tabs、split-view、scroll-view、scroll-shadow、native-list、glass-effect。

每个 key 对应一张可独立打开的示例页。逐页对照参考应用的示例分组、说明、初始状态和操作结果，保留同页连续展示、原生与共享模式切换及平台限制。一个入口下只展示一个静态控件不能算整页完成。优先核对以下容易遗漏的场景。

| 页面 | 验收场景 |
| --- | --- |
| native-list | 普通行和导航行、允许编辑但不可选的行、始终禁用的行、行菜单覆盖、嵌入控件和返回转场 |
| button、glass-effect | 操作层级、尺寸、图标、禁用与加载、系统按钮及 iOS 26 玻璃外观，分别展示材质与可交互按钮 |
| select | 触发器与弹出方式分别选择，含自定义与原生触发器、分组、禁用、空值及多种系统模式 |
| context-menu | 长按、触发器锚点和触点定位、嵌套菜单、选择与取消，分别标明各平台限制 |
| sheet | 对照 TrueSheet 的档位、百分比高度、嵌套和栈内导航，验证切页后长短列表滚动、到顶下拉收起、键盘与底栏 |
| toast | 普通、信息、成功、警告、错误、加载后按 ID 关闭、异步结果替换及共享自定义内容 |

增加 NSH 扩展目录，覆盖当前版本 nsh-base 全部公开组件族和 nsh-core 可视基础元素，按组件族归并子部件。优先 Calendar、DatePicker、Combobox、Command、Tree、Table、DataTable、Pagination、Toolbar、Dock、Resizable、TextView、Editor、DiffView、RichEditor、Plot、Terminal、EmojiPicker 等。非 UI 服务、宏、底层类型通过原模块保留，无单独页面要求。

维护一份目录清单，记录 key、参考页、公开入口、样式方式、相关 feature、平台、示例和验收状态。用上游导出、parts 注册表和公开模块交叉审计，升级 NSH 时列出未归类项。每个可见组件最终有可运行示例、默认外观或系统样式说明。纯透传不能标为已完成样式。目录和路由从同一清单构造，检查重复 key、缺页、平台过滤和 feature 组合。验收涵盖普通导航和 Sheet 内打开目录、状态变化、明暗、键盘与触摸；有旧截图的场景比较截图，其他场景按旧应用实际行为核对。

## 原生实现和已知难点

建议按下表验收。共享版沿用 NSH 外观和交互，移动端保留可显式选择的 Basic 模式。Auto 按平台、系统版本及所需能力选择，显式要求某种原生模式时提供能力查询和不支持原因。示例保留平台专属模式说明，避免把共享实现标为原生。

| 组件 | iOS | Android | 桌面 |
| --- | --- | --- | --- |
| NativeList | UIKit 分组列表和原生导航选中反馈 | 共享分组列表 | 共享分组列表 |
| Switch、Slider、Button | 系统控件，iOS 26+ 提供玻璃按钮 | 系统控件 | 共享版 |
| Select | 系统菜单、Wheel、Sheet | 系统菜单、Dialog，另提供共享 Sheet | 共享版 |
| ContextMenu、NativeDialog | 系统长按菜单、系统对话框 | 系统菜单、系统对话框 | 优先使用 NSH 已有能力 |
| Sheet | NSH 原生 PageSheet、FormSheet，另有共享版 | 先用共享版 | 共享版 |
| Toast | 自绘 UIKit 顶部提示、居中加载层 | 系统文字 Toast、程序控制的原生加载层 | 共享版 |

非原生 Dialog、复杂自定义 Toast 和任意内容的浮层仍可选共享版。iOS 的顶部提示和 HUD 是组件库基于 UIKit 实现的界面。NSH 已对接 iOS Sheet 的档位、抓手和选中档位事件，iOS 15 的自定义高度会就近映射至 medium 或 large。示例还需覆盖多档位、嵌套、内部导航、列表滚动协调、动态高度、键盘和底部操作区，逐项核对系统模式能否承载。

### NativeList 交互约定

建议采用下列 Rust 构造方式。示意代码只展示层级，具体签名由实现阶段确定。

```rust
ui::native_list()
    .section(ui::section("general")
        .title("通用")
        .row(ui::navigation_row("appearance", "外观").on_open(open_appearance))
        .row(ui::switch_row("sync", "自动同步").checked(sync).on_change(set_sync)))
```

行用稳定 ID 绑定事件，回调留在 Rust。原生侧接收可序列化的数据并回传 ID 与值。行内容、开关值和编辑模式多选由 Rust 管理，临时按压和导航选中由 UIKit 管理。普通操作行执行后及时取消选中，导航行在推入后保留选中，完成返回时随系统转场淡出，侧滑中途取消后恢复原选中，下次完成返回仍能正确淡出。导航未启动、被拒绝、行被删除或页面卸载时清理对应状态。开关和菜单交互不触发导航。示例包含标题、副标题、图标、尾部值、禁用行、编辑多选、菜单、Picker 和动态增删。

优先在原版 NSH 上验证。iOS 的 NativeComponent 公开的是 UIView，ComponentContext 只直接提供事件和尺寸接口，未直接给出所属页面控制器。先从组件自己的视图挂载关系定位所属页面，在主线程验证子控制器生命周期和转场。禁止更改 NSH 管理的其他视图或接管其导航代理。若标准生命周期无法覆盖交互式返回，先用组件内转场协调器和 Rust 导航结果回调补齐。仍有缺口时保留共享实现供其他工作继续，记录原生模式未通过并提出最小上游接口建议。默认不 fork NSH、不让应用手改原生工程，不把共享降级计入 iOS 原生列表验收。

### 平台适配

- iOS 简单控件用 objc2，复杂列表由根包的 build.rs 仅在 iOS 目标下编译 UIKit Objective-C 源码，按设备、模拟器、SDK 与部署版本生成静态对象。通过显式引用工厂确保 Release 链接，处理 NSH 重定向时的 nsh-source-dir。Android 优先使用 JNI 和 NSH proxy 实现接口监听器。宿主无需逐项添加源文件。若需要额外库，优先使用官方 metadata 字段。
- NativeList 在 Rust 端描述稳定的 section 和 row ID、数据及回调。iOS 挂载单个原生视图，建立 UITableViewController 与 NSH 页面的正确子控制器关系。使用 insetGrouped 和差异更新。路由由应用管理，UIKit 管理视觉选中。先验证默认取消选中，必要时接入同一返回转场协调器。验证首击、取消返回、完成返回、异步拒绝导航、复用、Sheet 内导航、滚动标题与安全区。任意 NSH 子树进复用 Cell 暂留给共享列表；补齐旧示例场景时优先采用标准行或专用行。
- Select 复用菜单模型，覆盖 Dropdown、Sheet、Wheel、Dialog 和 Basic。区分 iOS 原生 PageSheet / FormSheet 和共享 Sheet。ContextMenu、系统对话框优先复用 NSH。iOS 26+ 区分玻璃材质和原生 UIButton 配置，旧系统回退。Switch、Slider 保留原生与共享表现。
- 原生 Toast 在 iOS 提供 UIKit 顶部提示与居中无交互的 loading HUD。顶部提示由本库绘制，沿用系统外观。Android 短提示使用系统 Toast，持续加载用原生浮层。两端加载层由调用方按 ID 或句柄结束，不提供用户操作。Basic 基于 NSH ToastManager。验证并发关闭、异步成功或失败、取消、Sheet 归属和卸载。所有平台回调经过组件事件或主线程调度，卸载后释放代理与控制器，丢弃过期事件。

## nsh_build 的兼容边界

`examples/owned` 采用 nsh_build 的标准自有工程，便于验证真机选择及与 LonaNote 一致的应用集成方式。原生工程只属于 owned，不增加主库的发布包或额外的 Swift / Kotlin 依赖。日常从仓库根目录执行 `nsh_build --project-root examples/owned dev ios` 或 `dev android`，桌面及模拟器保留官方 CLI 路径。操作见[开发指南](../../development.md)。

`examples/standalone` 只依赖官方 CLI，显式使用不同的应用 ID，单独生成 Rust runner 和平台产物。两个应用共用同一 Gallery 和功能开关，对照相同组件的原生行为、资源和主题。托管模式完成后额外用它构建 standalone，仍保留官方路径作为基准。

NSH 0.9.0 的官方 iOS 运行命令只选模拟器。nsh_build 需要已初始化的原生工程才能走设备选择、构建和安装流程。接下来先在 nsh_build 中实现显式托管模式，按需在缓存中生成宿主，保留应用根目录和签名配置的边界。首批只支持移动端 Debug。需求、设计与分批验收分别见 nsh_build 仓库中的 `docs/mobile-requirements.md`、`docs/mobile-design.md` 和 `docs/mobile-plan.md`。

将官方移动端 metadata 兼容列为 nsh_build 的通用工作，独立于组件库。NSH CLI 自动发现 Rust 注册入口和最终应用打包是两个环节。官方 0.9.0 在目标构建时读取 Cargo 图，并将 iOS 链接参数写到可执行文件的构建脚本。现有工具调用 nsh build 取得描述，再将入口改为 staticlib / cdylib。描述阶段的 build.rs 可能为空，若含实际 cargo:rustc-link-arg-bins 输出，现有工具会拒绝。Android 目前只专门收集 NSH Java 宿主。不能依赖扫描脚本文本来恢复 metadata。

1. 优先实现可核查的依赖解析与报告。读取实际 runner 针对目标和 ABI 的 cargo metadata，按包 ID 和已启用 feature 处理 package.metadata.nsh 及其 features 分支。普通依赖和间接依赖同样纳入。跟踪来源、路径、配置和冲突，区分支持、尚未支持和无关平台。已识别且会影响产物的未支持字段给出明确失败原因，未知字段按官方策略警告。无相关声明的旧宿主继续使用现有流程。特别测试 NSH 的版本重定向路径，0.9.0 的 write_retargeted 会重写清单，未复制 package.metadata.nsh。发生重定向时用 nsh-source-dir 定位原包并核对身份，从原声明目录解析相对路径，启用的 feature 以实际构建图为准。将这一补救行为单独标注，避免将其误认为官方已保留的能力。
2. 接入最终链接和库打包。iOS 将 ios.linkerArgs 按原始参数顺序交给 Xcode 最终链接步骤，可采用构建前生成的响应文件并声明构建顺序；区分特殊链接参数和额外系统 framework 需求。Android 优先支持 android.libraries 的本地 JAR、AAR，解析相对声明 crate 的路径，并在 Gradle 依赖解析和资源合并之前接入。独立 DEX 需要专门验证，不按 JAR 处理。官方字段不会自动编译任意 Kotlin 或 Swift 工程。
3. 补齐 ios.infoPlist、infoPlistStrings、entitlements，以及 android.permissions、queries、application、应用占位符处理。按官方规则保留应用覆盖、列表合并、保留键和未解决冲突报错。自有 Xcode、Gradle 源配置与声明冲突时显式报告，由宿主确认。生成构建输入，不直接重写受管源码，不代替签名或启用开发者账户能力。需要新模板时提供版本检查与显式升级路径，IDE 与 CLI 同样有效。桌面仍走官方 CLI。
4. 使用最小测试包覆盖传递依赖、feature 开关、重复冲突、不同 ABI、旧模板及实际产物。检查 iOS 最终链接和有效 plist、签名权限，Android 合并后清单、资源和类。与同版官方打包交叉验证。两套示例当前没有额外的原生打包声明，必须另用最小测试包验证这些字段。

## 首批验收与待定项

双示例骨架完成后，先由独立子代理按 nsh_build 的实施计划推进托管宿主、依赖诊断和平台打包。以 owned 验证旧工程兼容性，以 standalone 比较官方 CLI 与托管构建。逐项记录尚未支持的字段及其对组件的影响。构建工具稳定后再集中开发组件，待示例和 Rust API 稳定再开始 LonaNote 业务迁移。

先用外部消费工程验证 path 依赖、自动注册、原生 Switch 事件、Objective-C 工厂调用、默认与 gallery 构建隔离、iOS 模拟器和真机架构链接、Android 调试及发布构建。再用主题切换、Button、Card、NativeList 和 Sheet 内返回验证真实页面。逐批补齐 50 项和 NSH 扩展目录。发布前再验证 Git 和解包后的 crate、跨平台截图和交互回归。未通过真机测试的交互单列说明。

内部模块名、颜色算法具体实现、原生静态库符号组织和测试工具交由实现者决定。单库与独立示例应用的分工已经确定。原生适配与构建工具的兼容细节以集成验证为准。

## 最后阶段的可选 TSX API

等 Rust 组件、50 个参考示例和 NSH 扩展目录完成，跨平台样式、事件和原生交互经过回归，Rust API 稳定后，再统一增加官方 TSX 接口。LonaNote 持续使用纯 Rust。首期保留原生模块发现入口，不提前引入 JS 引擎、前端工具链或占位 TSX 接口。

建议届时增加独立的 `tsx` feature 和 `src/tsx/` 适配层，不并入 full 或 gallery。沿用根部同一 `#[native_module("nsh-components")]` 入口，以 NSH 注册表暴露公开组件、属性、事件和插槽，从 Rust 描述生成 TypeScript 声明。复用现有渲染、主题和原生实现。无法跨语言传递的 Rust 闭包、句柄或泛型采用明确的数据和事件协议，记录差异。原生注册与 TSX 导出分开，关闭 TSX 时移动端仍可使用原生组件。

届时增加独立 TSX 消费样例，核对类型检查、事件、资源、明暗切换、原生回调和按需功能。对照纯 Rust 构建，确认默认路径不需要 TSX 依赖。参考 [官方 Rust 导出示例](https://github.com/longbridge/nsh/blob/24aaed6/website/zh-CN/docs/rust.md#L395)。

## 核对依据

- [官方 Rust 主题用法](https://github.com/longbridge/nsh/blob/24aaed6/website/zh-CN/docs/rust.md#L536)
- [NSH 的依赖发现](https://github.com/longbridge/nsh/blob/24aaed6/crates/nsh-cli/src/rust_app.rs#L2528) 与 [组件注册](https://github.com/longbridge/nsh/blob/24aaed6/crates/nsh-cli/src/rust_app.rs#L5791)
- [官方打包字段和覆盖规则](https://github.com/longbridge/nsh/blob/24aaed6/crates/nsh-cli/src/module_meta.rs#L1)
- [Rust material-colors](https://docs.rs/material-colors/0.5.0/material_colors/)
