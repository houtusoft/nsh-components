#!/usr/bin/env bash
# 在同一台 Apple Silicon runner 上顺序使用 Gallery 的 NSH 工作目录。
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
work=$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/gallery.XXXXXX")
trap 'rm -rf "$work"' EXIT
assets="$root/artifacts"
mkdir -p "$assets"
cd examples/gallery
app=nsh-components-example
icon=platform/ios/App/Assets.xcassets/AppIcon.appiconset/AppIcon.png

nsh package --target macos --arch arm64 --sign - --icon "$icon" --out "$work/mac"
bundle="$work/mac/$app.app"
executable=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleExecutable' "$bundle/Contents/Info.plist")
lipo "$bundle/Contents/MacOS/$executable" -verify_arch arm64
codesign --verify --deep --strict "$bundle"
mkdir "$work/dmg"
mv "$bundle" "$work/dmg/"
ln -s /Applications "$work/dmg/Applications"
hdiutil create -volname "NSH Components" -srcfolder "$work/dmg" -format UDZO -ov "$assets/macos-arm64.dmg"
hdiutil verify "$assets/macos-arm64.dmg"

# 使用自有工程及其 nsh-build 构建阶段。公开 IPA 不内嵌开发者描述文件，由使用者自行签名。
xcodebuild -quiet -project "platform/ios/$app.xcodeproj" -scheme "$app" \
  -configuration Release -destination 'generic/platform=iOS' \
  -derivedDataPath "$PWD/target/mobile/ios" -disableAutomaticPackageResolution \
  -archivePath "$work/App.xcarchive" CODE_SIGNING_ALLOWED=NO CODE_SIGNING_REQUIRED=NO archive
mkdir "$work/Payload"
mv "$work/App.xcarchive/Products/Applications/$app.app" "$work/Payload/"
lipo "$work/Payload/$app.app/$app" -verify_arch arm64
(cd "$work" && ditto -c -k --norsrc --keepParent Payload "$assets/ios-unsigned.ipa")
