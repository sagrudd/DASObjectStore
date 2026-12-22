"""Native, metadata-only checks of the real DAS appliance RPM producer."""
from pathlib import Path
import subprocess
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
SOURCE = (HERE / "build-rpm.sh").read_text()
COORDINATE = SOURCE.split("\ndas_rpm_coordinate() {", 1)[1].split("\ncase ", 1)[0]
HEADER = SOURCE.split('<<SPEC\n', 1)[1].split("\n%description", 1)[0]


def render(version, dist, release="1"):
    command = """set -eu
package_name=dasobjectstore
source_version=$1
version=$1
release=$3
prerelease_dist=
das_rpm_coordinate() {""" + COORDINATE + """
das_rpm_coordinate "$2"
printf '%s\\n' "$prerelease_dist"
cat <<SPEC
""" + HEADER + """
%description
DAS metadata-only fixture
%files
SPEC
"""
    return subprocess.run(
        ["/bin/bash", "-c", command, "fixture", version, dist, release],
        capture_output=True, text=True, check=False,
    )


class ApplianceCoordinateTests(unittest.TestCase):
    def check_header(self, version, dist, expected, *, release="1"):
        rendered = render(version, dist, release)
        self.assertEqual(rendered.returncode, 0, rendered.stderr)
        marker, spec = rendered.stdout.split("\n", 1)
        self.assertEqual(marker, ".el10" if "-pre." in version else "")
        self.assertIn("Source0:        %{name}-%{version}.tar.gz", spec)
        with tempfile.TemporaryDirectory() as root:
            path = Path(root) / "fixture.spec"
            path.write_text(spec)
            fields = subprocess.check_output(
                ["/usr/bin/rpmspec", "--define", "dist " + dist, "-q", "--rpms",
                 "--qf", "%{NAME}|%{EPOCHNUM}|%{VERSION}|%{RELEASE}|%{ARCH}", str(path)],
                text=True,
            ).split("|")
        self.assertEqual(fields[:-1], ["dasobjectstore", "0", *expected])
        self.assertTrue(fields[-1])

    def test_real_appliance_prerelease_coordinate(self):
        self.check_header("0.188.17-pre.2", ".el10", ["0.188.17", "1.pre.2.el10"])

    def test_stable_el9_keeps_version_and_explicit_release(self):
        self.check_header("0.188.17", ".el9", ["0.188.17", "3.el9"], release="3")

    def test_prerelease_wrong_target_or_release_denied(self):
        for dist, release in ((".el9", "1"), (".el10_2", "1"), ("", "1"), (".el10", "3")):
            with self.subTest(dist=dist, release=release):
                self.assertNotEqual(render("0.188.17-pre.2", dist, release).returncode, 0)

    def test_prerelease_rejects_unknown_or_ambiguous_source_spellings(self):
        for version in ("0.188.17-pre.0", "0.188.17-pre.02", "0.188.17-rc.2",
                        "00.188.17-pre.2", "0.188.17-pre.2%{dist}", "0.188.17+meta"):
            with self.subTest(version=version):
                self.assertNotEqual(render(version, ".el10").returncode, 0)
