"""Run the loader in stock Godot 3.0.6 against test mods, and check what it did.

Each case copies tests/godot_fixture to a temporary folder, writes
override.cfg there by hand (autoload Cartouche = the loader copied into the
temporary state folder), copies the case's mods to <state>/mods/, writes
plan.json, runs Godot with --path <tmp> and CARTOUCHE_STATE_DIR=<state>, then checks
last_run.json and loader.log. Godot opens a window; that is expected.

    uv run --no-project python tools/fixture.py --godot PATH [case...]

No case names: every default case (not hash-speed, which is throwaway), then
the end-to-end cases (e2e-*, hash-parity), which drive everything through the
`cartouche` binary (target/debug/cartouche.exe, or CARTOUCHE_BIN; build it first). They run
no other project's code (Cartouche stands alone).
Exit 1 on any failure. A failed case keeps its temporary folder for a look.
Only our own test mods load here (AGENTS.md).
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import pathlib
import re
import shutil
import stat
import subprocess
import sys
import tempfile
import time
from dataclasses import dataclass, field
from typing import Callable

REPO = pathlib.Path(__file__).resolve().parents[1]
CARTOUCHE = pathlib.Path(os.environ.get("CARTOUCHE_BIN") or REPO / "target" / "debug" / "cartouche.exe")
FIXTURE_PROJECT = REPO / "tests" / "godot_fixture"
FIXTURE_MODS = REPO / "tests" / "fixture_mods"
LOADER = REPO / "loader" / "loader.gd"
# The loader's own version line, so the cases follow a version bump.
LOADER_VERSION = re.search(r'^const LOADER_VERSION = "([^"]+)"', LOADER.read_text(encoding="utf-8"), re.M).group(1)
# A large text file of our own to hash (hash-speed).
SAMPLE = REPO / "loader" / "loader.gd"
TIMEOUT_S = 60

# In a plan dict, string values may hold {state} (the state folder, `/`
# separators); a mod entry's "hash" may be HASH, filled with §9's mod hash;
# a value equal to FINGERPRINT is replaced by the Godot exe's fingerprint (§5).
HASH = "{hash}"
FINGERPRINT = "{fingerprint}"
ZERO_HASH = "sha256:" + "0" * 64


@dataclass
class Result:
    last_run: dict | None
    log: str
    stdout: str
    returncode: int | None = None  # None: killed by the timeout
    seconds: float = 0.0
    state: pathlib.Path | None = None
    fingerprint: dict | None = None  # what the runner computed with os.stat
    tmp: pathlib.Path | None = None  # the case's temporary folder


@dataclass
class Case:
    name: str
    mods: list[str]
    plan: dict | None | str  # dict: JSON (placeholders above); None: no file; str: raw text
    env: dict = field(default_factory=dict)
    expect: dict[str, str] = field(default_factory=dict)  # mod id -> outcome prefix
    expect_log: list[str] = field(default_factory=list)  # substrings of loader.log
    expect_mod_count: int | None = None  # entries in last_run.json["mods"]
    # Extra files: path relative to the state folder -> source file.
    extra_files: dict[str, pathlib.Path] = field(default_factory=dict)
    # More checks: return a list of failure messages.
    check: Callable[[Result], list[str]] | None = None
    default: bool = True  # run when no case is named
    # last_run.json["plan_matched"] must equal this (None: not checked).
    expect_plan_matched: bool | None = True
    # Change the filled-in plan dict before it is written.
    tweak_plan: Callable[[dict], None] | None = None
    # Run after plan.json is written: setup(state, tmp).
    setup: Callable[[pathlib.Path, pathlib.Path], None] | None = None
    # The state folder, relative to the case's temporary folder.
    state_subdir: str = "state"
    # Appended to the fixture's override.cfg after the [autoload] section.
    override_extra: str = ""


def _is_link(path: pathlib.Path) -> bool:
    """A symlink or a junction (any reparse point), not followed."""
    attributes = getattr(os.lstat(path), "st_file_attributes", 0)
    return path.is_symlink() or bool(attributes & stat.FILE_ATTRIBUTE_REPARSE_POINT)


def mod_hash(mod_dir: pathlib.Path) -> str:
    """Spec §9: sorted relative paths, path NUL hex(sha256(bytes)) LF, hashed.

    Refuses (ValueError) a mod folder holding a link, as the manager does."""
    rows = []
    pending = [mod_dir]
    while pending:
        folder = pending.pop()
        for path in folder.iterdir():
            if _is_link(path):
                raise ValueError(f"link in mod folder: {path}")
            if path.is_dir():
                pending.append(path)
            elif path.is_file():
                rel = path.relative_to(mod_dir).as_posix()
                rows.append((rel.encode("utf-8"), hashlib.sha256(path.read_bytes()).hexdigest()))
    rows.sort()
    text = b"".join(rel + b"\0" + digest.encode("ascii") + b"\n" for rel, digest in rows)
    return "sha256:" + hashlib.sha256(text).hexdigest()


def _stamp(path: pathlib.Path) -> dict:
    """§5: whole-second mtime and size; -1 for a missing file."""
    try:
        st = os.stat(path)
    except FileNotFoundError:
        return {"name": path.name, "size": -1, "mtime": -1}
    return {"name": path.name, "size": st.st_size, "mtime": int(st.st_mtime)}


def fingerprint(exe: str) -> dict:
    path = pathlib.Path(exe)
    return {"exe": _stamp(path), "pck": _stamp(path.with_suffix(".pck"))}


def plan_for(mods: list[str], **mod_fields) -> dict:
    """A format-1 plan starting `mods`; mod_fields (e.g. forced=True) apply to all."""
    return {
        "format": 1,
        "made_by": "tools/fixture.py",
        "fingerprint": FINGERPRINT,
        "wonderdraft_version": None,
        "mods": [
            {
                "id": mod,
                "version": "0.1.0",
                "entry": "{state}/mods/" + mod + "/main.gd",
                "hash": HASH,
                "forced": False,
                **mod_fields,
            }
            for mod in mods
        ],
    }


def _fill(value, state: str, mods_dir: pathlib.Path, stamps: dict):
    if isinstance(value, dict):
        out = {k: _fill(v, state, mods_dir, stamps) for k, v in value.items()}
        if out.get("hash") == HASH and "id" in out:
            out["hash"] = mod_hash(mods_dir / out["id"])
        return out
    if isinstance(value, list):
        return [_fill(v, state, mods_dir, stamps) for v in value]
    if value == FINGERPRINT:
        return json.loads(json.dumps(stamps))
    if isinstance(value, str) and value != HASH:
        return value.replace("{state}", state)
    return value


def run_case(godot: str, case: Case) -> Result:
    tmp = pathlib.Path(tempfile.mkdtemp(prefix=f"cartouche-{case.name}-"))
    project = tmp / "project"
    state = tmp / case.state_subdir
    stamps = fingerprint(godot)
    shutil.copytree(FIXTURE_PROJECT, project)
    (state / "loader").mkdir(parents=True)
    (state / "mods").mkdir()
    loader_copy = state / "loader" / "loader.gd"
    if LOADER.exists():  # missing only for the RED run before the loader exists
        shutil.copy2(LOADER, loader_copy)
    (project / "override.cfg").write_text(
        "; written by cartouche (tools/fixture.py, test only)\n\n"
        "[autoload]\n\n"
        f'Cartouche="*{loader_copy.as_posix()}"\n' + case.override_extra,
        encoding="utf-8",
    )
    for mod in case.mods:
        shutil.copytree(FIXTURE_MODS / mod, state / "mods" / mod)
    for rel, source in case.extra_files.items():
        shutil.copy2(source, state / rel)
    if isinstance(case.plan, dict):
        plan = _fill(case.plan, state.as_posix(), state / "mods", stamps)
        if case.tweak_plan is not None:
            case.tweak_plan(plan)
        (state / "plan.json").write_text(json.dumps(plan, indent=2), encoding="utf-8")
    elif isinstance(case.plan, str):
        (state / "plan.json").write_text(case.plan, encoding="utf-8")
    if case.setup is not None:
        case.setup(state, tmp)

    env = {
        key: value.replace("{state}", state.as_posix()).replace("{tmp}", tmp.as_posix())
        for key, value in case.env.items()
    }
    return run_godot(godot, project, state, env, stamps, tmp)


def run_godot(
    godot: str,
    project: pathlib.Path,
    state: pathlib.Path,
    env_extra: dict,
    stamps: dict,
    tmp: pathlib.Path,
) -> Result:
    """Run Godot on `project` with CARTOUCHE_STATE_DIR=<state> until it quits by
    itself (or TIMEOUT_S), then read last_run.json and loader.log."""
    env = dict(os.environ)
    env["CARTOUCHE_STATE_DIR"] = str(state)
    env.update(env_extra)
    start = time.monotonic()
    try:
        proc = subprocess.run(
            [godot, "--path", str(project)],
            env=env,
            capture_output=True,
            timeout=TIMEOUT_S,
        )
        returncode: int | None = proc.returncode
        stdout = proc.stdout.decode("utf-8", "replace") + proc.stderr.decode("utf-8", "replace")
    except subprocess.TimeoutExpired as exc:
        returncode = None
        stdout = (exc.stdout or b"").decode("utf-8", "replace") + (exc.stderr or b"").decode(
            "utf-8", "replace"
        )
    seconds = time.monotonic() - start
    last_run, log = read_outputs(state)
    return Result(last_run, log, stdout, returncode, seconds, state, stamps, tmp)


def read_outputs(state: pathlib.Path) -> tuple[dict | None, str]:
    """last_run.json (parsed; {"unparseable": text} if not JSON) and loader.log."""
    last_run = None
    last_run_path = state / "last_run.json"
    if last_run_path.exists():
        try:
            last_run = json.loads(last_run_path.read_text(encoding="utf-8"))
        except ValueError:
            last_run = {"unparseable": last_run_path.read_text(encoding="utf-8")}
    log_path = state / "loader.log"
    log = log_path.read_text(encoding="utf-8") if log_path.exists() else ""
    return last_run, log


def failures(case: Case, result: Result) -> list[str]:
    found = []
    if result.returncode is None:
        found.append(f"Godot did not exit by itself within {TIMEOUT_S} s")
    elif result.returncode != 0:
        found.append(f"Godot exit code {result.returncode}")
    last_run = result.last_run
    if last_run is None:
        found.append("no last_run.json")
        outcomes: dict[str, str] = {}
    else:
        if last_run.get("format") != 1:
            found.append(f"last_run.json format is {last_run.get('format')!r}, not 1")
        outcomes = {m.get("id"): m.get("outcome", "") for m in last_run.get("mods", [])}
        if case.expect_mod_count is not None and len(last_run.get("mods", [])) != case.expect_mod_count:
            found.append(
                f"last_run.json has {len(last_run.get('mods', []))} mods, "
                f"expected {case.expect_mod_count}"
            )
        if case.expect_plan_matched is not None and last_run.get("plan_matched") != case.expect_plan_matched:
            found.append(
                f"last_run.json plan_matched is {last_run.get('plan_matched')!r}, "
                f"expected {case.expect_plan_matched!r}"
            )
    # §6: every mod line has 7 tab-separated fields and ends "unreviewed".
    for line in result.log.splitlines():
        fields = line.split("\t")
        if len(fields) > 1 and fields[1] == "mod" and (len(fields) != 7 or fields[6] != "unreviewed"):
            found.append(f"loader.log mod line not in §6 format: {line!r}")
    for mod, prefix in case.expect.items():
        if mod not in outcomes:
            found.append(f"{mod}: no outcome in last_run.json")
        elif not outcomes[mod].startswith(prefix):
            found.append(f"{mod}: outcome {outcomes[mod]!r}, expected {prefix!r}...")
    for text in case.expect_log:
        if text not in result.log:
            found.append(f"loader.log lacks {text!r}")
    if case.check is not None:
        found.extend(case.check(result))
    return found


PANEL_CONTROLS = [
    "Label", "Label", "HSeparator", "Button", "CheckButton",
    "HSlider", "OptionButton", "LineEdit", "Control",
]


def _read_json(path: pathlib.Path):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as exc:
        return {"unreadable": str(exc)}


def _check_mod_panel(result: Result) -> list[str]:
    """Every helper made its control; one panel per id; the API is reachable
    both as `Cartouche` and as info["cartouche"]; the dock and menu work."""
    found = []
    report = _read_json(result.state / "data" / "panel" / "panel.json")
    if report.get("controls") != PANEL_CONTROLS:
        found.append(f"panel.json controls {report.get('controls')!r}, expected {PANEL_CONTROLS!r}")
    if report.get("same_panel") is not True:
        found.append("CreateModTool with the same id did not return the same panel")
    if report.get("info_is_cartouche") is not True:
        found.append('info["cartouche"] is not the Cartouche autoload')
    if "fixture: mod panels work" not in result.stdout:
        found.append("the dock or the Mods menu did not show the panels")
    return found


def _big_icon() -> pathlib.Path:
    """A PNG-signed file one byte over the 256 KB icon cap, made once in the
    temp folder (too big to keep in the repository); copied into the mod
    before its hash is planned."""
    path = pathlib.Path(tempfile.gettempdir()) / "cartouche-fixture-big-icon.png"
    data = bytes([0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A])
    path.write_bytes(data + bytes(262144 + 1 - len(data)))
    return path


def _check_mod_icons(result: Result) -> list[str]:
    """mod.json's icon: on the panel (scaled to 20 px, aspect kept) and on
    the Mods menu line; a bad icon is one log line and no icon."""
    found = []
    report = _read_json(result.state / "data" / "iconed" / "icon.json")
    if report.get("panel_icon") != [20, 10]:
        found.append(f"iconed panel icon {report.get('panel_icon')!r}, expected [20, 10]")
    if "fixture: Mods menu shows mod icons" not in result.stdout:
        found.append("the Mods menu lines do not show the mod icons")
    bad = [line for line in result.log.splitlines()
           if "icon-bad" in line and "icon icon.png is not an image Godot can read" in line]
    if len(bad) != 1:
        found.append(f"expected one log line for icon-bad's icon, got {len(bad)}")
    big = [line for line in result.log.splitlines()
           if "icon-big" in line and "icon big.png is larger than 256 KB" in line]
    if len(big) != 1:
        found.append(f"expected one log line for icon-big's icon, got {len(big)}")
    return found


def _check_panel_bad_args(result: Result) -> list[str]:
    """Six bad calls: null each, one refusal line each; the good call works."""
    found = []
    report = _read_json(result.state / "data" / "panel-bad" / "bad.json")
    if report.get("nulls") != [True] * 6:
        found.append(f"bad calls returned null: {report.get('nulls')!r}")
    if report.get("good") is not True:
        found.append("the good CreateModTool call returned null")
    refusals = [line for line in result.log.splitlines() if "	panel	" in line and "refused" in line]
    if len(refusals) != 6:
        found.append(f"{len(refusals)} panel refusal line(s) in loader.log, expected 6")
    return found


def _write_panel_values(state: pathlib.Path, text: str, name: str = "cartouche-panel.json") -> None:
    folder = state / "data" / "panel"
    folder.mkdir(parents=True, exist_ok=True)
    (folder / name).write_text(text, encoding="utf-8")


SAVED_PANEL_VALUES = json.dumps({
    "format": 1,
    "values": {"settings": {
        "enabled": False, "size": 42, "mode": 2, "title": "saved", "gone": "kept",
    }},
})


def _panel_values_after(result: Result) -> tuple[dict, list[str]]:
    """The saved file after the driver changed two values, and problems."""
    found = []
    if "fixture: changed panel values" not in result.stdout:
        found.append("the driver did not change the panel's values")
    saved = _read_json(result.state / "data" / "panel" / "cartouche-panel.json")
    if saved.get("format") != 1 or not isinstance(saved.get("values"), dict):
        found.append(f"cartouche-panel.json after the run: {saved!r}")
        return {}, found
    return saved["values"].get("settings") or {}, found


def _check_panel_values(result: Result) -> list[str]:
    """Saved values are the controls' start values; changes are saved and the
    rest (even a key no control uses now) is kept."""
    report = _read_json(result.state / "data" / "panel" / "panel.json")
    start = report.get("start")
    expected_start = {"enabled": False, "size": 42, "mode": 2, "title": "saved", "get_size": 42}
    found = [] if start == expected_start else [f"start values {start!r}, expected {expected_start!r}"]
    values, problems = _panel_values_after(result)
    found += problems
    expected = {"enabled": True, "size": 7, "mode": 2, "title": "saved", "gone": "kept"}
    if values != expected:
        found.append(f"saved values {values!r}, expected {expected!r}")
    return found


def _check_panel_values_tmp_only(result: Result) -> list[str]:
    """Only the .tmp of a save cut off before its rename: its values are
    used, not lost, and the next save puts them in place."""
    found = _check_panel_values(result)
    if (result.state / "data" / "panel" / "cartouche-panel.json.tmp").exists():
        found.append("cartouche-panel.json.tmp is still there after a save")
    return found


def _check_panel_values_corrupt(result: Result) -> list[str]:
    """An unreadable file: the defaults, no failure, and a good file after."""
    report = _read_json(result.state / "data" / "panel" / "panel.json")
    start = report.get("start")
    expected_start = {"enabled": True, "size": 10, "mode": 1, "title": "hello", "get_size": None}
    found = [] if start == expected_start else [f"start values {start!r}, expected {expected_start!r}"]
    values, problems = _panel_values_after(result)
    found += problems
    if values.get("enabled") is not False or values.get("size") != 7:
        found.append(f"saved values {values!r}, expected enabled false and size 7")
    bad = result.state / "data" / "panel" / "cartouche-panel.json.bad"
    if not bad.is_file() or bad.read_text(encoding="utf-8") != "not json":
        found.append("the unreadable file was not kept as cartouche-panel.json.bad")
    return found


def _check_isolation(result: Result) -> list[str]:
    """good really ran, and both broken mods really hit their runtime error."""
    found = []
    if not (result.state / "data" / "good" / "ran.txt").exists():
        found.append("good: no ran.txt (its _ready did not run)")
    # Stock 3.0.6 prints "SCRIPT ERROR: <function>: Invalid call. ..." then
    # "   At: <path>:<line>" and ends that one function at the bad line (seen
    # 2026-11-30). Tie each error to its own mod's file.
    lines = result.stdout.splitlines()
    for function, mod in (("_ready", "ready-error"), ("_cartouche_init", "init-error")):
        where = f"mods/{mod}/main.gd"
        if not any(
            line.startswith(f"SCRIPT ERROR: {function}: Invalid call")
            and i + 1 < len(lines)
            and where in lines[i + 1].replace("\\", "/")
            for i, line in enumerate(lines)
        ):
            found.append(f"{mod}: Godot printed no runtime error in {function} at {where}")
        if f"{mod}: after the error" in result.stdout:
            found.append(f"{mod}: {function} went on past its error")
    if "not-a-node: should never be called" in result.stdout:
        found.append("not-a-node: its _cartouche_init was called")
    return found


def _no_ran(*mods: str) -> Callable[[Result], list[str]]:
    """No data/<mod>/ran.txt: good's script did not run under these ids."""

    def check(result: Result) -> list[str]:
        return [
            f"{mod}: ran.txt exists, so it started"
            for mod in mods
            if (result.state / "data" / mod / "ran.txt").exists()
        ]

    return check


