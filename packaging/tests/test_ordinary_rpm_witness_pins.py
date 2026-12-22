"""Synthetic owner-staged packages; never opens Git remotes or runs Cargo."""
from pathlib import Path
import runpy
import tempfile
import unittest

READER = runpy.run_path(str(Path(__file__).resolve().parents[1] / "ordinary-rpm-witness-pins.py"))
read = READER["read"]
CORE, PIST, PROX, THES = ("a"*40, "b"*40, "c"*40, "d"*40)
PINS = [("prosopikon-core", "prosopikon", "0.47.3-pre.2", CORE),
        ("proxenos", "proxenos", "0.70.7", PROX),
        ("thesaurophylax-api", "thesaurophylax", "0.94.9-pre.2", THES),
        *((name, "pistis", "0.1.1", PIST) for name in READER["PISTIS"])]


def pin(name, repo, version, revision):
    return f'{name} = {{ git = "https://github.com/sagrudd/{repo}.git", version = "={version}", rev = "{revision}" }}\n'


def locked(name, repo, version, revision):
    return (f'[[package]]\nname = "{name}"\nversion = "{version}"\n'
            f'source = "git+https://github.com/sagrudd/{repo}.git?rev={revision}#{revision}"\n')


class OrdinaryPins(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.parent = Path(temp.name)
        self.root = self.parent / "dasobjectstore"
        self.write("dasobjectstore/Cargo.toml", '[workspace.package]\nversion = "0.188.17-pre.2"\n'
                   '[workspace.dependencies]\n' + "".join(pin(*PINS[i]) for i in (0, 1, 3)))
        self.write("prosopikon/crates/prosopikon-core/Cargo.toml",
                   '[package]\nversion = "0.47.3-pre.2"\n[dependencies]\n' + pin(*PINS[2]))
        self.write("prosopikon/Cargo.toml", "[workspace.dependencies]\n"
                   + "".join(pin(*row) for row in PINS[3:]))
        self.write("proxenos/Cargo.toml", '[package]\nversion = "0.70.7"\n[dependencies]\n' + pin(*PINS[2]))
        self.write("dasobjectstore/Cargo.lock", 'version = 4\n[[package]]\n'
                   'name = "dasobjectstore-cli"\nversion = "0.188.17-pre.2"\n'
                   + "".join(locked(*row) for row in PINS))

    def write(self, relative, text):
        path = self.parent / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)

    def replace(self, relative, old, new):
        path = self.parent / relative
        self.write(relative, path.read_text().replace(old, new, 1))

    def test_stable_and_prerelease_suppliers(self):
        self.assertEqual(read(self.root), (CORE, PIST, "0.70.7", PROX, "0.94.9-pre.2", THES))

    def test_stale_lock(self):
        self.replace("dasobjectstore/Cargo.lock", "0.47.3-pre.2", "0.47.2")
        with self.assertRaisesRegex(ValueError, "one exact prosopikon-core"):
            read(self.root)

    def test_ambiguous_lock(self):
        path = self.root / "Cargo.lock"
        path.write_text(path.read_text() + locked(*PINS[3]))
        with self.assertRaisesRegex(ValueError, "one exact pistis-canonical"):
            read(self.root)

    def test_wrong_thes_original(self):
        self.replace("proxenos/Cargo.toml", THES, "e" * 40)
        with self.assertRaisesRegex(ValueError, "different Thes API originals"):
            read(self.root)

    def test_bad_workspace_prerelease(self):
        self.replace("dasobjectstore/Cargo.toml", "pre.2", "pre.02")
        with self.assertRaisesRegex(ValueError, "ordinary DAS workspace prerelease"):
            read(self.root)
