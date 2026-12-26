#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mode=local
if [[ $GITHUB_EVENT_NAME == push ]]; then
  : "${NSH_ANDROID_KEYSTORE_BASE64:?}" "${NSH_ANDROID_STORE_PASSWORD:?}" "${NSH_ANDROID_KEY_ALIAS:?}" "${NSH_ANDROID_KEY_PASSWORD:?}"
  mode=distribution
  export NSH_REQUIRE_DISTRIBUTION=1
  NSH_ANDROID_KEYSTORE=$(mktemp "$RUNNER_TEMP/gallery.XXXXXX.jks")
  export NSH_ANDROID_KEYSTORE
  trap 'rm -f "$NSH_ANDROID_KEYSTORE"' EXIT
  printf '%s' "$NSH_ANDROID_KEYSTORE_BASE64" | base64 --decode > "$NSH_ANDROID_KEYSTORE"
  unset NSH_ANDROID_KEYSTORE_BASE64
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
