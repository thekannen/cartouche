# Notice

Cartouche is MIT licensed (LICENSE).

Code copied or adapted from our own MIT project Worldmap MCP (same author):
the SHA-256 helpers and the state folder rule in `loader/loader.gd`; the
target and running checks in `crates/cartouche-core/src/install.rs` and
`crates/cartouche-core/src/running.rs`; `tools/gate.py`,
`tools/check_gdscript.py` and the shape of `tools/release.py`.

No Wonderdraft file, script, art, asset pack or map is in this repository.
Godot 3.0.6 (MIT), used only by the test fixture, is downloaded separately.
Dependencies are fetched by cargo and npm at build time (`Cargo.lock`,
`manager/ui/package-lock.json`).
