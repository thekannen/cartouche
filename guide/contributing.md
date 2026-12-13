# Contributing

How to build Cartouche, where its parts live, and how to run its tests.

Read [AGENTS.md](../AGENTS.md) first: it has the rules every change follows.
In short, never commit Wonderdraft's files, art or anyone's maps; build
nothing that extracts its art; keep the loader to Godot 3.0 GDScript; and
mark claims as verified (and how) or untested.

## What you need

Windows, macOS or Linux, with:

- [Rust](https://www.rust-lang.org/tools/install) (stable, with `cargo`).
- [Node.js](https://nodejs.org/) and npm, for the manager's window.
- On Linux, WebKitGTK 4.1 for the window (`libwebkit2gtk-4.1-dev` on
  Ubuntu; the release workflow's `linux-deb` job lists every package).
- Python 3.12 (what the release workflow uses), for the tools and the gate.
- Optionally, a stock **Godot 3.0.6** executable, kept outside the
  repository, for the loader's fixture tests.

## Build

```
cargo build -p cartouche-cli
cd manager\ui
npm install
cd ..\src-tauri
..\ui\node_modules\.bin\tauri build --config tauri.sidecar.conf.json
```

The first line builds the command-line tool, `target\debug\cartouche.exe`.
The rest build the manager (Tauri) with a release `cartouche.exe` beside it
as its helper. Both end up in `target\release\`. Run the Tauri command from
`manager\src-tauri`, since Tauri looks for its config below the current
folder. Use `tauri dev` the same way while you work on the window.

The commands are shown for Windows. On macOS and Linux use `/` in paths;
the programs have no `.exe`. On macOS the Tauri command also makes
`Cartouche.app`, signed for your own Mac only;
`python3 tools/package_macos.py` makes the universal, signed release zip.
On Linux it also makes the `.deb`.

> **Note:** On Windows, the manager runs the `cartouche.exe` beside it with
> administrator rights to write `override.cfg`. Keep your build folder
> private, so nothing else can replace that file.

## Layout

| Path | What it is |
| --- | --- |
| `crates/cartouche-core` | The shared library: manifests, plans, hashing, install and uninstall, packages, the community list. Most logic and most tests live here. |
| `crates/cartouche-cli` | `cartouche.exe`: the command line, and the helper the manager runs with administrator rights. |
| `manager/src-tauri` | The manager's Rust side: the commands the window calls. |
| `manager/ui` | The manager's window (TypeScript, Vite). |
| `loader/loader.gd` | The loader that runs inside Wonderdraft: one Godot 3.0 script. |
| `mods/example-hello` | The example mod. |
| `tests/godot_fixture`, `tests/fixture_mods` | A stand-in Godot project and test mods for the fixture. |
| `tools/` | The gate, the fixture runner, the GDScript 3.0 checker, release checks and the guide builder. |
| `guide/` | This guide. `llms.txt` and `llms-full.txt` are built from it. |

## The gate

```
python tools/gate.py
python tools/gate.py --godot C:\path\to\Godot_v3.0.6-stable_win64.exe
python tools/gate.py --quick
```

The gate must pass before every commit. It runs, in order:

1. the version check (`tools/release.py check`);
2. the Python tools' unit tests;
3. the GDScript check: every `.gd` file, and every `gdscript` block in this
   guide, uses only Godot 3.0 syntax;
4. the guide check: every link resolves and `llms.txt` and
   `llms-full.txt` are current;
5. `cargo fmt --check`, then `cargo clippy` with warnings as errors;
6. `cargo test --workspace`;
7. with `--godot`, the fixture.

`--quick` skips the slow steps.

## The fixture

```
python tools/fixture.py --godot C:\path\to\Godot_v3.0.6-stable_win64.exe
python tools/fixture.py --godot C:\path\to\Godot_v3.0.6-stable_win64.exe mod-panel
```

The fixture runs the real loader in a stock Godot 3.0.6 against a stand-in
editor scene, one case at a time: plans that match and plans that don't,
bad entry scripts, hash checks, panels and their saved values, the Mods
menu, and more. Name a case to run just that one. Add `--show` to see
Godot's output and the loader's log. Every loader change comes with a
fixture case.

The stand-in scene only shapes the nodes the loader looks for. It contains
nothing of Wonderdraft's.

## The guide

```
python tools/build_llms.py
```

This rebuilds `llms.txt` and `llms-full.txt` after you edit `guide/`. The
gate fails while they are out of date. Every page starts with a `#` title
and a one-sentence summary, which `llms.txt` uses.

The pages in `guide/reference/wonderdraft/` are generated. Don't edit them
by hand; report a mistake in one as an issue.

## Command line

`cartouche.exe` does everything the manager does, plus a few tools for
mod authors and list maintainers:

```
cartouche validate path\to\mod
cartouche plan
cartouche refresh-list
cartouche check-listing owner/name --id mod-id
```

Run `cartouche --help` for the full list.

Environment variables for development, each taking an `https://` address
or an absolute local folder:

| Variable | Points at |
| --- | --- |
| `CARTOUCHE_UPDATE_URL` | Where the manager reads `latest.json`, the newest Cartouche version. |
| `CARTOUCHE_LIST_URL` | Where the manager reads the community list (`mods.json`, `blocked.json`). |

`CARTOUCHE_STATE_DIR` moves the whole state folder (by default
`%USERPROFILE%\.cartouche` on Windows, `~/.cartouche` on macOS and Linux),
for example to try the manager with a
throwaway setup.
