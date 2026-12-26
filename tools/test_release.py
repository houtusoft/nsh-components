"""从实际版本文件创建临时副本，不改工作区，不访问签名材料。"""

import hashlib
import io
import os
import plistlib
import shutil
import subprocess
import sys
import tarfile
import tempfile
import unittest
import zipfile
from pathlib import Path

from release import ABIS, APP, ASSETS, ROOT, VERSION_FILES, check_asset, finalize, versions


class TemporaryProject(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)

    def copy_versions(self):
        for path in VERSION_FILES:
            dest = self.root / path
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / path, dest)
        return versions(self.root)


class GitReleaseTests(TemporaryProject):
    def setUp(self):
        super().setUp()
        self.old, self.build = self.copy_versions()
        major, minor, patch = self.old.split(".")
        self.new = f"{major}.{minor}.{int(patch) + 1}"
        self.tag = f"v{self.new}"
        (self.root / "tools").mkdir()
        shutil.copyfile(ROOT / "tools/release.py", self.root / "tools/release.py")
        # 不继承调用方的仓库、索引、签名或钩子配置。
        self.env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
        self.env.update(GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1",
                        GIT_AUTHOR_NAME="Test", GIT_AUTHOR_EMAIL="test@example.com",
                        GIT_COMMITTER_NAME="Test", GIT_COMMITTER_EMAIL="test@example.com")
        self.git("init", "-b", "main")
        self.git("add", "tools/release.py", *VERSION_FILES)
        self.git("commit", "-m", "initial")
        self.head = self.git("rev-parse", "HEAD")

    def git(self, *args):
        return subprocess.check_output(["git", *args], cwd=self.root,
                                       env=self.env, text=True).strip()

    def cli(self, *args, error=None):
        result = subprocess.run([sys.executable, "tools/release.py", *args], cwd=self.root,
                                env=self.env, text=True, capture_output=True)
        if error is not None:
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(error, result.stderr)
            self.assertNotIn("git push", result.stdout)
        else:
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(result.stdout.splitlines()[-1],
                             f"git push --atomic origin HEAD refs/tags/v{args[-1]}")

    def test_commit_and_tag(self):
        self.cli(self.new)
        self.assertEqual(self.git("log", "-1", "--format=%B"), f"release: {self.tag}")
        files = self.git("diff", "--name-only", self.head, "HEAD").splitlines()
        self.assertEqual(set(map(Path, files)), set(VERSION_FILES))
        self.assertEqual(self.git("cat-file", "-t", self.tag), "tag")
        self.assertEqual(self.git("rev-list", "-1", self.tag), self.git("rev-parse", "HEAD"))
        self.assertEqual(versions(self.root), (self.new, self.build + 1))
        self.assertEqual(self.git("status", "--porcelain"), "")

    def test_retag_existing_version(self):
        self.cli("--retag", self.old)
        self.assertEqual(self.git("rev-list", "-1", f"v{self.old}"), self.head)
        self.git("commit", "--allow-empty", "-m", "fix")
        head = self.git("rev-parse", "HEAD")
        self.cli("--retag", self.new, error="不符")
        self.cli("--retag", self.old)
        self.assertEqual(self.git("rev-list", "-1", f"v{self.old}"), head)
        self.assertEqual(self.git("rev-parse", "HEAD"), head)
        self.assertEqual(versions(self.root), (self.old, self.build))
        self.assertEqual(self.git("status", "--porcelain"), "")

    def test_reject_duplicate_tag_and_detached_head(self):
        self.git("tag", self.tag)
        self.cli(self.new, error="已存在")
        self.git("switch", "--quiet", "--detach")
        self.cli("--retag", self.old, error="分支")
        self.cli(self.new, error="分支")
        self.assertEqual(self.git("status", "--porcelain"), "")
        self.assertEqual(self.git("rev-parse", "HEAD"), self.head)

    def test_reject_untracked_and_staged_changes(self):
        (self.root / "notes").write_text("local")
        self.cli(self.new, error="工作区")
        self.git("add", "notes")
        self.cli("--prepare", self.new, error="工作区")
        self.cli("--retag", self.old, error="工作区")
        self.assertEqual(self.git("status", "--porcelain"), "A  notes")
        self.assertEqual(self.git("rev-parse", "HEAD"), self.head)
        self.assertEqual(self.git("tag"), "")

    def test_recover_after_tag_failure(self):
        # 标签命名冲突让提交成功、建标签失败。
        self.git("tag", self.tag + "/other")
        self.cli("--prepare", self.new, error=f"--retag {self.new}")
        head = self.git("rev-parse", "HEAD")
        self.assertNotEqual(head, self.head)
        self.git("tag", "-d", self.tag + "/other")
        self.cli("--retag", self.new)
        self.assertEqual(self.git("rev-list", "-1", self.tag), head)
        self.assertEqual(versions(self.root), (self.new, self.build + 1))

    def test_failed_retag_preserves_old_tag(self):
        self.cli("--prepare", self.new)
        previous = self.git("rev-parse", self.tag)
        self.git("commit", "--allow-empty", "-m", "fix")
        self.env["GIT_COMMITTER_NAME"] = ""
        self.cli("--retag", self.new, error="git tag")
        self.assertEqual(self.git("rev-parse", self.tag), previous)


