"""Check the hosted QA build and local evidence without launching the installer.

Python 3.11+. Supply a GitHub Actions ZIP or the unzipped installer. The
evidence directory and the independently obtained hash must be trusted.
"""
from argparse import ArgumentParser
import hashlib
from pathlib import Path
import json
import re
import subprocess
import struct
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
    for name, resource in meta["resources"].items():
        marker = f"Installed resource {name} SHA256 {resource['sha256'].upper()}"
        require(job.splitlines().count(marker) == 2, "Install or reinstall mismatch for " + name)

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


def inspect_installer(path, tool, meta):
    """Run only after the installer hash has been independently verified."""
    def command(mode, *options):
        return [tool, mode, *options, "--", str(path.resolve())]

    subprocess.run(command("t", "-bd"), check=True, stdout=subprocess.DEVNULL)
    listing = subprocess.check_output(command("l", "-ba", "-slt"), text=True)
    names = [x.replace(chr(92), "/") for x in re.findall(r"^Path = (.*)$", listing, re.M)]
    runtime = "$TEMP/MicrosoftEdgeWebView2RuntimeInstaller.exe"
    resources = ["LICENSES.txt", "THIRD_PARTY_NOTICES.md", "RELEASE_NOTES.md", "USER_GUIDE_FA.md"]
    plugins = ["System.dll", "modern-wizard.bmp", "nsDialogs.dll", "nsis_tauri_utils.dll", "StartMenu.dll"]
    expected = [runtime, "axiom.exe", *resources, *["$PLUGINSDIR/" + x for x in plugins]]
    require(sorted(names) == sorted(expected), "Unexpected, missing or duplicate NSIS members")
    print("NSIS archive check passed")
    print("Names", names)
    for member in ["axiom.exe", *resources, runtime]:
        # Output goes to a pipe. No archive path is ever used as a destination.
        with subprocess.Popen(command("x", "-so", "-bd") + [member], stdout=subprocess.PIPE) as proc:
            h = hashlib.sha256()
            size = 0
            header = b""
            while block := proc.stdout.read(1024 * 1024):
                if not size:
                    header = block[:65536]
                h.update(block)
                size += len(block)
            require(proc.wait() == 0 and size > 0, "Could not read " + member)
        if member == "axiom.exe":
            offset = struct.unpack_from("<I", header, 0x3c)[0]
            require(header[:2] == b"MZ" and header[offset:offset+6] == b"PE\0\0\x64\x86",
                    "Application is not an AMD64 PE executable")
            target = meta["executable"]
        elif member == runtime:
            target = meta["runtime"]
        else:
            target = meta["resources"][member]
            source = ROOT / ("docs" if member in resources[2:] else "") / member
            with source.open("rb") as handle:
                require(digest(handle) == target["sha256"], "Checkout differs for " + member)
        require(h.hexdigest() == target["sha256"] and size == target["bytes"],
                "Payload mismatch for " + member)
        print("Verified", member, size, h.hexdigest())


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
    parser.add_argument("--inspect-with", metavar="7ZZ", help="Check the extracted NSIS file using a trusted 7-Zip executable")
    args = parser.parse_args()
    info = evidence()
    for source in args.files:
        verify(source, info)
        if args.inspect_with and source.suffix.lower() != ".zip":
            inspect_installer(source, args.inspect_with, info)
    if args.inspect_with:
        require(any(p.suffix.lower() != ".zip" for p in args.files), "Include an extracted installer to inspect")
