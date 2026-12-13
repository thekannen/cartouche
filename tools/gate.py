"""Run every offline check and EXIT NON-ZERO if any of them fails.

Pattern from Worldmap MCP's gate.py (our MIT code, see NOTICE.md). A shell
`for` loop over checks exits with its LAST check's status, so a red check in
the middle gets lost in scrollback. One list, one exit code.

    python tools/gate.py                 # everything offline (workspace incl. the manager crate)
    python tools/gate.py --quick         # skip the slow checks while iterating
    python tools/gate.py --godot PATH    # also build cartouche and run the fixture in stock Godot

Live checks against Wonderdraft are never here: they need the owner and a
throwaway map.
"""

from __future__ import annotations

import argparse
import os
import pathlib
import shutil
import subprocess
import sys

REPO = pathlib.Path(__file__).resolve().parents[1]
PYTHON = sys.executable
# The UI test files, named one by one: Node 22 takes a folder given to
# --test as a module to run, not a place to look for tests.
UI_TESTS = sorted(p.relative_to(REPO).as_posix() for p in (REPO / "manager/ui/tests").glob("*.test.ts"))

# (name, argv, slow). With --godot, main() adds the fixture check. cargo test
# is slow-flagged (compiles and runs the whole workspace), so --quick skips it;
# fmt and clippy stay in --quick.
CHECKS: list[tuple[str, list[str], bool]] = [
    ("release-check", [PYTHON, "tools/release.py", "check"], False),
    ("tools-tests", [PYTHON, "-m", "unittest", "discover", "-s", "tools", "-p", "test_*.py"], False),
    ("gdscript", [PYTHON, "tools/check_gdscript.py"], False),
    ("guide", [PYTHON, "tools/build_llms.py", "--check"], False),
    ("ui-tests", ["node", "--test", *UI_TESTS], False),
    ("cargo-fmt", ["cargo", "fmt", "--check"], False),
    ("cargo-clippy", ["cargo", "clippy", "--workspace", "--all-targets", "--", "-D", "warnings"], False),
    ("cargo-test", ["cargo", "test", "--workspace"], True),
]


def _env() -> dict[str, str]:
    """The environment, with ~/.cargo/bin on PATH when it exists."""
    env = dict(os.environ)
    cargo_bin = pathlib.Path.home() / ".cargo" / "bin"
    if cargo_bin.is_dir():
        env["PATH"] = str(cargo_bin) + os.pathsep + env.get("PATH", "")
    return env


def run(name: str, argv: list[str]) -> bool:
    print(f"--- {name}", flush=True)
    env = _env()
    if argv[0] == "cargo":
        # Resolve against the child's PATH (cargo may live only in ~/.cargo/bin).
        argv = [shutil.which("cargo", path=env.get("PATH")) or "cargo", *argv[1:]]
    try:
        ok = subprocess.run(argv, cwd=REPO, env=env).returncode == 0
    except FileNotFoundError:
        print(f"{argv[0]} not found")
        ok = False
    print(f"--- {name}: {'ok' if ok else 'FAILED'}", flush=True)
    return ok


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--quick", action="store_true", help="skip slow checks")
    parser.add_argument("--godot", help="path to a stock Godot 3.0.6 executable")
    args = parser.parse_args()
    checks = list(CHECKS)
    if args.godot:
        # The end-to-end cases drive target/debug/cartouche.exe, so build it first.
        checks.append(("cartouche-build", ["cargo", "build", "-p", "cartouche-cli"], True))
        # Every default fixture case (about a minute); --quick skips it.
        checks.append(("fixture", [PYTHON, "tools/fixture.py", "--godot", args.godot], True))
    failed = [
        name for name, argv, slow in checks if not (slow and args.quick) and not run(name, argv)
    ]
    if failed:
        print(f"GATE FAILED: {', '.join(failed)}")
        return 1
    print("gate passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
