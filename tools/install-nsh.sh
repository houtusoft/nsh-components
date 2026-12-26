#!/usr/bin/env bash
# 保留官方 CLI 相邻的 runtime 目录。下载摘要来自 v0.11.0 的 Release assets。
set -euo pipefail
case "$RUNNER_OS-$RUNNER_ARCH" in
  Linux-X64) file=nsh-linux-x86_64.tar.gz; sha=518c8536ce9c4bbcf47b5827af70404027a2bb7d287c05f1537d0dbbdd4dc287 ;;
  macOS-ARM64) file=nsh-macos-arm64.tar.gz; sha=0a226c02f5fed9f2259394f8aabd0ffb5bbdbdf226711ea4be429639ca91761c ;;
  Windows-X64) file=nsh-windows-x86_64.zip; sha=3872f4cb9644823488c3324f5f98fb683cda577813d0f3163d3d110a228822f6 ;;
  Windows-ARM64) file=nsh-windows-arm64.zip; sha=425ea7ea32e07f5eeb23071ad9d3536fe89c641dca3e382cf2bea0f8783706ed ;;
  *) echo "不支持的构建主机 $RUNNER_OS-$RUNNER_ARCH" >&2; exit 1 ;;
esac
cd "$RUNNER_TEMP"
curl -fsSL --retry 4 -o "$file" "https://github.com/longbridge/nsh/releases/download/v0.11.0/$file"
if [[ $RUNNER_OS == macOS ]]; then
  echo "$sha  $file" | shasum -a 256 -c -
else
  echo "$sha  $file" | sha256sum -c -
fi
if [[ $RUNNER_OS == Windows ]]; then
  unzip -q "$file"
  cygpath -w "$PWD/nsh/bin" >> "$GITHUB_PATH"
  rustc_path=$(rustup which rustc)
  echo "RUSTC=$rustc_path" >> "$GITHUB_ENV"
else
  tar -xzf "$file"
  echo "$PWD/nsh/bin" >> "$GITHUB_PATH"
  if [[ $RUNNER_OS == macOS ]]; then
    # Xcode 构建阶段会重建 PATH，脚本明确保留 Cargo 的 bin 目录。
    ln -s "$PWD/nsh/bin/nsh" "${CARGO_HOME:-$HOME/.cargo}/bin/nsh"
  fi
fi
./nsh/bin/nsh --version
