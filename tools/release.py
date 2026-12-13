"""Keep Cartouche's version in step everywhere, and check a release tag.

Shape ported from Worldmap MCP's tools/release.py (our MIT code, NOTICE.md):
`check`, `set-version` and a smoke test of the built package; the public
repository's workflow (.github/workflows/release.yml) builds the package.

    python tools/release.py check [--tag vX.Y.Z]
    python tools/release.py set-version X.Y.Z
    python tools/release.py notes            # the version's CHANGELOG section
    python tools/release.py smoke ZIP        # Windows: the release zip works

`check` passes when every source below names the same major.minor.patch
version, CHANGELOG.md has a `## X.Y.Z` heading, and the tag (if given) is
`vX.Y.Z`. Exit 0 ok, 1 not.
"""

from __future__ import annotations

import argparse
import hashlib
import re
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[1]
VERSION_RE = r"(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)"
CHANGELOG = "CHANGELOG.md"

# (label, path relative to the repository, pattern with one version group)
VERSION_SOURCES = (
    ("cli", "crates/cartouche-cli/Cargo.toml", r'(?m)^version = "([^"]+)"'),
    ("core", "crates/cartouche-core/Cargo.toml", r'(?m)^version = "([^"]+)"'),
    ("manager", "manager/src-tauri/Cargo.toml", r'(?m)^version = "([^"]+)"'),
    ("lock-cli", "Cargo.lock", r'(?m)^name = "cartouche-cli"\nversion = "([^"]+)"'),
    ("lock-core", "Cargo.lock", r'(?m)^name = "cartouche-core"\nversion = "([^"]+)"'),
    ("lock-manager", "Cargo.lock", r'(?m)^name = "cartouche-manager"\nversion = "([^"]+)"'),
    ("tauri", "manager/src-tauri/tauri.conf.json", r'(?m)^  "version": "([^"]+)"'),
    ("ui", "manager/ui/package.json", r'(?m)^  "version": "([^"]+)"'),
    ("ui-lock", "manager/ui/package-lock.json", r'(?m)^  "version": "([^"]+)"'),
    ("ui-lock-root", "manager/ui/package-lock.json", r'"": \{\s*"name": "[^"]*",\s*"version": "([^"]+)"'),
    ("loader", "loader/loader.gd", r'(?m)^const LOADER_VERSION = "([^"]+)"'),
)


def versions(root: Path) -> dict[str, str]:
    found = {}
    for label, relative, pattern in VERSION_SOURCES:
        match = re.search(pattern, (root / relative).read_text(encoding="utf-8"))
        if not match:
            raise ValueError(f"no {label} version in {relative}")
        found[label] = match.group(1)
    return found


def check_versions(root: Path, tag: str | None = None) -> str:
    found = versions(root)
    if len(set(found.values())) != 1:
        raise ValueError(f"versions disagree: {found}")
    version = found["cli"]
    if not re.fullmatch(VERSION_RE, version):
        raise ValueError(f"version {version} is not major.minor.patch")
    changelog = (root / CHANGELOG).read_text(encoding="utf-8")
    heading = re.search(rf"(?m)^## {re.escape(version)}(?: .*)?$", changelog)
    if not heading:
        raise ValueError(f"{CHANGELOG} has no `## {version}` heading")
    if tag is not None and tag != f"v{version}":
        raise ValueError(f"tag {tag} does not match version v{version}")
    if tag is not None and "unreleased" in heading.group(0).lower():
        raise ValueError(f"{CHANGELOG} still calls {version} unreleased; date it before tagging")
    return version


def set_version(root: Path, version: str) -> None:
    """Rewrites every source; reads them all before writing any."""
    if not re.fullmatch(VERSION_RE, version):
        raise ValueError(f"{version} is not major.minor.patch")
    texts: dict[str, str] = {}
    for label, relative, pattern in VERSION_SOURCES:
        text = texts.get(relative) or (root / relative).read_text(encoding="utf-8")
        match = re.search(pattern, text)
        if not match:
            raise ValueError(f"no {label} version in {relative}")
        start, end = match.span(1)
        texts[relative] = text[:start] + version + text[end:]
    for relative, text in texts.items():
        (root / relative).write_text(text, encoding="utf-8", newline="\n")


def notes_from(changelog: str, version: str) -> str:
    """The text under `## <version>`, up to the next `## ` heading."""
    match = re.search(rf"(?m)^## {re.escape(version)}(?: .*)?$", changelog)
    if not match:
        raise ValueError(f"{CHANGELOG} has no `## {version}` heading")
    rest = changelog[match.end():]
    end = re.search(r"(?m)^## ", rest)
    return (rest[: end.start()] if end else rest).strip()


