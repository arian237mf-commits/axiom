"""Check the hosted QA build and local evidence without launching the installer.

Python 3.11+. Supply a GitHub Actions ZIP or the unzipped installer. The
evidence directory and the independently obtained hash must be trusted.
"""
from argparse import ArgumentParser
import hashlib
from pathlib import Path
import json
import re
import zipfile

ROOT = Path(__file__).resolve().parents[1]
EVIDENCE = ROOT / "docs/evidence"


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def digest(handle):
    return hashlib.file_digest(handle, "sha256").hexdigest()


def evidence():
    meta = json.loads((EVIDENCE / "qa3-package.json").read_text(encoding="utf-8"))
    job = (EVIDENCE / "qa3-windows.txt").read_text(encoding="utf-8")
    local = (EVIDENCE / "qa3-rust.txt").read_text(encoding="utf-8")
    ui = (EVIDENCE / "qa3-browser.txt").read_text(encoding="utf-8")
    require(re.findall(r"^Revision ([a-f0-9]{40})$", job, re.M) == [meta["revision"]],
            "Unexpected build revision")
    for label in ("Installer", "Executable"):
        row = meta[label.lower()]
        require(f"{label} bytes {row['bytes']} SHA256 {row['sha256'].upper()}" in job,
                f"{label} differs from hosted results")
    def rust_count(log):
        return sum(int(x) for x in re.findall(r"^test result: ok\. (\d+) passed; 0 failed; 0 ignored;", log, re.M))
    require(rust_count(local) == rust_count(job) == meta["rust_tests"] > 0,
            "Rust result counts differ")
    cases = re.findall(r"✓\s+(\d+) tests/ui.spec.ts:", ui)
    require([int(x) for x in cases] == list(range(1, meta["browser_tests"] + 1)),
            "Missing, repeated or reordered browser case")
    for log in [ui, job]:
        require(re.search(rf"^\s*{len(cases)} passed \(", log, re.M), "Browser result mismatch")
    for log in [(EVIDENCE / "qa3-quality.txt").read_text(encoding="utf-8"), job]:
        require(re.search(rf"Tests\s+{meta['frontend_tests']} passed", log), "Frontend result mismatch")
    for marker in ["Database after first launch passed", "Database schema 5, integrity",
                   "Reinstall, second open, uninstall and database preservation passed"]:
        require(marker in job, "Missing Windows check " + marker)
    return meta


def verify(path, meta):
    installer = meta["installer"]
    if path.suffix.lower() == ".zip":
        require(path.stat().st_size == meta["zip"]["bytes"], "Bad Actions ZIP size")
        with path.open("rb") as src:
            require(digest(src) == meta["zip"]["sha256"], "Bad Actions ZIP digest")
        with zipfile.ZipFile(path) as archive:
            members = archive.infolist()
            require(len(members) == 1 and members[0].filename.lower().endswith(".exe"),
                    "Expected one installer")
            require(members[0].file_size == installer["bytes"], "Bad archived installer size")
            with archive.open(members[0]) as src:
                found = digest(src)
    else:
        require(path.stat().st_size == installer["bytes"], "Bad installer size")
        with path.open("rb") as src:
            found = digest(src)
    require(found == installer["sha256"], "Bad installer digest")
    print(f"Verified {path.name} against {meta['revision']}")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("files", nargs="+", type=Path)
    args = parser.parse_args()
    info = evidence()
    for source in args.files:
        verify(source, info)
