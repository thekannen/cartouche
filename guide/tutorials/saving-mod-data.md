# Saving mod data

Keep your mod's own files between Wonderdraft starts, in the one folder that is yours.

## The data folder

```gdscript
extends Node

var _data_dir = ""


func _cartouche_init(info):
	_data_dir = info["data_dir"]
```

If your script already has a `_cartouche_init`, don't add a second one: put the
`var _data_dir` line at the top of the file, and the `_data_dir = …` line inside
the one you have. The functions below need both.

`info["data_dir"]` is a folder Cartouche made for your mod. It survives
Wonderdraft restarts and updates of your mod. It is kept when the user
removes your mod, unless they choose to delete its data too.

> **Note:** Never write into `info["mod_dir"]`. Cartouche checks your mod's
> files before each start, and a mod whose files changed is skipped.

## Save a Dictionary as JSON

```gdscript
func save_state(state):
	var path = _data_dir + "/state.json"
	var tmp = path + ".tmp"
	var f = File.new()
	if f.open(tmp, File.WRITE) != OK:
		print("my-mod: cannot write ", tmp)
		return false
	f.store_string(to_json(state))
	f.close()
	var dir = Directory.new()
	if dir.file_exists(path):
		dir.remove(path)
	return dir.rename(tmp, path) == OK
```

Write to a temporary file, then rename it over the real one. If Wonderdraft
closes halfway through, one whole file is left, and `load_state` below finds it.

## Load it back

```gdscript
func load_state():
	var path = _data_dir + "/state.json"
	var f = File.new()
	if not f.file_exists(path):
		path += ".tmp"
	if not f.file_exists(path) or f.open(path, File.READ) != OK:
		return {}
	var text = f.get_as_text()
	f.close()
	var parsed = parse_json(text)
	if typeof(parsed) != TYPE_DICTIONARY:
		return {}
	return parsed
```

`parse_json` returns `null` for text that isn't JSON. Check the type and
fall back to defaults, so a damaged file never stops your mod.

> **Note:** JSON has no integers. A number you saved as `3` comes back as
> `3.0`. Use `int()` where you need a whole number.

## Godot 3.0 notes

- There is no `Dictionary.get(key, default)` in 3.0. Use
  `d[key] if d.has(key) else default`.
- `File.WRITE` truncates. To add lines to a log, open with
  `File.READ_WRITE` when the file exists, then `seek_end()`; the
  [example mod](../../mods/example-hello/main.gd) does this.

Reference: [info](../reference/cartouche/info.md).

Verified: Cartouche creates the data folder before `_cartouche_init` runs
(stock Godot 3.0.6, fixture cases `init` and `data-dir-blocked`). The
example mod's log line was checked the same way (case `example`). The
save and load functions on this page are plain Godot 3.0 and are untested
as written.