def _ran(mod: str) -> Callable[[Result], list[str]]:
    def check(result: Result) -> list[str]:
        if (result.state / "data" / mod / "ran.txt").exists():
            return []
        return [f"{mod}: no ran.txt (its _ready did not run)"]

    return check


def _check_started_nothing(result: Result) -> list[str]:
    found = _no_ran("good")(result)
    if "\tmod\t" in result.log:
        found.append("loader.log has a mod line, but nothing should start")
    return found


def _check_fingerprint_match(result: Result) -> list[str]:
    """Godot's get_len/get_modified_time agree with os.stat (spec §5)."""
    found = _ran("good")(result)
    godot = (result.last_run or {}).get("fingerprint")
    print(f"    runner fingerprint: {json.dumps(result.fingerprint)}")
    print(f"    loader fingerprint: {json.dumps(godot)}")
    if godot != result.fingerprint:
        found.append("loader's fingerprint differs from os.stat's")
    if (result.last_run or {}).get("version_setting", "missing") is not None:
        found.append(f"version_setting is {(result.last_run or {}).get('version_setting')!r}, expected null")
    return found


def _check_init(result: Result) -> list[str]:
    path = result.state / "data" / "init" / "info.json"
    if not path.exists():
        return ["init: no info.json"]
    data = json.loads(path.read_text(encoding="utf-8"))
    print(f"    init info.json: {json.dumps(data)}")
    expected = {
        "id": "init",
        "version": "0.1.0",
        "mod_dir": (result.state / "mods" / "init").as_posix(),
        "data_dir": (result.state / "data" / "init").as_posix(),
        "wonderdraft_version": "1.1.8.2",
    }
    found = []
    info = dict(data.get("info") or {})
    # The loader itself (its panel API), written by to_json as "[Node:<id>]".
    cartouche = info.pop("cartouche", None)
    if not (isinstance(cartouche, str) and cartouche.startswith("[Node:")):
        found.append(f"init: info['cartouche'] is {cartouche!r}, expected the loader node")
    if info != expected:
        found.append(f"init: info {data.get('info')!r}, expected {expected!r}")
    if data.get("path") != "/root/Cartouche/init":
        found.append(f"init: node path {data.get('path')!r}, expected '/root/Cartouche/init'")
    return found


