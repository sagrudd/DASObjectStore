"""Native, metadata-only checks of the real DAS appliance RPM producer."""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
SOURCE = (HERE / "build-rpm.sh").read_text()
COORDINATE = SOURCE.split("\ndas_rpm_coordinate() {", 1)[1].split("\ncase ", 1)[0]
HEADER = SOURCE.split('<<SPEC\n', 1)[1].split("\n%description", 1)[0]
FUNCTIONS = "das_rpm_coordinate() {" + COORDINATE + "\n"
NATIVE_HEADER = "dasobjectstore|0|0.188.17|1.pre.2.el10|x86_64"
NATIVE_FILENAME = "dasobjectstore-0.188.17-1.pre.2.el10.x86_64.rpm"


def run_function(body, *arguments):
    return subprocess.run(
        ["/bin/bash", "-c", "set -euo pipefail\n" + FUNCTIONS + body, "fixture", *map(str, arguments)],
        capture_output=True, text=True, check=False,
    )


def select_output(output, header=NATIVE_HEADER):
    return run_function("""
package_name=dasobjectstore
version=0.188.17
release=1.pre.2
prerelease_dist=.el10
prerelease_arch=x86_64
fixture_header=$2
# Mock only the native RPM reader; use genuine fresh directories and file
# selection. rpmspec separately verifies the metadata rendering below.
das_rpm_read_header() { printf '%s' "$fixture_header"; }
das_select_prerelease_output "$1"
""", output, header)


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

    def test_prerelease_holds_predeclared_native_x86_64(self):
        okay = run_function(
            'das_require_prerelease_architecture "$1" "$2"; printf "%s" "$prerelease_arch"',
            "x86_64", "x86_64")
        self.assertEqual((okay.returncode, okay.stdout), (0, "x86_64"))
        for runtime, target in (("aarch64", "aarch64"), ("x86_64", "aarch64"), ("aarch64", "x86_64")):
            with self.subTest(runtime=runtime, target=target):
                result = run_function('das_require_prerelease_architecture "$1" "$2"', runtime, target)
                self.assertNotEqual(result.returncode, 0)

    def test_prerelease_selects_fresh_attempt_not_retained_matching_rpm(self):
        with tempfile.TemporaryDirectory() as root:
            target = Path(root).resolve() / "target"
            stale = target / "rpm/rpmbuild/RPMS/x86_64" / NATIVE_FILENAME
            stale.parent.mkdir(parents=True)
            stale.write_bytes(b"retained expected package; not from this attempt")
            first = run_function('das_fresh_prerelease_workspace "$1"; printf "%s" "$prerelease_workspace"', target)
            second = run_function('das_fresh_prerelease_workspace "$1"; printf "%s" "$prerelease_workspace"', target)
            self.assertEqual((first.returncode, second.returncode), (0, 0))
            first, second = Path(first.stdout), Path(second.stdout)
            self.assertEqual((first.parent, second.parent), (target, target))
            self.assertNotEqual(first, second)
            output = first / "rpmbuild/RPMS"
            fresh = output / "x86_64" / NATIVE_FILENAME
            fresh.parent.mkdir(parents=True)
            self.assertNotEqual(select_output(output).returncode, 0)
            fresh.write_bytes(b"new attempt")
            result = select_output(output)
            self.assertEqual((result.returncode, result.stdout.strip()), (0, str(fresh)), result.stderr)
            self.assertTrue(stale.exists())

    def test_prerelease_denies_wrong_arch_extra_file_and_symlink_or_hardlink(self):
        with tempfile.TemporaryDirectory() as root:
            output = Path(root).resolve() / "rpmbuild/RPMS"
            exact = output / "x86_64" / NATIVE_FILENAME
            exact.parent.mkdir(parents=True)
            wrong = output / "aarch64" / NATIVE_FILENAME.replace("x86_64", "aarch64")
            wrong.parent.mkdir()
            wrong.write_bytes(b"foreign architecture")
            self.assertNotEqual(select_output(output, NATIVE_HEADER.replace("x86_64", "aarch64")).returncode, 0)
            exact.write_bytes(b"candidate")
            self.assertNotEqual(select_output(output).returncode, 0)
            wrong.unlink()
            self.assertNotEqual(select_output(output, NATIVE_HEADER.replace("x86_64", "aarch64")).returncode, 0)
            foreign = output.parent / "foreign"
            exact.rename(foreign)
            exact.symlink_to(foreign)
            self.assertNotEqual(select_output(output).returncode, 0)
            exact.unlink()
            os.link(foreign, exact)
            self.assertNotEqual(select_output(output).returncode, 0)

    def test_prerelease_provenance_rejects_a_revision_other_than_checkout(self):
        body = """
repo_root=/fixture
fixture_head=$1
DAS_PACKAGE_SOURCE_REVISION=$2
git() { printf '%s\n' "$fixture_head"; }
das_check_prerelease_source_identity
"""
        self.assertEqual(run_function(body, "a" * 40, "a" * 40).returncode, 0)
        self.assertNotEqual(run_function(body, "a" * 40, "b" * 40).returncode, 0)

    def test_prerelease_rejects_unknown_or_ambiguous_source_spellings(self):
        for version in ("0.188.17-pre.0", "0.188.17-pre.02", "0.188.17-rc.2",
                        "00.188.17-pre.2", "0.188.17-pre.2%{dist}", "0.188.17+meta"):
            with self.subTest(version=version):
                self.assertNotEqual(render(version, ".el10").returncode, 0)
