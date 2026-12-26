#!/usr/bin/env python3
"""准备 Gallery 本地发布提交和标签，或校验版本与产物。推送由用户手动执行。"""

import argparse
import hashlib
import json
import plistlib
import re
import subprocess
import tarfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
APP = "nsh-components-example"
GALLERY = Path("examples/gallery")
MANIFEST = GALLERY / "nsh.json"
GRADLE = GALLERY / "platform/android/app/build.gradle.kts"
XCODE = GALLERY / f"platform/ios/{APP}.xcodeproj/project.pbxproj"
VERSION_FILES = (Path("Cargo.toml"), Path("Cargo.lock"), GALLERY / "Cargo.toml",
                 MANIFEST, GRADLE, XCODE)
ABIS = ("arm64-v8a", "armeabi-v7a", "x86_64")
ASSETS = {
    "android-universal.apk", *(f"android-{abi}.apk" for abi in ABIS),
    "ios-unsigned.ipa", "macos-arm64.dmg", "linux-x64.tar.gz",
    "windows-x64.zip", "windows-arm64.zip",
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def parts(version):
    require(re.fullmatch(r"(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*)){2}", version),
            f"需要 X.Y.Z 格式的正式版本号，收到 {version!r}")
    numbers = tuple(map(int, version.split(".")))
    require(max(numbers) <= 65535, "Windows 版本字段不能超过 65535")
    return numbers


def versions(root, next_version=None, tag=None):
    manifest = root / MANIFEST
    data = json.loads(manifest.read_bytes())
    old, build = data["version"], data["build"]
    current = parts(old)
    require(type(build) is int and 1 <= build <= 65535, "无效的构建号")
    if tag is not None:
        require(tag == f"v{old}", f"标签 {tag} 与当前版本 v{old} 不符")
    if next_version is not None:
        require(parts(next_version) > current, f"新版本须大于 {old}")
        require(build < 65535, "构建号超出 Windows 版本字段范围")
    version = next_version or old
    number = build + int(next_version is not None)
    # 先核对所有匹配及旧值，再一次性写入变更。保留原文件格式和换行。
    edits = {}

    def field(path, pattern, before=old, after=version, count=1):
        text = edits.get(path) or path.read_bytes().decode()
        matches = list(re.finditer(pattern, text, re.M))
        require(len(matches) == count and all(m[1] == str(before) for m in matches),
                f"{path.relative_to(root)} 中版本或构建号与 nsh.json 不一致，预期 {before}")
        for match in reversed(matches):
            text = text[:match.start(1)] + str(after) + text[match.end(1):]
        edits[path] = text

    for folder, name in ((root, "nsh-components"), (root / GALLERY, APP)):
        header = rf'name = "{name}"\r?\nversion = "([^"]+)"'
        field(folder / "Cargo.toml", r'^\[package\]\r?\n' + header)
        field(root / "Cargo.lock", r'^\[\[package\]\]\r?\n' + header)
    field(manifest, r'^ +"version": "([^"]+)"')
    field(manifest, r'^ +"build": (\d+)', build, number)
    gradle = root / GRADLE
    field(gradle, r'^ +versionName = "([^"]+)"')
    field(gradle, r'^ +versionCode = (\d+)\r?$', build, number)
    xcode = root / XCODE
    field(xcode, r'^\s*MARKETING_VERSION = ([^;]+);', count=2)
    field(xcode, r'^\s*CURRENT_PROJECT_VERSION = ([^;]+);', build, number, 2)
    if next_version is not None:
        for path, text in edits.items():
            path.write_bytes(text.encode())
    return version, number


def git(root, *args):
    result = subprocess.run(["git", *args], cwd=root, text=True, capture_output=True)
    if result.returncode:
        detail = result.stderr.strip() or result.stdout.strip()
        raise ValueError(f"git {args[0]} 失败，{detail}")
    return result.stdout.strip()


def release(root, version, *, retag=False):
    parts(version)
    tag = f"v{version}"
    require(git(root, "branch", "--show-current"), "请先切换到要发布的分支")
    require(not git(root, "status", "--porcelain", "--untracked-files=all"),
            "请先提交或用 git stash 保存现有改动，确保工作区和暂存区干净")
    git(root, "ls-files", "--error-unmatch", "--", *VERSION_FILES)
    if retag:
        _, build = versions(root, tag=tag)
        # 由 Git 原子替换本地引用。创建失败时原标签仍然有效。
        git(root, "tag", "-f", "-a", tag, "-m", f"Release {tag}", "HEAD")
        print(f"本地标签 {tag} 已指向 HEAD。若远端已有旧标签，请先手动处理。")
    else:
        require(not git(root, "tag", "--list", tag), f"本地标签 {tag} 已存在")
        _, build = versions(root, next_version=version)
        try:
            git(root, "commit", "--only", "-m", f"release: {tag}", "--", *VERSION_FILES)
        except (ValueError, OSError) as error:
            raise ValueError(f"版本文件已更新，提交失败，请检查 git status。{error}") from error
        try:
            git(root, "tag", "-a", tag, "-m", f"Release {tag}", "HEAD")
        except (ValueError, OSError) as error:
            raise ValueError(f"发布提交已保留，创建标签失败。修复后执行 "
                             f"tools/release.py --retag {version}。{error}") from error
        print(f"已在本地提交 release: {tag} 并创建附注标签 {tag}。")
    print(f"Gallery {tag} · build {build}，确认后手动推送")
    print(f"git push --atomic origin HEAD refs/tags/{tag}")


def check_asset(name, path, version, build):
    require(path.is_file() and not path.is_symlink() and path.stat().st_size, f"无效产物 {name}")
    if name.endswith(".apk"):
        with zipfile.ZipFile(path) as apk:
            abis = {n.split("/")[1] for n in apk.namelist()
                    if n.startswith("lib/") and n.endswith("/libnsh.so")}
            expected = set(ABIS) if "universal" in name else {name[8:-4]}
            require(abis == expected, f"{name} 的 ABI 异常 {abis}")
    elif name.endswith(".ipa"):
        with zipfile.ZipFile(path) as ipa:
            base = f"Payload/{APP}.app/"
            info = plistlib.loads(ipa.read(base + "Info.plist"))
            require(info["CFBundleShortVersionString"] == version
                    and info["CFBundleVersion"] == str(build)
                    and ipa.getinfo(base + info["CFBundleExecutable"]).file_size > 0,
                    "IPA 版本或可执行文件异常")
            require(not any(n.endswith(".mobileprovision") for n in ipa.namelist()),
                    "公开 IPA 不能携带设备描述文件")
    elif name.endswith(".zip"):
        with zipfile.ZipFile(path) as archive, archive.open(f"{APP}/{APP}.exe") as exe:
            head = exe.read(64)
            exe.seek(int.from_bytes(head[60:64], "little"))
            machine = b"\x64\x86" if "x64" in name else b"\x64\xaa"
            require(head[:2] == b"MZ" and exe.read(6) == b"PE\0\0" + machine,
                    f"{name} 的 Windows 架构不符")
    elif name.endswith(".tar.gz"):
        with tarfile.open(path, "r:gz") as archive:
            binary = archive.getmember(f"{APP}/{APP.replace('-', '')}")
            head = archive.extractfile(binary).read(20)
            require(binary.mode & 0o111 and head[:5] == b"\x7fELF\x02" and head[18:] == b">\0",
                    "Linux 包应含 x86_64 可执行文件")


def finalize(directory, version, build):
    files = {p.name: p for p in directory.iterdir() if p.name != "SHA256SUMS"}
    require(set(files) == ASSETS, f"产物清单差异 {sorted(set(files) ^ ASSETS)}")
    lines = []
    for name in sorted(files):
        path = files[name]
        check_asset(name, path, version, build)
        dest = path.with_name(f"nsh-components-v{version}-{name}")
        with path.open("rb") as stream:
            digest = hashlib.file_digest(stream, "sha256").hexdigest()
        lines.append(f"{digest}  {dest.name}\n")
    for name, path in files.items():
        path.rename(path.with_name(f"nsh-components-v{version}-{name}"))
    (directory / "SHA256SUMS").write_bytes("".join(lines).encode())


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    actions = parser.add_mutually_exclusive_group(required=True)
    actions.add_argument("version", nargs="?", metavar="X.Y.Z", help="升级版本、递增构建号、提交并打标签")
    actions.add_argument("--prepare", metavar="X.Y.Z", help="与直接传入版本号相同")
    actions.add_argument("--retag", metavar="X.Y.Z", help="在 HEAD 重建当前版本的本地附注标签")
    actions.add_argument("--check", action="store_true", help="核对工作区版本")
    actions.add_argument("--check-tag", metavar="vX.Y.Z", help="核对发布标签")
    actions.add_argument("--finalize", type=Path, metavar="目录", help="校验并重命名本次构建产物")
    args = parser.parse_args()
    try:
        if args.retag is not None:
            release(ROOT, args.retag, retag=True)
        elif args.version is not None or args.prepare is not None:
            release(ROOT, args.version if args.version is not None else args.prepare)
        else:
            version, build = versions(ROOT, tag=args.check_tag)
            if args.finalize:
                finalize(args.finalize, version, build)
            print(f"Gallery v{version} · build {build}")
    except (ValueError, OSError) as error:
        parser.exit(1, f"错误：{error}\n")


if __name__ == "__main__":
    main()
