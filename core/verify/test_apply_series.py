# SPDX-License-Identifier: AGPL-3.0-or-later

"""Exercise the Chromium patch applicator in isolated temporary checkouts."""

import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


CORE = Path(__file__).resolve().parents[1]
V8_PATCH = CORE / "patches" / "v8" / "0301-no-page-stack-formatter.patch"
DAWN_PATCH = CORE / "patches" / "dawn" / "0912-windows-subst-paths-in-dawn-generator.patch"
BINDING_PATCH = CORE / "patches" / "0913-windows-limit-blink-binding-workers.patch"
INSPECTOR_PATCH = (
    CORE / "patches" / "0914-windows-subst-paths-in-inspector-protocol.patch"
)


def git(path, *args):
    return subprocess.run(
        ["git", "-C", str(path), *args], check=True, capture_output=True, text=True
    ).stdout.strip()


def bash_executable():
    if os.name == "nt":
        candidates = [
            Path(os.environ.get("ProgramFiles", "C:/Program Files"))
            / "Git" / "bin" / "bash.exe",
        ]
        for candidate in candidates:
            if candidate.is_file():
                return str(candidate)
    return shutil.which("bash")


def text_patch(path, before, after):
    return (
        f"diff --git a/{path} b/{path}\n"
        f"--- a/{path}\n"
        f"+++ b/{path}\n"
        "@@ -1 +1 @@\n"
        f"-{before}\n"
        f"+{after}\n"
    )