def _check_version_setting(result: Result) -> list[str]:
    got = (result.last_run or {}).get("version_setting")
    expected = {"key": "application/config/version", "value": "9.9.9-fixture"}
    found = _ran("good")(result)
    if got != expected:
        found.append(f"version_setting is {got!r}, expected {expected!r}")
    return found


def _stale_exe(plan: dict) -> None:
    plan["fingerprint"]["exe"]["size"] += 1


def _escaping_entry(plan: dict) -> None:
    for mod in plan["mods"]:
        if mod["id"] == "escaping-entry":
            mod["entry"] = mod["entry"].replace("escaping-entry/main.gd", "escaping-entry/../good/main.gd")


def _backslash_entry(plan: dict) -> None:
    plan["mods"][0]["entry"] = plan["mods"][0]["entry"].replace("/good/main.gd", "/good\\main.gd")


def _swap_drive_case(plan: dict) -> None:
    entry = plan["mods"][0]["entry"]
    assert entry[1] == ":", entry
    plan["mods"][0]["entry"] = entry[0].swapcase() + entry[1:]


def _block_data_dir(state: pathlib.Path, tmp: pathlib.Path) -> None:
    """A plain file where the loader would create data/good/."""
    (state / "data").mkdir()
    (state / "data" / "good").write_text("not a folder\n", encoding="utf-8")