# What the Windows zip holds, under one folder named like the zip.
ZIP_FILES = (
    "cartouche-manager.exe",
    "cartouche.exe",
    "INSTALL.txt",
    "LICENSE",
    "NOTICE.md",
    "CHANGELOG.md",
)


def run_program(args: list[str]) -> tuple[int, str]:
    done = subprocess.run(args, capture_output=True, text=True, timeout=120)
    return done.returncode, done.stdout + done.stderr


# The folder every release zip holds (the in-app updater requires it), so an
# install keeps one name through updates. The zip's own name carries the version.
TOP = "Cartouche"


def zip_problems(zip_path: Path, version: str) -> list[str]:
    top = TOP
    problems = []
    if zip_path.name != f"cartouche-{version}-windows-x64.zip":
        problems.append(f"zip name {zip_path.name} is not cartouche-{version}-windows-x64.zip")
    with zipfile.ZipFile(zip_path) as bundle:
        # orig_filename: on Windows, zipfile turns `\` into `/` in `filename`.
        names = [i.orig_filename for i in bundle.infolist() if not i.orig_filename.endswith("/")]
    files = set()
    for name in names:
        # The in-app updater refuses any entry with `\`, so the smoke does too.
        if "\\" in name:
            problems.append(f"backslash (\\) in a zip entry: {name}")
            continue
        path = PurePosixPath(name)
        if path.is_absolute() or ".." in path.parts or len(path.parts) != 2 or path.parts[0] != top:
            problems.append(f"unexpected path in the zip (everything goes in {TOP}/): {name}")
        else:
            files.add(path.parts[1])
    missing = sorted(set(ZIP_FILES) - files)
    extra = sorted(files - set(ZIP_FILES))
    if missing:
        problems.append(f"missing from the zip: {', '.join(missing)}")
    if extra:
        problems.append(f"unexpected in the zip: {', '.join(extra)}")
    return problems


DETAIL_NAMES = ("CompanyName", "ProductName", "FileVersion", "LegalCopyright", "OriginalFilename")
PROGRAMS = ("cartouche.exe", "cartouche-manager.exe")


def version_info(path: Path) -> dict[str, str] | None:
    """The version resource's strings of a Windows program (empty when it
    has none), or None off Windows, where they can't be read."""
    if sys.platform != "win32":
        return None
    import ctypes
    from ctypes import wintypes

    ver = ctypes.WinDLL("version")
    ver.GetFileVersionInfoSizeW.argtypes = [wintypes.LPCWSTR, ctypes.POINTER(wintypes.DWORD)]
    ver.GetFileVersionInfoSizeW.restype = wintypes.DWORD
    ver.GetFileVersionInfoW.argtypes = [wintypes.LPCWSTR, wintypes.DWORD, wintypes.DWORD, ctypes.c_void_p]
    ver.GetFileVersionInfoW.restype = wintypes.BOOL
    ver.VerQueryValueW.argtypes = [ctypes.c_void_p, wintypes.LPCWSTR, ctypes.POINTER(ctypes.c_void_p), ctypes.POINTER(wintypes.UINT)]
    ver.VerQueryValueW.restype = wintypes.BOOL
    size = ver.GetFileVersionInfoSizeW(str(path), None)
    if not size:
        return {}
    data = ctypes.create_string_buffer(size)
    if not ver.GetFileVersionInfoW(str(path), 0, size, data):
        return {}
    value, length = ctypes.c_void_p(), wintypes.UINT()
    if not ver.VerQueryValueW(data, r"\VarFileInfo\Translation", ctypes.byref(value), ctypes.byref(length)) or length.value < 4:
        return {}
    lang, codepage = ctypes.cast(value, ctypes.POINTER(wintypes.WORD * 2)).contents
    info = {}
    for name in DETAIL_NAMES:
        block = rf"\StringFileInfo\{lang:04x}{codepage:04x}\{name}"
        if ver.VerQueryValueW(data, block, ctypes.byref(value), ctypes.byref(length)) and length.value:
            info[name] = ctypes.wstring_at(value, length.value).rstrip("\x00")
    return info


def detail_problems(folder: Path, version: str, read=None) -> list[str]:
    """Problems with each program's details (company, product, version,
    copyright, file name), which Windows and security software show. Not checked where
    they can't be read (off Windows)."""
    read = read or version_info
    want = {"CompanyName": "Knownframe", "ProductName": "Cartouche", "FileVersion": version}
    problems = []
    for program in PROGRAMS:
        info = read(folder / program)
        if info is None:
            continue
        for name, value in {**want, "OriginalFilename": program}.items():
            if info.get(name, "") != value:
                problems.append(f"{program}: {name} is {info.get(name, '')!r}, not {value!r}")
        if not info.get("LegalCopyright", "").strip():
            problems.append(f"{program}: LegalCopyright is empty")
    return problems


