"""Build, sign and (optionally) notarize the macOS Cartouche.app.

    python tools/package_macos.py [--identity NAME] [--notarize PROFILE]

Builds one universal Cartouche.app (Intel and Apple Silicon) with the
`cartouche` helper inside, signed with a "Developer ID Application"
certificate from the login keychain (the first one found, unless
--identity names one). Tauri signs with the hardened runtime.
`--identity -` signs ad hoc instead: for a test build, or CI without the
certificate; such an app cannot be notarized.

--notarize PROFILE sends the zipped app to Apple's notary service with
`xcrun notarytool --keychain-profile PROFILE`, waits, and staples the
ticket. Make the profile once, yourself (it asks for an app-specific
password, which this script never sees):

    xcrun notarytool store-credentials PROFILE --apple-id YOU --team-id TEAM

Output in dist/: cartouche-<version>-macos-universal.zip and SHA256SUMS
(the zip holds Cartouche.app, INSTALL.txt, LICENSE, NOTICE.md and
CHANGELOG.md). Exit 0 ok, 1 not. macOS only.
"""

from __future__ import annotations

import argparse
import hashlib
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TARGET = "universal-apple-darwin"
APP = ROOT / "target" / TARGET / "release" / "bundle" / "macos" / "Cartouche.app"
DIST = ROOT / "dist"
EXTRAS = ("packaging/INSTALL-macos.txt", "LICENSE", "NOTICE.md", "CHANGELOG.md")
TEMPLATES = ROOT / "tools" / "public_export_templates"


def extra_path(relative: str) -> Path:
    """The file in the repository, else its public-export template."""
    here = ROOT / relative
    return here if here.is_file() else TEMPLATES / relative


def developer_ids(listing: str) -> list[str]:
    """Names of "Developer ID Application" identities in `security find-identity` output."""
    return re.findall(r'^\s*\d+\) [0-9A-F]{40} "(Developer ID Application: [^"]+)"$', listing, re.M)


def version() -> str:
    text = (ROOT / "crates/cartouche-cli/Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'(?m)^version = "([^"]+)"', text)
    if not match:
        raise SystemExit("no version in crates/cartouche-cli/Cargo.toml")
    return match.group(1)


def run(*args: str, cwd: Path = ROOT, env: dict[str, str] | None = None) -> None:
    print("+", " ".join(args), flush=True)
    subprocess.run(args, cwd=cwd, env=env, check=True)


def zip_app(app: Path, out: Path, extras: tuple[str, ...] = ()) -> None:
    """A zip that keeps the app's links and signature (ditto, as Apple advises)."""
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp) / out.stem
        folder.mkdir()
        run("ditto", str(app), str(folder / app.name))
        for extra in extras:
            shutil.copyfile(extra_path(extra), folder / Path(extra).name.replace("-macos", ""))
        out.unlink(missing_ok=True)
        run("ditto", "-c", "-k", "--keepParent", str(folder), str(out))


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--identity", help="signing identity (default: the first Developer ID Application)")
    parser.add_argument("--notarize", metavar="PROFILE", help="notarytool keychain profile")
    args = parser.parse_args(argv)
    if args.identity == "-" and args.notarize:
        print("An ad-hoc signed app cannot be notarized.", file=sys.stderr)
        return 1
    if sys.platform != "darwin":
        print("package_macos.py runs on macOS only", file=sys.stderr)
        return 1

    identity = args.identity
    if not identity:
        listing = subprocess.run(
            ["security", "find-identity", "-v", "-p", "codesigning"],
            capture_output=True, text=True, check=True,
        ).stdout
        found = developer_ids(listing)
        if not found:
            print("No Developer ID Application certificate in the keychain.", file=sys.stderr)
            return 1
        identity = found[0]

    env = dict(os.environ, APPLE_SIGNING_IDENTITY=identity)
    tauri = ROOT / "manager/ui/node_modules/.bin/tauri"
    # A release build (notarized) always installs exactly the locked packages.
    if args.notarize or not tauri.exists():
        run("npm", "ci", cwd=ROOT / "manager/ui")
    run(str(tauri), "build", "--target", TARGET, "--config", "tauri.sidecar.conf.json",
        cwd=ROOT / "manager/src-tauri", env=env)
    run("codesign", "--verify", "--deep", "--strict", "--verbose=2", str(APP))

    if args.notarize:
        with tempfile.TemporaryDirectory() as tmp:
            upload = Path(tmp) / "Cartouche.zip"
            run("ditto", "-c", "-k", "--keepParent", str(APP), str(upload))
            run("xcrun", "notarytool", "submit", str(upload),
                "--keychain-profile", args.notarize, "--wait")
        run("xcrun", "stapler", "staple", str(APP))
        run("spctl", "--assess", "--type", "execute", "--verbose", str(APP))

    DIST.mkdir(exist_ok=True)
    name = f"cartouche-{version()}-macos-universal.zip"
    out = DIST / name
    zip_app(APP, out, EXTRAS)
    digest = hashlib.sha256(out.read_bytes()).hexdigest()
    (DIST / "SHA256SUMS").write_text(f"{digest}  {name}\n", encoding="ascii")
    said = "notarized and stapled" if args.notarize else "signed, not notarized"
    print(f"{out}\n{'signed ad hoc' if identity == '-' else said}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