def _zero_hash(plan: dict) -> None:
    for mod in plan["mods"]:
        mod["hash"] = ZERO_HASH


def _junction(link: pathlib.Path, target: pathlib.Path) -> None:
    """mklink /J: a directory junction, no admin rights needed."""
    subprocess.run(["cmd", "/c", "mklink", "/J", str(link), str(target)], check=True, capture_output=True)


def _make_linked(state: pathlib.Path, tmp: pathlib.Path) -> None:
    target = tmp / "elsewhere"
    target.mkdir()
    (target / "outside.txt").write_text("outside the mod folder\n", encoding="utf-8")
    _junction(state / "mods" / "linked" / "shared", target)


def _make_loop(state: pathlib.Path, tmp: pathlib.Path) -> None:
    mod_dir = state / "mods" / "linked"
    _junction(mod_dir / "loop", mod_dir)


def _check_hash_speed(result: Result) -> list[str]:
    path = result.state / "mods" / "hash-speed" / "result.json"
    if not path.exists():
        return ["hash-speed: no result.json"]
    data = json.loads(path.read_text(encoding="utf-8"))
    print(f"    hash-speed result: {json.dumps(data)}")
    expected = hashlib.sha256(SAMPLE.read_bytes()).hexdigest()
    found = []
    if data.get("digest") != expected:
        found.append(f"hash-speed: pure digest {data.get('digest')} != Python {expected}")
    if data.get("has_get_sha256") and data.get("native_digest") != expected:
        found.append(f"hash-speed: get_sha256 {data.get('native_digest')} != Python {expected}")
    return found


ISOLATION_MODS = ["ready-error", "init-error", "parse-error", "not-a-node", "good"]

