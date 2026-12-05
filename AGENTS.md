# Cartouche

Cartouche: a free, unofficial mod manager for Wonderdraft. Start at README.md.

## Rules (always)

- Never commit Wonderdraft's files, art, other resources, asset packs or
  users' maps.
- Never disassemble the program, patch its files or bypass protections.
- Build nothing that extracts Wonderdraft's internal art or lets people
  build or render Wonderdraft maps without owning it.
- Anything that listens for commands takes them only from 127.0.0.1,
  authenticated.
- Cartouche has its own name and look. "for Wonderdraft" only as a plain
  description; no Wonderdraft logos, colours or UI as branding. It says it
  is unofficial and is free.
- The loader goes in through `override.cfg` beside the executable. Never put
  files inside a macOS app bundle. Never overwrite an `override.cfg` that
  Cartouche did not write.
- Godot 3.0 lacks `:=`, `->`, typed vars, `Dictionary.get()`, `Crypto` and
  `METHOD_FLAG_VARARG`, and reserves `seed`.
- Do not copy code from GPL or unlicensed projects; note copied MIT code in
  NOTICE.md.
- Mark claims as verified (and how) or untested.

## Gate

`python tools/gate.py` must pass before every commit. With
`--godot PATH` (a stock Godot 3.0.6) it also runs the fixture in
`tools/fixture.py`.

CLAUDE.md is a copy of this file.