class ReleaseTests(TemporaryProject):
    def test_prepare_and_validate(self):
        old, build = self.copy_versions()
        major, minor, _ = old.split(".")
        new = f"{major}.{int(minor) + 1}.0"
        versions(self.root, new)
        self.assertEqual(versions(self.root, tag=f"v{new}"), (new, build + 1))
        for invalid in [old, new, "1.2.3-rc", "01.0.0", "v2.3.4"]:
            with self.assertRaises(ValueError):
                versions(self.root, invalid)
        with self.assertRaises(ValueError):
            versions(self.root, tag=f"v{old}")

    def test_mismatch_leaves_versions_alone(self):
        self.copy_versions()
        project = self.root / f"examples/gallery/platform/ios/{APP}.xcodeproj/project.pbxproj"
        project.write_bytes(project.read_bytes().replace(b"MARKETING_VERSION", b"OTHER", 1))
        before = (self.root / "Cargo.toml").read_bytes()
        with self.assertRaises(ValueError):
            versions(self.root, "65535.0.0")
        self.assertEqual((self.root / "Cargo.toml").read_bytes(), before)

    def test_validate_and_hash(self):
        for name in ASSETS:
            path = self.root / name
            if name.endswith(".apk"):
                with zipfile.ZipFile(path, "w") as apk:
                    for abi in ABIS:
                        if abi in name or "universal" in name:
                            apk.writestr(f"lib/{abi}/libnsh.so", b"lib")
            elif name.endswith(".zip"):
                with zipfile.ZipFile(path, "w") as archive:
                    header = b"MZ" + bytes(58) + (64).to_bytes(4, "little")
                    machine = 0xAA64 if "arm64" in name else 0x8664
                    archive.writestr(f"{APP}/{APP}.exe", header + b"PE\0\0" + machine.to_bytes(2, "little"))
            elif name.endswith(".ipa"):
                with zipfile.ZipFile(path, "w") as ipa:
                    base = f"Payload/{APP}.app/"
                    ipa.writestr(base + APP, b"app")
                    ipa.writestr(base + "Info.plist", plistlib.dumps({
                        "CFBundleShortVersionString": "1.0.1", "CFBundleVersion": "2",
                        "CFBundleExecutable": APP,
                    }))
            elif name.endswith(".tar.gz"):
                with tarfile.open(path, "w:gz") as archive:
                    data = b"\x7fELF\x02" + bytes(13) + b">\0"
                    info = tarfile.TarInfo(f"{APP}/nshcomponentsexample")
                    info.mode = 0o755
                    info.size = len(data)
                    archive.addfile(info, io.BytesIO(data))
            else:
                path.write_bytes(b"dmg")
        for expected, actual in [("windows-arm64.zip", "windows-x64.zip"),
                                 ("android-universal.apk", "android-arm64-v8a.apk")]:
            with self.assertRaises(ValueError):
                check_asset(expected, self.root / actual, "1.0.1", 2)
        with self.assertRaises(ValueError):
            finalize(self.root, "1.0.1", 3)
        self.assertEqual({p.name for p in self.root.iterdir()}, ASSETS)
        finalize(self.root, "1.0.1", 2)
        sums = (self.root / "SHA256SUMS").read_text().splitlines()
        self.assertEqual(len(sums), 9)
        for line in sums:
            digest, name = line.split()
            self.assertEqual(digest, hashlib.sha256((self.root / name).read_bytes()).hexdigest())

    def test_incomplete_release_and_private_profile(self):
        with self.assertRaises(ValueError):
            finalize(self.root, "1.0.1", 2)
        path = self.root / "ios-unsigned.ipa"
        with zipfile.ZipFile(path, "w") as ipa:
            base = f"Payload/{APP}.app/"
            ipa.writestr(base + APP, b"app")
            ipa.writestr(base + "Info.plist", plistlib.dumps({
                "CFBundleShortVersionString": "1.0.1", "CFBundleVersion": "2",
                "CFBundleExecutable": APP,
            }))
            ipa.writestr(base + "embedded.mobileprovision", b"profile")
        with self.assertRaisesRegex(ValueError, "描述文件"):
            check_asset(path.name, path, "1.0.1", 2)


if __name__ == "__main__":
    unittest.main()