CASES: dict[str, Case] = {
    case.name: case
    for case in [
        Case(
            name="isolation",
            mods=ISOLATION_MODS,
            plan=plan_for(ISOLATION_MODS),
            # ready-error and init-error show "started": the error ends only the
            # mod's own function and the loader carries on (spec §6, spike).
            expect={
                "ready-error": "started",
                "init-error": "started",
                "good": "started",
                "parse-error": "skipped: script failed to load",
                "not-a-node": "skipped: not a Node",
            },
            expect_log=[f"\tinfo\tloader {LOADER_VERSION}", "\tmod\tgood\t0.1.0\tsha256:"],
            expect_mod_count=5,
            check=_check_isolation,
        ),
        Case(
            name="fingerprint-match",
            mods=["good"],
            plan=plan_for(["good"]),
            expect={"good": "started"},
            check=_check_fingerprint_match,
        ),
        Case(
            name="fingerprint-stale",
            mods=["good"],
            plan=plan_for(["good"]),
            tweak_plan=_stale_exe,
            expect_log=["\tinfo\tplan is for another Wonderdraft install or version; starting no mods"],
            expect_mod_count=0,
            expect_plan_matched=False,
            check=_check_started_nothing,
        ),
        Case(
            name="no-plan",
            mods=["good"],
            plan=None,
            expect_log=["\tinfo\tno plan.json; starting nothing"],
            expect_mod_count=0,
            expect_plan_matched=False,
            check=_check_started_nothing,
        ),
        Case(
            name="bad-plan",
            mods=["good"],
            plan='{"format":1,"mods":[',
            expect_log=["\tinfo\tplan.json is not a JSON object"],
            expect_mod_count=0,
            expect_plan_matched=False,
            check=_check_started_nothing,
        ),
        Case(
            name="init",
            mods=["init"],
            plan={**plan_for(["init"]), "wonderdraft_version": "1.1.8.2"},
            expect={"init": "started"},
            check=_check_init,
        ),
        Case(
            name="missing-entry",
            mods=["missing-entry", "good"],
            plan=plan_for(["missing-entry", "good"]),
            expect={"missing-entry": "skipped: entry not found", "good": "started"},
            check=_ran("good"),
        ),
        Case(
            name="escaping-entry",
            mods=["escaping-entry", "good"],
            plan=plan_for(["escaping-entry", "good"]),
            tweak_plan=_escaping_entry,
            expect={"escaping-entry": "skipped: entry outside mod folder", "good": "started"},
            # good's script under the id escaping-entry would write here.
            check=lambda r: _ran("good")(r) + _no_ran("escaping-entry")(r),
        ),
        Case(
            name="entry-backslash",
            mods=["good"],
            plan=plan_for(["good"]),
            tweak_plan=_backslash_entry,
            expect={"good": "skipped: entry outside mod folder"},
            check=_no_ran("good"),
        ),
        Case(
            # c: vs C: must not skip the mod (Windows compares without case).
            name="entry-drive-case",
            mods=["good"],
            plan=plan_for(["good"]),
            tweak_plan=_swap_drive_case,
            expect={"good": "started"},
            check=_ran("good"),
        ),
        Case(
            name="data-dir-blocked",
            mods=["good"],
            plan=plan_for(["good"]),
            setup=_block_data_dir,
            expect={"good": "skipped: cannot create data folder"},
            check=lambda r: [] if (r.state / "data" / "good").is_file() else ["data/good is no longer a file"],
        ),
        Case(
            name="hash-mismatch",
            mods=["good"],
            plan=plan_for(["good"]),
            tweak_plan=_zero_hash,
            expect={"good": "skipped: changed since plan"},
            check=_no_ran("good"),
        ),
        Case(
            name="linked",
            mods=["linked"],
            plan=plan_for(["linked"]),
            setup=_make_linked,
            # Godot 3.0's Directory lists a junction as a plain folder (seen
            # 2026-11-30), so the loader can't say "link in mod folder". It
            # hashes through the link, and the extra file changes the hash.
            # (A link to an empty folder would not; the manager refuses links.)
            expect={"linked": "skipped: changed since plan"},
            check=lambda r: ["linked: started"] if "linked: should never" in r.stdout else [],
        ),
        Case(
            # A junction back to the mod folder: listing must stop, not hang.
            name="linked-loop",
            mods=["linked"],
            plan=plan_for(["linked"]),
            setup=_make_loop,
            expect={"linked": "skipped: cannot hash mod folder"},
            check=lambda r: ["linked: started"] if "linked: should never" in r.stdout else [],
        ),
        Case(
            name="forced",
            mods=["good"],
            plan=plan_for(["good"], forced=True),
            expect={"good": "forced"},
            expect_log=["\tmod\tgood\t0.1.0\tsha256:"],
            check=lambda r: _ran("good")(r)
            + ([] if "\tforced\tunreviewed" in r.log else ["loader.log lacks the 'forced' outcome"]),
        ),
        Case(
            name="state-dir-with-space",
            mods=["good"],
            plan=plan_for(["good"]),
            state_subdir="Zoë Smith/.cartouche",
            expect={"good": "started"},
            check=_ran("good"),
        ),
        Case(
            name="version-setting",
            mods=["good"],
            plan=plan_for(["good"]),
            override_extra='\n[application]\n\nconfig/version="9.9.9-fixture"\n',
            expect={"good": "started"},
            expect_log=["\tinfo\tversion source application/config/version = 9.9.9-fixture"],
            check=_check_version_setting,
        ),
        Case(
            name="version-host",
            mods=[],
            plan=None,
            expect_plan_matched=False,
            override_extra='global="*res://version_host.gd"\n',
            expect_log=["\tinfo\tversion source global.VERSION = 9.9.9-fixture"],
            check=lambda r: [] if (r.last_run or {}).get("version_setting") == {
                "key": "global.VERSION", "value": "9.9.9-fixture"
            } else ["host version not reported"],
        ),
        Case(
            name="manage-mods-menu",
            mods=[],
            plan=None,
            expect_plan_matched=False,
            env={"CARTOUCHE_FIXTURE_MENU": "1"},
            extra_files={"cartouche-manager.exe": CARTOUCHE},
            state_subdir="profile with spaces/state",
            expect_log=["\tinfo\tstarted Cartouche manager"],
            check=lambda r: [] if "fixture: menu survived editor rebuild and showed launch feedback"
            in r.stdout else ["in-editor mod manager entry did not work"],
        ),
        Case(
            name="dock-reload",
            mods=[],
            plan=None,
            expect_plan_matched=False,
            env={"CARTOUCHE_FIXTURE_DOCK": "1"},
            check=lambda r: [] if "fixture: dock survived reload" in r.stdout
            else ["the dock did not survive an editor reload"],
        ),
        Case(
            name="mod-panel",
            mods=["panel", "panel-other"],
            plan=plan_for(["panel", "panel-other"]),
            env={"CARTOUCHE_FIXTURE_DOCK": "panel"},
            expect={"panel": "started", "panel-other": "started"},
            check=_check_mod_panel,
        ),
        Case(
            name="mod-panel-bad-args",
            mods=["panel-bad"],
            plan=plan_for(["panel-bad"]),
            expect={"panel-bad": "started"},
            check=_check_panel_bad_args,
        ),
        Case(
            name="panel-values",
            mods=["panel"],
            plan=plan_for(["panel"]),
            env={"CARTOUCHE_FIXTURE_PANEL_VALUES": "1"},
            expect={"panel": "started"},
            setup=lambda state, tmp: _write_panel_values(state, SAVED_PANEL_VALUES),
            check=_check_panel_values,
        ),
        Case(
            name="panel-values-tmp-only",
            mods=["panel"],
            plan=plan_for(["panel"]),
            env={"CARTOUCHE_FIXTURE_PANEL_VALUES": "1"},
            expect={"panel": "started"},
            setup=lambda state, tmp: _write_panel_values(
                state, SAVED_PANEL_VALUES, "cartouche-panel.json.tmp"
            ),
            check=_check_panel_values_tmp_only,
        ),
        Case(
            name="panel-values-corrupt",
            mods=["panel"],
            plan=plan_for(["panel"]),
            env={"CARTOUCHE_FIXTURE_PANEL_VALUES": "1"},
            expect={"panel": "started"},
            setup=lambda state, tmp: _write_panel_values(state, "not json"),
            check=_check_panel_values_corrupt,
        ),
        Case(
            name="mod-icons",
            mods=["iconed", "icon-bad", "icon-big"],
            plan=plan_for(["iconed", "icon-bad", "icon-big"]),
            env={"CARTOUCHE_FIXTURE_MENU": "icons"},
            extra_files={"cartouche-manager.exe": CARTOUCHE, "mods/icon-big/big.png": _big_icon()},
            expect={"iconed": "started", "icon-bad": "started", "icon-big": "started"},
            check=_check_mod_icons,
        ),
        Case(
            name="mods-menu-status",
            mods=["good"],
            plan=plan_for(["good"]),
            env={"CARTOUCHE_FIXTURE_MENU": "status"},
            extra_files={"cartouche-manager.exe": CARTOUCHE},
            expect={"good": "started"},
            check=lambda r: [] if "fixture: Mods menu shows the mod's status" in r.stdout
            else ["the Mods menu has no status line for the started mod"],
        ),
        Case(
            # After a Wonderdraft update the plan no longer matches: the
            # menu says why nothing loaded and what to do.
            name="mods-menu-paused",
            mods=["good"],
            plan=plan_for(["good"]),
            tweak_plan=_stale_exe,
            env={"CARTOUCHE_FIXTURE_MENU": "paused"},
            extra_files={"cartouche-manager.exe": CARTOUCHE},
            expect_mod_count=0,
            expect_plan_matched=False,
            check=lambda r: [] if "fixture: Mods menu says mods are paused" in r.stdout
            else ["the Mods menu does not say the mods are paused"],
        ),
        Case(
            name="mods-menu-fallback",
            mods=[],
            plan=None,
            expect_plan_matched=False,
            env={"CARTOUCHE_FIXTURE_MENU": "fallback"},
            extra_files={"cartouche-manager.exe": CARTOUCHE},
            expect_log=["\tinfo\tstarted Cartouche manager"],
            check=lambda r: [] if "fixture: menu survived editor rebuild and showed launch feedback"
            in r.stdout else ["the fallback items after Exit did not work"],
        ),
        Case(
            name="restart-guard",
            mods=[],
            plan=None,
            expect_plan_matched=False,
            env={"CARTOUCHE_FIXTURE_RESTART": "1"},
            override_extra='global="*res://version_host.gd"\n',
            check=lambda r: [] if "fixture: restart no-map True modified False saved True absent False"
            in r.stdout else ["restart guard: null is_modified (no map) allows restart; true or a missing property must not"],
        ),
        Case(
            name="startup-declined-no-data",
            mods=["good", "startup-declined"],
            plan=plan_for(["good", "startup-declined"]),
            expect={"good": "started", "startup-declined": "failed: startup declined"},
            check=lambda r: (
                ["a declined mod left a data folder"]
                if (r.state / "data" / "startup-declined").exists()
                else []
            ) + ([] if (r.state / "data" / "good").is_dir() else ["the started mod has no data folder"]),
        ),
        Case(
            name="bundled-wonderdraft",
            mods=["good"],
            plan=plan_for(["good"]),
            extra_files={"mods/good/WonDerDraft.PCK": FIXTURE_MODS / "good" / "mod.json"},
            expect={"good": "skipped: cannot hash mod folder"},
            expect_log=["\tgood\t"],
            check=_no_ran("good"),
        ),
        Case(
            name="development-profile",
            mods=["good", "startup-declined"],
            plan=plan_for(["good", "startup-declined"]),
            env={"CARTOUCHE_DEV_STATE_DIR": "{state}", "CARTOUCHE_STATE_DIR": "{tmp}/normal"},
            expect={"good": "started", "startup-declined": "failed: startup declined"},
            check=lambda r: _ran("good")(r) + (
                ["normal profile was changed"] if (r.tmp / "normal").exists() else []
            ),
        ),
        # Throwaway (Task 1, step 6): not run by default or by the gate.
        Case(
            name="hash-speed",
            mods=["hash-speed"],
            plan=plan_for(["hash-speed"]),
            extra_files={"mods/hash-speed/sample.txt": SAMPLE},
            expect={"hash-speed": "started"},
            check=_check_hash_speed,
            default=False,
        ),
    ]
}


