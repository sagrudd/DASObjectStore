"""Read exact ordinary DAS RPM witnesses; selection remains with Terraform."""
import re
import sys
import tomllib
from pathlib import Path

VERSION = r"(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)"
PRE = r"-pre\.[1-9][0-9]*"
PISTIS = ("pistis-canonical", "pistis-cose", "pistis-crypto", "pistis-protocol")


def load(path):
    with path.open("rb") as source:
        return tomllib.load(source)


def pin(dependencies, name, repo):
    row = dependencies[name]
    if (row["git"] != f"https://github.com/sagrudd/{repo}.git"
            or not re.fullmatch(r"[0-9a-f]{40}", row["rev"])
            or not re.fullmatch("=" + VERSION + "(?:" + PRE + ")?", row["version"])
            or set(row) & {"path", "branch", "tag", "registry", "registry-index"}):
        raise ValueError(f"{name} requires an exact supported Git version and revision")
    return row["version"][1:], row["rev"]


def require_locked(packages, name, repo, selected):
    version, revision = selected
    source = f"git+https://github.com/sagrudd/{repo}.git?rev={revision}#{revision}"
    records = [(row["version"], row.get("source")) for row in packages if row["name"] == name]
    if records != [(version, source)]:
        raise ValueError(f"owner-selected DAS Cargo.lock must contain one exact {name} {version} at {revision}")


def read(root):
    parent = root.parent
    checkout = lambda repo: parent / repo / "Cargo.toml"
    das = load(root / "Cargo.toml")
    das_version = das["workspace"]["package"]["version"]
    if not re.fullmatch(VERSION + PRE, das_version):
        raise ValueError("exact numbered ordinary DAS workspace prerelease required")
    packages = load(root / "Cargo.lock")["package"]
    roots = [row for row in packages if row["name"] == "dasobjectstore-cli"]
    if len(roots) != 1 or roots[0]["version"] != das_version or "source" in roots[0]:
        raise ValueError("owner-selected DAS Cargo.lock disagrees with the appliance workspace prerelease")

    das_dependencies = das["workspace"]["dependencies"]
    core = pin(das_dependencies, "prosopikon-core", "prosopikon")
    prox = pin(das_dependencies, "proxenos", "proxenos")
    direct_pistis = pin(das_dependencies, "pistis-canonical", "pistis")
    for name, repo, selected in (("prosopikon-core", "prosopikon", core), ("proxenos", "proxenos", prox),
                                 ("pistis-canonical", "pistis", direct_pistis)):
        require_locked(packages, name, repo, selected)

    core_manifest = load(parent / "prosopikon/crates/prosopikon-core/Cargo.toml")
    prox_manifest = load(checkout("proxenos"))
    if core_manifest["package"]["version"] != core[0] or prox_manifest["package"]["version"] != prox[0]:
        raise ValueError("staged Core or Proxenos source version disagrees with the selected lock")
    core_thes = pin(core_manifest["dependencies"], "thesaurophylax-api", "thesaurophylax")
    prox_thes = pin(prox_manifest["dependencies"], "thesaurophylax-api", "thesaurophylax")
    if core_thes != prox_thes:
        raise ValueError("Core and Proxenos select different Thes API originals; the owner stages one checkout")
    require_locked(packages, "thesaurophylax-api", "thesaurophylax", prox_thes)

    core_dependencies = load(checkout("prosopikon"))["workspace"]["dependencies"]
    for name in PISTIS:
        selected = pin(core_dependencies, name, "pistis")
        if selected[1] != direct_pistis[1]:
            raise ValueError("Core and DAS select different Pistis originals")
        require_locked(packages, name, "pistis", selected)
    return core[1], direct_pistis[1], prox[0], prox[1], prox_thes[0], prox_thes[1]


if __name__ == "__main__":
    try:
        print(*read(Path(sys.argv[1])))
    except (IndexError, KeyError, OSError, TypeError, ValueError) as error:
        sys.exit(f"DAS ordinary RPM source witness rejected: {error}")
