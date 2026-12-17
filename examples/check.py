"""无需移动 SDK，检查自有工程示例与发布库的依赖边界。"""

import json
from pathlib import Path
import subprocess
import unittest


ROOT = Path(__file__).resolve().parents[1]
GALLERY = ROOT / "examples" / "gallery"


class ExampleTests(unittest.TestCase):
    def test_workspace(self):
        metadata = json.loads(subprocess.check_output(
            ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"],
            cwd=ROOT,
        ))
        packages = {Path(p["manifest_path"]).parent: p for p in metadata["packages"]}
        self.assertEqual(metadata["workspace_default_members"], [packages[ROOT]["id"]])
        self.assertEqual([p for p, pkg in packages.items() if pkg["publish"] != []], [ROOT])
        self.assertEqual(set(packages), {ROOT, GALLERY})
        pkg = packages[GALLERY]
        config = json.loads((GALLERY / "nsh.json").read_text(encoding="utf-8"))
        self.assertEqual(config["name"], pkg["name"])
        self.assertEqual(config["rust"], ".")
        self.assertEqual(config["root"], "App")
        self.assertEqual(config["id"], "com.luoluoqixi.nshcomponents.example")
        deps = [d for d in pkg["dependencies"] if d["name"] == "nsh-components"]
        self.assertEqual(len(deps), 1)
        self.assertEqual(Path(deps[0]["path"]), ROOT)
        self.assertCountEqual(deps[0]["features"], ["gallery", "full"])

    def test_host_layout(self):
        for platform in ("ios", "android"):
            self.assertTrue((GALLERY / "platform" / platform / "nsh/manifest.json").is_file())


if __name__ == "__main__":
    unittest.main()
