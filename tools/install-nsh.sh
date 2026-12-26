#!/usr/bin/env bash
# 保留官方 CLI 相邻的 runtime 目录。下载摘要来自 v0.11.1 的 Release assets。
set -euo pipefail
case "$RUNNER_OS-$RUNNER_ARCH" in
  Linux-X64) file=nsh-linux-x86_64.tar.gz; sha=2458511b198e31e2c561a5ca4ac34bc84d0f4bcf3359eff6980d3c23385087b5 ;;
  macOS-ARM64) file=nsh-macos-arm64.tar.gz; sha=d9256eac09a4ace10a65efadf1b0251a7bd8da655676c7fa828d42bcad7ecbbd ;;
  Windows-X64) file=nsh-windows-x86_64.zip; sha=1fd76c6694523373cdcc0e7fdc9c9c18d3e8d4e8bd88e7c925d0a51134435be6 ;;
  Windows-ARM64) file=nsh-windows-arm64.zip; sha=b78a87133f4de4ce191f59957b5bffda5e6de70e1ff722b3b099801c599d24d2 ;;
  *) echo "不支持的构建主机 $RUNNER_OS-$RUNNER_ARCH" >&2; exit 1 ;;
esac
cd "$RUNNER_TEMP"
curl -fsSL --retry 4 -o "$file" "https://github.com/longbridge/nsh/releases/download/v0.11.1/$file"
if [[ $RUNNER_OS == macOS ]]; then
  echo "$sha  $file" | shasum -a 256 -c -
else
  echo "$sha  $file" | sha256sum -c -
fi
if [[ $RUNNER_OS == Windows ]]; then
  # 指定 Windows 自带的 bsdtar，避免依赖 unzip 或误用 Git Bash 的 GNU tar。
  "$(cygpath -S)/tar.exe" -xf "$file"
  ./nsh/bin/nsh.exe --version
  cygpath -w "$PWD/nsh/bin" >> "$GITHUB_PATH"
  rustc_path=$(rustup which rustc)
  echo "RUSTC=$rustc_path" >> "$GITHUB_ENV"
else
  tar -xzf "$file"
  ./nsh/bin/nsh --version
  echo "$PWD/nsh/bin" >> "$GITHUB_PATH"
  if [[ $RUNNER_OS == macOS ]]; then
    # Xcode 构建阶段会重建 PATH，脚本明确保留 Cargo 的 bin 目录。
    cargo_bin="${CARGO_HOME:-$HOME/.cargo}/bin"
    mkdir -p "$cargo_bin"
    ln -s "$PWD/nsh/bin/nsh" "$cargo_bin/nsh"
    echo "$cargo_bin" >> "$GITHUB_PATH"
  fi
fi