# --- End-to-end cases: everything through `cartouche` (Task 6) -------------------
#
# The runner itself only copies the fixture project and our test mods into
# place (a mod is "installed" by dropping its folder into <state>/mods/), edits
# settings.json or mod.json where a case says so, and runs Godot. Every
# install, setting and plan goes through the cartouche binary.

VERSION = "1.1.8.2"
CARTOUCHE_TIMEOUT_S = 60


class E2EFailed(Exception):
    """A step of an end-to-end case failed; the message says which."""


class E2ESkipped(Exception):
    """An end-to-end case cannot run here; the message says why."""


def cartouche(state: pathlib.Path, *args: str, expect: int = 0) -> subprocess.CompletedProcess:
    """Run `cartouche --state-dir <state> args...`; fail unless it exits `expect`."""
    if not CARTOUCHE.is_file():
        raise E2EFailed(f"no cartouche binary at {CARTOUCHE} (cargo build -p cartouche-cli)")
    argv = [str(CARTOUCHE), "--state-dir", str(state), *args]
    proc = subprocess.run(argv, capture_output=True, timeout=CARTOUCHE_TIMEOUT_S)
    proc.stdout = proc.stdout.decode("utf-8", "replace")
    proc.stderr = proc.stderr.decode("utf-8", "replace")
    if proc.returncode != expect:
        raise E2EFailed(
            f"cartouche {' '.join(args)}: exit {proc.returncode}, expected {expect}\n"
            f"      stdout: {proc.stdout.strip()}\n      stderr: {proc.stderr.strip()}"
        )
    return proc


