import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


SCRIPT = Path(__file__).resolve().parents[1] / "scripts" / "environment-snapshot.sh"


class EnvironmentSnapshotTests(unittest.TestCase):
    def snapshot(self, aws=None, docker=True):
        with tempfile.TemporaryDirectory() as directory:
            binary = Path(directory)
            for command in ("awk", "cat", "sed"):
                (binary / command).symlink_to(shutil.which(command, path=os.defpath))
            scripts = {
                "uname": "printf 'fixture\\n'",
                "sysctl": "printf 'fixture\\n'",
            }
            if docker:
                scripts["docker"] = "printf 'Docker fixture\\n'"
            if aws is not None:
                scripts["aws"] = aws
            for name, command in scripts.items():
                program = binary / name
                program.write_text("#!/bin/sh\n" + command + "\n", encoding="utf-8")
                program.chmod(0o700)
            return subprocess.check_output(
                ["/bin/sh", str(SCRIPT)],
                env=dict(os.environ, PATH=str(binary), DASOBJECTSTORE_AWS_CLI_IMAGE="fixture/aws:2"),
                text=True,
            )

    def test_failed_version_probe_is_not_a_different_backend(self):
        report = self.snapshot(aws="printf 'aws-cli/partial\\n' >&2; exit 1")
        self.assertIn("| AWS CLI backend | `local aws` |", report)
        self.assertIn("| AWS CLI version | `unknown` |", report)
        self.assertNotIn("aws-cli/partial", report)

    def test_reports_versions_from_stdout_or_stderr(self):
        for redirection in ("", " >&2"):
            with self.subTest(redirection=redirection):
                report = self.snapshot(aws="printf 'aws-cli/1.2.3 fixture\\n'" + redirection)
                self.assertIn("| AWS CLI backend | `local aws` |", report)
                self.assertIn("| AWS CLI version | `aws-cli/1.2.3 fixture` |", report)

    def test_when_local_aws_is_absent_existing_backend_distinction_remains(self):
        for docker, backend in ((True, "container: fixture/aws:2"), (False, "unavailable")):
            with self.subTest(docker=docker):
                report = self.snapshot(docker=docker)
                self.assertIn(f"| AWS CLI backend | `{backend}` |", report)
                self.assertIn("| AWS CLI version | `unknown` |", report)
