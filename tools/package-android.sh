#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mode=local
if [[ ${GITHUB_EVENT_NAME:-} == push ]] &&
   [[ -n ${NSH_ANDROID_KEYSTORE_BASE64:-} || -n ${NSH_ANDROID_STORE_PASSWORD:-} ||
      -n ${NSH_ANDROID_KEY_ALIAS:-} || -n ${NSH_ANDROID_KEY_PASSWORD:-} ]]; then
  if [[ -z ${NSH_ANDROID_KEYSTORE_BASE64:-} || -z ${NSH_ANDROID_STORE_PASSWORD:-} ||
        -z ${NSH_ANDROID_KEY_ALIAS:-} || -z ${NSH_ANDROID_KEY_PASSWORD:-} ]]; then
    echo "::error::Android 固定签名配置不完整，请按 docs/release.md 配齐四项 Secrets 或全部移除。"
    exit 1
  fi
  mode=distribution
  export NSH_REQUIRE_DISTRIBUTION=1
  NSH_ANDROID_KEYSTORE=$(mktemp "$RUNNER_TEMP/gallery.XXXXXX.jks")
  export NSH_ANDROID_KEYSTORE
  trap 'rm -f "$NSH_ANDROID_KEYSTORE"' EXIT
  printf '%s' "$NSH_ANDROID_KEYSTORE_BASE64" | base64 --decode > "$NSH_ANDROID_KEYSTORE"
  unset NSH_ANDROID_KEYSTORE_BASE64
else
  echo "Gallery 使用当前构建机的开发签名，跨次安装可能需要卸载旧版。"
fi
nsh-build --project-root examples/gallery package android
dir=examples/gallery/dist/android/$mode
mkdir -p artifacts
cp "$dir/app-release.apk" artifacts/android-universal.apk
for abi in arm64-v8a armeabi-v7a x86_64; do
  cp "$dir/app-$abi-release.apk" "artifacts/android-$abi.apk"
done
for apk in artifacts/android-*.apk; do
  "$ANDROID_HOME/build-tools/36.0.0/apksigner" verify "$apk"
done
