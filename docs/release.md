# Gallery 发布指南

[Gallery Release](../.github/workflows/release.yml) 构建 `examples/gallery`，不发布 Rust crate，也不上传应用商店。推送匹配 `vX.Y.Z` 的正式版本标签时自动发布。日常提交不触发打包。

## 首次试跑

将工作流和 `tools/` 提交到默认分支后，进入 GitHub 的 **Actions → Gallery Release → Run workflow**。手动试跑不需要签名 Secrets，Android 使用该 runner 的开发签名。全部成功后在 **Artifacts → verified-installers** 下载九个包和校验文件。手动运行即使选中标签也不会创建 Release。

推送版本标签时默认也无需配置签名。Gradle 使用 GitHub 托管构建机上的临时开发密钥为四个 Release APK 签名，密钥不会随产物上传。不同构建的签名通常不同，无法覆盖安装时请先备份数据，再卸载旧版重装。

## 可选的 Android 固定签名

只分发示例可跳过本节。需要跨版本覆盖安装时，在仓库 **Settings → Secrets and variables → Actions → New repository secret** 配置四项。已有发布密钥时复用原密钥，避免同包名的旧版本无法覆盖升级。不要把密钥、密码或 Base64 内容提交到仓库。

| Secret | 值 |
| --- | --- |
| `NSH_ANDROID_KEYSTORE_BASE64` | 完整 keystore 文件的单行 Base64 |
| `NSH_ANDROID_STORE_PASSWORD` | 密钥库密码 |
| `NSH_ANDROID_KEY_ALIAS` | 签名密钥别名 |
| `NSH_ANDROID_KEY_PASSWORD` | 别名对应的密钥密码 |

首次创建时可用 JDK 自带的 keytool，按提示输入密码并妥善备份。以下示例在 macOS 仓库外创建密钥，并将编码结果复制到剪贴板。已持有密钥时只执行第二条并换成自己的路径。

```sh
keytool -genkeypair -keystore "$HOME/nsh-gallery-release.jks" -storetype JKS -alias gallery -keyalg RSA -keysize 3072 -validity 10000
base64 -i "$HOME/nsh-gallery-release.jks" | tr -d '\n' | pbcopy
```

请限制谁能向仓库推送发布标签。工作流使用仓库内置的 `GITHUB_TOKEN`，只有发布任务需要 `contents: write`。签名文件在 Android 任务临时目录创建，退出时删除。推送标签时，四项全部留空会使用临时签名，只配置其中一部分会让 Android 打包失败，避免误用其他签名。手动试跑始终使用开发签名。

## 准备和推送版本

在仓库根目录使用 Python 3.11 或更新版本。先把要发布的代码和工作流提交到当前分支，确保没有未提交或未跟踪的文件。以下命令将版本从 0.1.0 升到 0.1.1。

```sh
tools/release.py 0.1.1
```

也可使用 `python3 tools/release.py --prepare 0.1.1`。两种写法都会同步根包和示例的 Cargo 版本、Cargo.lock 中对应的两条记录、nsh.json、Android Gradle 和 Xcode 工程版本，构建号加一。脚本只提交这六个文件，提交信息为 `release: v0.1.1`，并在该提交创建本地附注标签 `v0.1.1`。版本未递增、各处配置不一致或本地标签已存在时，脚本会在写入前停止。

脚本最后打印推送命令。用 `git show --stat HEAD` 核对提交后，手动执行该命令才会触发发布。

```sh
git push --atomic origin HEAD refs/tags/v0.1.1
```

### 首次打标签或重建标签

首次发布已有版本、提交成功后打标签失败，或发布前又补交了修复时，使用当前源码版本执行以下命令。例如当前版本仍为 0.1.0 时执行 `tools/release.py --retag 0.1.0`。若已升级到 0.1.1，则执行

```sh
tools/release.py --retag 0.1.1
```

`--retag` 在当前 HEAD 创建或替换本地附注标签，保留版本号、构建号和提交历史。它不会检查、删除或覆盖远端标签。若远端同名标签已指向旧提交，普通推送会被拒绝。已公开发布的版本建议递增版本号重新发布。

仅检查版本可执行 `python3 tools/release.py --check` 或 `python3 tools/release.py --check-tag v0.1.1`，都不会修改文件或 Git 引用。执行 `python3 tools/test_release.py` 可在临时仓库验证发布脚本。

标签与源码版本不一致会被拒绝。五个构建任务及产物校验全部通过后才会创建 Release，自动生成更新记录。已有同名 Release 时不会覆盖。

网络等临时故障可在 Actions 中重跑失败任务。重跑沿用原提交。若修复了打包脚本或工作流，请先将修复推送到分支，再从该分支手动试跑。确认通过后，用包含修复的提交打发布标签。

## 产物和安装限制

文件名统一加上 `nsh-components-vX.Y.Z-` 前缀。所有平台共用一份 `SHA256SUMS`。下载至同一目录后可用 `shasum -a 256 -c SHA256SUMS` 核验整套文件。

| 任务 | Release 文件后缀 | 说明 |
| --- | --- | --- |
| Android | `android-universal.apk`、`android-arm64-v8a.apk`、`android-armeabi-v7a.apk`、`android-x86_64.apk` | 每台设备只需一个 APK。多数新手机用 arm64-v8a，不确定时用 universal |
| Apple | `macos-arm64.dmg` | Apple Silicon，拖入 Applications 安装。使用 ad hoc 签名，未做 Developer ID 签名或 Apple 公证，Gatekeeper 可能拦截 |
| Apple | `ios-unsigned.ipa` | iOS 15 及以上真机 Release 包，安装前需要用自己的证书和描述文件重签。公开包不包含设备清单 |
| Windows x64 | `windows-x64.zip` | 完整解压后运行 EXE |
| Windows ARM64 | `windows-arm64.zip` | ARM64 原生编译，完整解压后运行 EXE |
| Linux x64 | `linux-x64.tar.gz` | Ubuntu 24.04 构建，解压后运行目录内的 nshcomponentsexample，需要 GTK 4 等系统动态库 |

Android 的 AAB 和原生调试符号另存为 `android-extra`，仅在 Actions 保留 7 天。需要用于商店提交或崩溃分析时及时另行归档。使用开发签名的 AAB 不能用于 Google Play 正式分发。

## 维护构建环境

- macOS 和 iOS 在同一个 `macos-26` 任务内串行执行，只占一个 Mac runner，避免同时写入 NSH 生成目录。安装脚本会创建 Cargo 的 bin 目录并链接 nsh，让 Xcode 的构建脚本能找到 CLI。iOS 使用自有 Xcode 工程的 Release archive 和 nsh-build 构建阶段，跳过需要 Apple 签名的导出步骤。
- Android 在 Ubuntu 上用 JDK 17、SDK 36、NDK 27.0.12077973 执行 `nsh-build package android`。Windows x64 和 ARM64 分别使用 `windows-2025` 和 `windows-11-arm`。两个 Windows 任务都使用系统目录下的 `tar.exe` 解压 NSH ZIP。Linux 和 Windows 使用官方 `nsh package`。
- [安装脚本](../tools/install-nsh.sh) 固定 NSH 0.11.1 四种宿主下载包和 SHA-256。升级时同时核对工作流内的 `NSH_BUILD_REV`、移动端接入工程、Cargo 依赖和 SDK。移动端原生脚本指定 Rust nightly，CI 跟随同一通道。