def smoke(zip_path: Path, version: str, run=run_program) -> list[str]:
    """Problems with the release zip, empty when it works: the right files,
    `cartouche --version`, each program's details, and an install and
    uninstall on a stand-in Godot project with its own state folder (nothing
    of the user's is touched)."""
    problems = zip_problems(zip_path, version)
    if problems:
        return problems
    top = TOP
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        with zipfile.ZipFile(zip_path) as bundle:
            bundle.extractall(work / "unzipped")
        cli = str(work / "unzipped" / top / "cartouche.exe")
        code, out = run([cli, "--version"])
        if code != 0 or out.strip() != f"cartouche {version}":
            return [f"cartouche --version said {out.strip()!r} (exit {code}), not 'cartouche {version}'"]
        problems.extend(detail_problems(work / "unzipped" / top, version))
        game, state, exe = work / "game", work / "state", work / "Godot.exe"
        game.mkdir()
        (game / "project.godot").write_text("config_version=3\n", encoding="utf-8")
        exe.write_bytes(b"stand-in")
        base = [cli, "--state-dir", str(state)]
        code, out = run([*base, "--exe", str(exe), "install", str(game)])
        cfg = game / "override.cfg"
        if code != 0 or not cfg.is_file():
            return [f"install failed (exit {code}): {out.strip()}"]
        if not cfg.read_text(encoding="utf-8").startswith("; written by cartouche"):
            problems.append("install wrote an override.cfg that is not Cartouche's")
        loader = state / "loader" / "loader.gd"
        found = re.search(r'(?m)^const LOADER_VERSION = "([^"]+)"', loader.read_text(encoding="utf-8")) if loader.is_file() else None
        if not found or found.group(1) != version:
            problems.append(f"the installed loader is not version {version}")
        code, out = run([*base, "uninstall", str(game)])
        if code != 0 or cfg.exists():
            problems.append(f"uninstall failed (exit {code}): {out.strip()}")
    return problems


def release_files(version: str) -> list[str]:
    """Each system's Update now file, named as `self_update::asset_name`
    names it."""
    return [
        f"cartouche-{version}-windows-x64.zip",
        f"cartouche-{version}-macos-universal.zip",
        f"cartouche-{version}-linux-amd64.deb",
    ]


def sums_problems(folder: Path, version: str) -> list[str]:
    """Problems with a release's downloads in `folder`: `SHA256SUMS` must
    list each system's Update now file (Update now refuses a file it has no
    line for), and every line must match its file there."""
    sums = folder / "SHA256SUMS"
    if not sums.is_file():
        return [f"no SHA256SUMS in {folder}"]
    listed: dict[str, str] = {}
    for line in sums.read_text(encoding="utf-8").splitlines():
        parts = line.split()
        if len(parts) == 2:
            listed[parts[1].lstrip("*")] = parts[0].lower()
    problems = [f"SHA256SUMS has no line for {name}" for name in release_files(version) if name not in listed]
    for name, want in listed.items():
        path = folder / name
        if not path.is_file():
            problems.append(f"{name} is listed but not in {folder}")
        elif hashlib.sha256(path.read_bytes()).hexdigest() != want:
            problems.append(f"{name} does not match its line in SHA256SUMS")
    return problems


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = parser.add_subparsers(dest="command", required=True)
    check = sub.add_parser("check")
    check.add_argument("--tag")
    setv = sub.add_parser("set-version")
    setv.add_argument("version")
    sub.add_parser("notes")
    smoke_cmd = sub.add_parser("smoke")
    smoke_cmd.add_argument("zip", type=Path)
    sums_cmd = sub.add_parser("sums", help="check a draft's downloads against SHA256SUMS")
    sums_cmd.add_argument("folder", type=Path)
    args = parser.parse_args(argv)
    try:
        if args.command == "check":
            print(f"version {check_versions(ROOT, args.tag)} ok")
        elif args.command == "notes":
            print(notes_from((ROOT / CHANGELOG).read_text(encoding="utf-8"), check_versions(ROOT)))
        elif args.command == "sums":
            problems = sums_problems(args.folder, check_versions(ROOT))
            for problem in problems:
                print(f"sums: {problem}")
            if problems:
                return 1
            print("sums: every system's file is listed and matches")
        elif args.command == "smoke":
            problems = smoke(args.zip, check_versions(ROOT))
            if sys.platform != "win32":
                print("smoke: program details not checked (they need Windows to read)")
            for problem in problems:
                print(f"smoke: {problem}")
            if problems:
                return 1
            print(f"smoke: {args.zip.name} ok")
        else:
            set_version(ROOT, args.version)
            print(f"set {len(VERSION_SOURCES)} version sources to {args.version}; add `## {args.version}` to {CHANGELOG}")
    except (OSError, ValueError) as e:
        print(f"release: {e}")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