class ApplySeriesAcceptance(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.bash = bash_executable()
        if not cls.bash:
            raise unittest.SkipTest("Bash is required to exercise apply.sh")

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(prefix="pibrowse-apply-series-")
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.core = self.root / "core"
        self.core.mkdir()
        shutil.copytree(CORE / "build", self.core / "build")
        self.patches = self.core / "patches"
        (self.patches / "v8").mkdir(parents=True)
        shutil.copy2(V8_PATCH, self.patches / "v8" / V8_PATCH.name)
        (self.patches / "dawn").mkdir(parents=True)
        shutil.copy2(DAWN_PATCH, self.patches / "dawn" / DAWN_PATCH.name)
        shutil.copy2(BINDING_PATCH, self.patches / BINDING_PATCH.name)
        shutil.copy2(INSPECTOR_PATCH, self.patches / INSPECTOR_PATCH.name)
        self.source = self.core / "src"
        self.source.mkdir()
        git(self.source, "init", "-q")
        git(self.source, "config", "core.autocrlf", "false")
        git(self.source, "config", "user.email", "fixture@example.invalid")
        git(self.source, "config", "user.name", "Patch fixture")
        (self.source / ".gitignore").write_bytes(b"/v8/\n")
        (self.source / "value.txt").write_bytes(b"before\n")

        self.v8 = self.source / "v8"
        self.v8.mkdir()
        git(self.v8, "init", "-q")
        git(self.v8, "config", "core.autocrlf", "false")
        git(self.v8, "config", "user.email", "fixture@example.invalid")
        git(self.v8, "config", "user.name", "Patch fixture")
        (self.v8 / "marker.txt").write_bytes(b"old\n")
        git(self.v8, "add", "marker.txt")
        git(self.v8, "commit", "-q", "-m", "fixture V8 pin")
        revision = git(self.v8, "rev-parse", "HEAD")

        self.dawn = self.source / "third_party" / "dawn"
        self.dawn.mkdir(parents=True)
        git(self.dawn, "init", "-q")
        git(self.dawn, "config", "core.autocrlf", "false")
        git(self.dawn, "config", "user.email", "fixture@example.invalid")
        git(self.dawn, "config", "user.name", "Dawn patch fixture")
        self.dawn_script = self.dawn / "tools" / "generate-sources-gn.py"
        self.dawn_script.parent.mkdir(parents=True)
        self.dawn_source = (
            "\n" * 28
            + "import os\n"
            + "import subprocess\n"
            + "import sys\n"
            + "\n"
            + "SCRIPT_DIR = os.path.dirname(__file__)\n"
            + "CMD_DIR = os.path.join(SCRIPT_DIR, 'src', 'cmd')\n"
            + "DAWN_ROOT = os.path.realpath(os.path.join(SCRIPT_DIR, '..'))\n"
        )
        self.dawn_script.write_bytes(self.dawn_source.encode("utf-8"))
        git(self.dawn, "add", "tools/generate-sources-gn.py")
        git(self.dawn, "commit", "-q", "-m", "fixture Dawn pin")
        dawn_revision = git(self.dawn, "rev-parse", "HEAD")

        self.binding_queue = (
            self.source
            / "third_party"
            / "blink"
            / "renderer"
            / "bindings"
            / "scripts"
            / "bind_gen"
            / "task_queue.py"
        )
        self.binding_queue.parent.mkdir(parents=True)
        self.binding_source = (
            "class TaskQueue(object):\n"
            "    def __init__(self, single_process=False):\n"
            "        if single_process:\n"
            "            self._single_process = True\n"
            "            self._pool_size = 1\n"
            "            self._pool = None\n"
            "        else:\n"
            "            self._single_process = False\n"
            "            self._pool_size = multiprocessing.cpu_count()\n"
            "            if sys.platform == 'win32':\n"
            "                # TODO(crbug.com/1190269) - we can't use more than 56\n"
            "                # cores on Windows or Python3 may hang.\n"
            "                self._pool_size = min(self._pool_size, 56)\n"
            "            self._pool = multiprocessing.Pool(\n"
            "                self._pool_size, package_initializer().init\n"
            "            )\n"
        )
        self.binding_queue.write_bytes(self.binding_source.encode("utf-8"))

        self.inspector_generator = (
            self.source
            / "third_party"
            / "inspector_protocol"
            / "code_generator.py"
        )
        self.inspector_generator.parent.mkdir(parents=True)
        self.inspector_source = "\n" * 757 + (
            "    # ones (the jinja templates, from realpath(__file__)). Make every path\n"
            "    # relative to the cwd (the output dir, which is what depfile paths resolve\n"
            "    # against) so the depfile doesn't embed the checkout location.\n"
            "    deps = sorted(os.path.relpath(p) for p in source_set)\n"
            "    with open(deps_filename, \"w\") as deps_file:\n"
            "      deps_file.write(\"%s: %s\\n\" % (stamp_filename, \" \".join(deps)))\n\n"
        )
        self.inspector_generator.write_bytes(self.inspector_source.encode("utf-8"))

        (self.source / "DEPS").write_bytes(
            (
                "vars = {\n"
                f"  'v8_revision': '{revision}',\n"
                f"  'dawn_revision': '{dawn_revision}',\n"
                "}\n"
            ).encode("ascii")
        )
        git(
            self.source,
            "add",
            ".gitignore",
            "value.txt",
            "DEPS",
            "third_party/dawn",
            "third_party/blink",
            "third_party/inspector_protocol",
        )
        git(self.source, "commit", "-q", "-m", "fixture Chromium pin")

        self.series = self.patches / "series"
        self.first = self.patches / "001-first.patch"
        self.second = self.patches / "002-dependent.patch"
        self.first.write_bytes(text_patch("value.txt", "before", "middle").encode("ascii"))
        self.second.write_bytes(text_patch("value.txt", "middle", "after").encode("ascii"))
        v8_patch = self.patches / "v8" / V8_PATCH.name
        v8_patch.write_bytes(text_patch("marker.txt", "old", "new").encode("ascii"))
        self.series.write_bytes(
            b"001-first.patch\n"
            b"002-dependent.patch\n"
            b"0913-windows-limit-blink-binding-workers.patch\n"
            b"0914-windows-subst-paths-in-inspector-protocol.patch\n"
        )
        self.scratch = self.root / "scratch"
        self.scratch.mkdir()

    def run_applicator(self, *args):
        env = os.environ.copy()
        env["TMPDIR"] = str(self.scratch)
        return subprocess.run(
            [self.bash, str(self.core / "build" / "apply.sh"), *args],
            cwd=self.root,
            env=env,
            capture_output=True,
            text=True,
            check=False,
        )

    def assert_checkout_unchanged(self):
        self.assertEqual((self.source / "value.txt").read_text(encoding="utf-8"), "before\n")
        self.assertEqual(git(self.source, "status", "--porcelain"), "")
        self.assertEqual(self.dawn_script.read_bytes(), self.dawn_source.encode("utf-8"))
        self.assertEqual(git(self.dawn, "status", "--porcelain"), "")
        self.assertEqual(self.binding_queue.read_text(encoding="utf-8"), self.binding_source)
        self.assertEqual(
            self.inspector_generator.read_bytes(), self.inspector_source.encode("utf-8")
        )
        self.assertEqual(git(self.source, "status", "--porcelain"), "")

    def test_check_applies_dependent_patches_in_order_without_mutation(self):
        result = self.run_applicator("--check")

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("ok 001-first.patch (dry run)", result.stdout)
        self.assertIn("ok 002-dependent.patch (dry run)", result.stdout)
        self.assertIn("ok 0913-windows-limit-blink-binding-workers.patch (dry run)", result.stdout)
        self.assertIn("ok 0914-windows-subst-paths-in-inspector-protocol.patch (dry run)", result.stdout)
        self.assertIn("ok 0301-no-page-stack-formatter.patch (dry run)", result.stdout)
        self.assertIn("ok 0912-windows-subst-paths-in-dawn-generator.patch (dry run)", result.stdout)
        self.assert_checkout_unchanged()
        self.assertEqual(list(self.scratch.iterdir()), [])

    def test_check_reports_a_real_conflict_and_keeps_checkout_unchanged(self):
        conflict = self.patches / "003-conflict.patch"
        conflict.write_bytes(text_patch("value.txt", "not-middle", "broken").encode("ascii"))
        self.series.write_bytes(b"001-first.patch\n002-dependent.patch\n003-conflict.patch\n")

        result = self.run_applicator("--check")

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("003-conflict.patch DOES NOT APPLY", result.stdout)
        self.assert_checkout_unchanged()
        self.assertEqual(list(self.scratch.iterdir()), [])

    def test_apply_updates_source_and_pinned_dependency_checkouts(self):
        result = self.run_applicator()

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual((self.source / "value.txt").read_text(encoding="utf-8"), "after\n")
        self.assertEqual((self.v8 / "marker.txt").read_text(encoding="utf-8"), "new\n")
        self.assertIn(
            "self._pool_size = min(self._pool_size, 4)",
            self.binding_queue.read_text(encoding="utf-8"),
        )
        inspector_generator = self.inspector_generator.read_text(encoding="utf-8")
        self.assertIn("build_dir = os.path.realpath(os.getcwd())", inspector_generator)
        self.assertIn("os.path.relpath(os.path.realpath(p), build_dir)", inspector_generator)
        self.assertEqual(
            self.dawn_script.read_bytes(),
            self.dawn_source.replace(
                "SCRIPT_DIR = os.path.dirname(__file__)\n",
                "SCRIPT_DIR = os.path.dirname(os.path.realpath(__file__))\n",
            ).encode("utf-8"),
        )

    def test_check_preserves_existing_staged_and_unstaged_changes(self):
        (self.source / "value.txt").write_bytes(b"staged local work\n")
        git(self.source, "add", "value.txt")
        (self.source / "value.txt").write_bytes(b"unstaged local work\n")
        index = (self.source / ".git" / "index").read_bytes()
        status = git(self.source, "status", "--porcelain")

        result = self.run_applicator("--check")

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual((self.source / ".git" / "index").read_bytes(), index)
        self.assertEqual(git(self.source, "status", "--porcelain"), status)
        self.assertEqual((self.source / "value.txt").read_bytes(), b"unstaged local work\n")
        self.assertEqual(list(self.scratch.iterdir()), [])

    def test_v8_only_rejects_a_checkout_that_does_not_match_deps(self):
        (self.v8 / "marker.txt").write_bytes(b"different upstream\n")
        git(self.v8, "add", "marker.txt")
        git(self.v8, "commit", "-q", "-m", "wrong V8 revision")

        result = self.run_applicator("--v8-only", "--check")

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("but Chromium DEPS pins", result.stderr)
        self.assert_checkout_unchanged()
        self.assertEqual((self.v8 / "marker.txt").read_bytes(), b"different upstream\n")

    def test_v8_only_accepts_an_already_applied_patch_without_reapplying(self):
        first = self.run_applicator("--v8-only")
        self.assertEqual(first.returncode, 0, first.stdout + first.stderr)

        second = self.run_applicator("--v8-only", "--check")

        self.assertEqual(second.returncode, 0, second.stdout + second.stderr)
        self.assertIn("already applied", second.stdout)
        self.assertEqual((self.v8 / "marker.txt").read_bytes(), b"new\n")
        self.assert_checkout_unchanged()

    def test_dawn_only_rejects_a_checkout_that_does_not_match_deps(self):
        self.dawn_script.write_bytes(b"different Dawn source\n")
        git(self.dawn, "add", "tools/generate-sources-gn.py")
        git(self.dawn, "commit", "-q", "-m", "wrong Dawn revision")

        result = self.run_applicator("--dawn-only", "--check")

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("but Chromium DEPS pins", result.stderr)
        self.assertEqual(self.dawn_script.read_bytes(), b"different Dawn source\n")

    def test_dawn_only_accepts_an_already_applied_patch_without_reapplying(self):
        first = self.run_applicator("--dawn-only")
        self.assertEqual(first.returncode, 0, first.stdout + first.stderr)

        second = self.run_applicator("--dawn-only", "--check")

        self.assertEqual(second.returncode, 0, second.stdout + second.stderr)
        self.assertIn("already applied", second.stdout)
        self.assertEqual(
            self.dawn_script.read_bytes(),
            self.dawn_source.replace(
                "SCRIPT_DIR = os.path.dirname(__file__)\n",
                "SCRIPT_DIR = os.path.dirname(os.path.realpath(__file__))\n",
            ).encode("utf-8"),
        )


if __name__ == "__main__":
    unittest.main()
