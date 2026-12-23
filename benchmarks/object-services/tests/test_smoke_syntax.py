import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


SCRIPT = Path(__file__).resolve().parents[1] / "scripts" / "smoke-test.sh"


class SmokeSyntaxTests(unittest.TestCase):
    def run_fixture(self, malformed=None):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            scripts = root / "scripts"
            workloads = root / "workloads"
            scripts.mkdir()
            workloads.mkdir()
            shutil.copyfile(SCRIPT, scripts / SCRIPT.name)
            for path in (scripts / "00-valid.sh", workloads / "later.sh"):
                path.write_text("#!/bin/sh\n:\n", encoding="utf-8")
            if malformed is not None:
                (root / malformed).write_text("#!/bin/sh\nif true; then\n", encoding="utf-8")
            preflight = scripts / "preflight.sh"
            preflight.write_text(
                "#!/bin/sh\n: > preflight-called\nexit 42\n", encoding="utf-8",
            )
            preflight.chmod(0o700)
            result = subprocess.run(
                ["/bin/sh", str(scripts / SCRIPT.name)],
                cwd=root, env=dict(os.environ, TMPDIR=str(root)),
                capture_output=True, text=True, check=False,
            )
            return result, (root / "preflight-called").exists()

    def test_later_invalid_scripts_or_workloads_stop_before_preflight(self):
        for path in ("scripts/zz-invalid.sh", "workloads/later.sh"):
            with self.subTest(path=path):
                result, preflight_called = self.run_fixture(path)
                self.assertFalse(preflight_called, result.stdout + result.stderr)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(Path(path).name, result.stderr)

    def test_well_formed_shell_files_reach_preflight(self):
        result, preflight_called = self.run_fixture()
        self.assertTrue(preflight_called, result.stdout + result.stderr)
        self.assertEqual(result.returncode, 42)  # Stop before the rest of the real tests.