def _e2e_install(godot: str, tmp: pathlib.Path, mods: list[str]) -> tuple[pathlib.Path, pathlib.Path]:
    """Fixture project in <tmp>/project, `cartouche install` into it (fingerprint
    from the Godot exe), our test mods copied to <state>/mods/."""
    project = tmp / "project"
    state = tmp / "state"
    shutil.copytree(FIXTURE_PROJECT, project)
    out = cartouche(state, "--exe", godot, "install", str(project)).stdout
    if "override.cfg: written" not in out:
        raise E2EFailed(f"cartouche install did not say 'override.cfg: written':\n{out}")
    for mod in mods:
        shutil.copytree(FIXTURE_MODS / mod, state / "mods" / mod)
    return project, state


def _status_has(state: pathlib.Path, project: pathlib.Path, *lines: str) -> list[str]:
    """`cartouche status` prints each of `lines` as a whole line (stripped)."""
    out = cartouche(state, "status", str(project)).stdout
    have = {line.strip() for line in out.splitlines()}
    missing = [line for line in lines if line not in have]
    if missing:
        return [f"cartouche status lacks {line!r}" for line in missing] + [
            "cartouche status said:\n" + "\n".join("      " + line for line in out.splitlines())
        ]
    return []


def _godot_ok(result: Result, expect: dict[str, str], mod_count: int) -> list[str]:
    """Godot quit by itself, the plan matched, and the outcomes are as expected."""
    case = Case(name="e2e", mods=[], plan=None, expect=expect, expect_mod_count=mod_count)
    return failures(case, result)


def _detect_version(godot: str, project: pathlib.Path, state: pathlib.Path, tmp: pathlib.Path) -> None:
    # Stand in for the autoload in a stock Godot project.
    with (project / "project.godot").open("a", encoding="utf-8") as config:
        config.write(f'\nconfig/version="{VERSION}"\n')
    result = run_godot(godot, project, state, {}, fingerprint(godot), tmp)
    detected = (result.last_run or {}).get("version_setting")
    if detected != {"key": "application/config/version", "value": VERSION}:
        raise E2EFailed(f"first launch did not report Wonderdraft {VERSION}: {detected!r}")
    cartouche(state, "plan")


def _e2e_good(godot: str, tmp: pathlib.Path) -> tuple[list[str], Result | None]:
    project, state = _e2e_install(godot, tmp, ["good"])
    _detect_version(godot, project, state, tmp)
    cartouche(state, "enable", "good")
    result = run_godot(godot, project, state, {}, fingerprint(godot), tmp)
    found = _godot_ok(result, {"good": "started"}, 1) + _ran("good")(result)
    # cartouche reads the last_run.json the real loader wrote (Godot's JSON
    # numbers against Rust's integer fields).
    found += _status_has(
        state,
        project,
        "target: Godot project",
        "override.cfg: ours",
        f"version: {VERSION}",
        "good  0.1.0  Planned",
        "plan matched: yes",
        "good: started",
    )
    return found, result


def _e2e_version_change(godot: str, tmp: pathlib.Path) -> tuple[list[str], Result | None]:
    project, state = _e2e_install(godot, tmp, ["good"])
    _detect_version(godot, project, state, tmp)
    cartouche(state, "enable", "good")
    first = run_godot(godot, project, state, {}, fingerprint(godot), tmp)
    found = _godot_ok(first, {"good": "started"}, 1) + _ran("good")(first)
    found += _status_has(state, project, "good: started")
    if found:
        return found, first
    (state / "data" / "good" / "ran.txt").unlink()
    # Simulate cached records from an older executable.
    settings_path = state / "settings.json"
    settings = json.loads(settings_path.read_text(encoding="utf-8"))
    for known in settings["versions"]:
        known["fingerprint"]["exe"]["size"] += 1
    settings_path.write_text(json.dumps(settings, indent=2), encoding="utf-8")
    last_path = state / "last_run.json"
    last = json.loads(last_path.read_text(encoding="utf-8"))
    last["fingerprint"]["exe"]["size"] += 1
    last_path.write_text(json.dumps(last), encoding="utf-8")
    cartouche(state, "plan")
    second = run_godot(godot, project, state, {}, fingerprint(godot), tmp)
    found = _godot_ok(second, {}, 0) + _no_ran("good")(second)
    if "\tmod\t" in second.log.split(f"\tinfo\tloader {LOADER_VERSION}")[-1]:
        found.append("loader.log has a mod line after the update, but nothing should start")
    found += _status_has(
        state,
        project,
        "plan matched: yes",
        "no mods started",
    )
    cartouche(state, "plan")
    third = run_godot(godot, project, state, {}, fingerprint(godot), tmp)
    found += _godot_ok(third, {"good": "started"}, 1) + _ran("good")(third)
    return found, second


def _e2e_forced(godot: str, tmp: pathlib.Path) -> tuple[list[str], Result | None]:
    project, state = _e2e_install(godot, tmp, ["good"])
    manifest_path = state / "mods" / "good" / "mod.json"
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    manifest["supported_wonderdraft"] = ["1.1.8.1"]
    manifest_path.write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    # No version name yet: force refuses (exit 1) and says why.
    refused = cartouche(state, "force", "good", expect=1)
    found = [] if "version" in refused.stderr else [f"force refusal does not name the version: {refused.stderr!r}"]
    _detect_version(godot, project, state, tmp)
    cartouche(state, "enable", "good")
    found += _status_has(state, project, f"good  0.1.0  Unsupported ({VERSION})")
    cartouche(state, "force", "good")
    result = run_godot(godot, project, state, {}, fingerprint(godot), tmp)
    found += _godot_ok(result, {"good": "forced"}, 1) + _ran("good")(result)
    found += _status_has(state, project, "good  0.1.0  Forced", "good: forced")
    return found, result


def _e2e_hash_parity(godot: str, tmp: pathlib.Path) -> tuple[list[str], Result | None]:
    project, state = _e2e_install(godot, tmp, ["good"])
    _detect_version(godot, project, state, tmp)
    cartouche(state, "enable", "good")
    result = run_godot(godot, project, state, {}, fingerprint(godot), tmp)
    found = _godot_ok(result, {"good": "started"}, 1)
    logged = re.findall(r"\tmod\tgood\t0\.1\.0\t(sha256:[0-9a-f]{64})\t", result.log)
    rust = cartouche(state, "hash", "good").stdout.strip()
    python = mod_hash(state / "mods" / "good")
    print(f"    loader {logged}, cartouche {rust}, python {python}")
    if len(logged) != 1:
        found.append(f"loader.log has {len(logged)} hashes for good, expected 1")
    elif logged[0] != rust:
        found.append(f"loader's hash {logged[0]} != cartouche hash {rust}")
    if rust != python:
        found.append(f"cartouche hash {rust} != Python's {python}")
    found += _status_has(state, project, "good: started")
    return found, result


