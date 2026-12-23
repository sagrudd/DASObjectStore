import os
from pathlib import Path
import subprocess
import tempfile
import unittest


SCRIPTS = Path(__file__).resolve().parents[1] / "scripts"


class ReportInputsTests(unittest.TestCase):
    def setUp(self):
        work = tempfile.TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.root = Path(work.name)
        paths = subprocess.check_output(
            ["/bin/sh", "-c",
             '. "$1"; for p in $providers; do for w in $workloads; do '
             'expected_report_path "$2" "$p" "$w"; done; done',
             "matrix", str(SCRIPTS / "matrix.sh"), str(self.root)],
            text=True,
        ).splitlines()
        self.assertEqual(len(paths), 18)
        for path in map(Path, paths):
            path.parent.mkdir(parents=True)
            path.write_text("metric\tvalue\n", encoding="utf-8")
        self.sample = self.root / "garage/workloads/large-object/report.tsv"

    def invoke(self, script, **environment):
        return subprocess.run(
            ["/bin/sh", str(SCRIPTS / script)],
            env=dict(os.environ, DASOBJECTSTORE_BENCH_OUTPUT_DIR=str(self.root), **environment),
            check=False, capture_output=True, text=True,
        )

    def test_regular_reports_are_present(self):
        check = self.invoke("check-report-inputs.sh")
        index = self.invoke("report-input-index.sh")
        self.assertEqual(check.returncode, 0, check.stderr)
        self.assertEqual(index.returncode, 0, index.stderr)
        self.assertEqual(index.stdout.count(" | present | "), 18)

    def test_empty_file_and_directory_cannot_satisfy_report_slot(self):
        for kind in ("empty file", "directory"):
            with self.subTest(kind=kind):
                self.sample.unlink()
                if kind == "directory":
                    self.sample.mkdir()
                else:
                    self.sample.touch()
                check = self.invoke("check-report-inputs.sh")
                index = self.invoke("report-input-index.sh")
                self.assertEqual(check.returncode, 66, check.stdout + check.stderr)
                self.assertIn(f"missing benchmark report: {self.sample}", check.stderr)
                self.assertEqual(index.returncode, 0, index.stderr)
                self.assertIn("| garage | large-object | missing | 0 |", index.stdout)

    def assert_sample_missing(self, **environment):
        check = self.invoke("check-report-inputs.sh", **environment)
        index = self.invoke("report-input-index.sh", **environment)
        self.assertEqual(check.returncode, 66, check.stdout + check.stderr)
        self.assertIn(f"missing benchmark report: {self.sample}", check.stderr)
        self.assertEqual(index.returncode, 0, index.stderr)
        self.assertIn("| garage | large-object | missing | 0 |", index.stdout)

    def test_unreadable_report_is_missing(self):
        original_mode = self.sample.stat().st_mode
        self.sample.chmod(0)
        try:
            if os.access(self.sample, os.R_OK):
                self.skipTest("effective user can read chmod-000 report")
            self.assert_sample_missing()
        finally:
            self.sample.chmod(original_mode)

    def test_failed_or_unusable_size_read_cannot_mark_report_present(self):
        binary = self.root / "bin"
        binary.mkdir()
        wc = binary / "wc"
        path = str(binary) + os.pathsep + os.environ["PATH"]
        for command in ("printf 42; exit 1", "printf bogus", "printf 0"):
            with self.subTest(command=command):
                wc.write_text("#!/bin/sh\n" + command + "\n", encoding="utf-8")
                wc.chmod(0o700)
                self.assert_sample_missing(PATH=path)

    def test_readable_symlink_is_present_but_broken_link_is_missing(self):
        target = self.root / "forwarded.tsv"
        self.sample.rename(target)
        self.sample.symlink_to(target)
        self.assertEqual(self.invoke("check-report-inputs.sh").returncode, 0)
        self.assertIn("| garage | large-object | present | 13 |",
                      self.invoke("report-input-index.sh").stdout)
        target.unlink()
        self.assert_sample_missing()