# Another tool's own override.cfg (here one that starts a bridge script).
FOREIGN_OVERRIDE = (
    "; written by worldmap-mcp. Delete this file to remove the bridge.\n\n"
    '[autoload]\n\nWorldmapMcpBridge="*C:/bridge/worldmap_mcp_bridge.gd"\n'
)


def _e2e_foreign(godot: str, tmp: pathlib.Path) -> tuple[list[str], Result | None]:
    """Another tool's override.cfg is not ours: install and uninstall refuse
    and leave it byte for byte, and the state folder is not created."""
    project = tmp / "project"
    state = tmp / "state"
    shutil.copytree(FIXTURE_PROJECT, project)
    theirs = FOREIGN_OVERRIDE.encode("utf-8")
    (project / "override.cfg").write_bytes(theirs)
    found: list[str] = []
    said = cartouche(state, "--exe", godot, "install", str(project), expect=1).stderr
    if "didn't write" not in said:
        found.append(f"cartouche install refused without naming the file as not ours: {said}")
    cartouche(state, "uninstall", str(project), expect=1)
    if (project / "override.cfg").read_bytes() != theirs:
        found.append("the other tool's override.cfg changed")
    if state.exists():
        found.append("a refused install created the state folder")
    return found, None


def _e2e_example(godot: str, tmp: pathlib.Path) -> tuple[list[str], Result | None]:
    """mods/example-hello, as shipped, through cartouche; started twice with the
    same plan (the mod writes only to its data folder, so its hash is stable),
    then once with its panel's "greet" saved as off: no new line."""
    project, state = _e2e_install(godot, tmp, [])
    shutil.copytree(REPO / "mods" / "example-hello", state / "mods" / "example-hello")
    _detect_version(godot, project, state, tmp)
    cartouche(state, "enable", "example-hello")
    want = f"example-hello started on Wonderdraft {VERSION}"
    found: list[str] = []
    result = None
    for run in (1, 2):
        result = run_godot(godot, project, state, {}, fingerprint(godot), tmp)
        found += [f"run {run}: {m}" for m in _godot_ok(result, {"example-hello": "started"}, 1)]
        log = state / "data" / "example-hello" / "hello.log"
        lines = log.read_text(encoding="utf-8").splitlines() if log.is_file() else []
        if lines != [want] * run:
            found.append(f"run {run}: hello.log is {lines!r}, expected {run} x {want!r}")
        if found:
            break
    if not found:
        # Its panel's check button, saved as off: the next start writes nothing.
        values = state / "data" / "example-hello" / "cartouche-panel.json"
        values.write_text(json.dumps({"format": 1, "values": {"hello": {"greet": False}}}), encoding="utf-8")
        result = run_godot(godot, project, state, {}, fingerprint(godot), tmp)
        found += [f"run 3: {m}" for m in _godot_ok(result, {"example-hello": "started"}, 1)]
        log = state / "data" / "example-hello" / "hello.log"
        lines = log.read_text(encoding="utf-8").splitlines() if log.is_file() else []
        if lines != [want] * 2:
            found.append(f"run 3 (greet off): hello.log is {lines!r}, expected it unchanged")
    if (state / "mods" / "example-hello" / "hello.log").exists():
        found.append("hello.log was written into the mod folder")
    return found, result


E2E_CASES: dict[str, Callable[[str, pathlib.Path], tuple[list[str], Result | None]]] = {
    "e2e-good": _e2e_good,
    "e2e-version-change": _e2e_version_change,
    "e2e-forced": _e2e_forced,
    "hash-parity": _e2e_hash_parity,
    "e2e-foreign": _e2e_foreign,
    "example": _e2e_example,
}


def run_e2e(godot: str, name: str) -> tuple[list[str] | None, Result | None, pathlib.Path, str]:
    """(problems, or None if skipped; the last Godot result; temp folder; note)."""
    tmp = pathlib.Path(tempfile.mkdtemp(prefix=f"cartouche-{name}-"))
    try:
        found, result = E2E_CASES[name](godot, tmp)
        return found, result, tmp, ""
    except E2ESkipped as exc:
        return None, None, tmp, str(exc)
    except (E2EFailed, subprocess.TimeoutExpired, OSError, ValueError, KeyError) as exc:
        return [f"{type(exc).__name__}: {exc}"], None, tmp, ""


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--godot", required=True, help="path to a stock Godot 3.0.6 executable")
    parser.add_argument("--show", action="store_true", help="print Godot's output and loader.log")
    parser.add_argument("cases", nargs="*", help="case names (default: all default cases)")
    args = parser.parse_args(argv)
    # Godot's output and temp paths may hold characters the console can't show.
    sys.stdout.reconfigure(errors="replace")
    known = [*CASES, *E2E_CASES]
    unknown = [name for name in args.cases if name not in known]
    if unknown:
        print(f"unknown case(s): {', '.join(unknown)}; known: {', '.join(known)}")
        return 2
    names = args.cases or [
        *(name for name, case in CASES.items() if case.default),
        *E2E_CASES,
    ]
    failed = []
    skipped = []
    for name in names:
        note = ""
        if name in CASES:
            case = CASES[name]
            result: Result | None = run_case(args.godot, case)
            problems: list[str] | None = failures(case, result)
            tmp = result.tmp
        else:
            problems, result, tmp, note = run_e2e(args.godot, name)
        if problems is None:
            print(f"--- {name}: skipped ({note})")
            skipped.append(name)
            shutil.rmtree(tmp, ignore_errors=True)
            continue
        status = "ok" if not problems else "FAILED"
        timing = f"{result.seconds:.1f} s, exit {result.returncode}" if result else "no Godot run"
        print(f"--- {name}: {status} ({timing})")
        if result is not None and result.last_run is not None:
            for mod in result.last_run.get("mods", []):
                print(f"    {mod.get('id')}: {mod.get('outcome')} {mod.get('detail', '')}".rstrip())
        for problem in problems:
            print(f"    {problem}")
        if problems:
            failed.append(name)
            print(f"    kept: {tmp}")
        if result is not None and (problems or args.show):
            print("    Godot output:")
            for line in result.stdout.splitlines():
                print(f"      {line}")
            print("    loader.log:")
            for line in result.log.splitlines():
                print(f"      {line}")
        if not problems:
            shutil.rmtree(tmp, ignore_errors=True)
    if failed:
        print(f"FIXTURE FAILED: {', '.join(failed)}")
        return 1
    ran = len(names) - len(skipped)
    tail = f", {len(skipped)} skipped ({', '.join(skipped)})" if skipped else ""
    print(f"fixture: {ran} case(s) passed{tail}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
