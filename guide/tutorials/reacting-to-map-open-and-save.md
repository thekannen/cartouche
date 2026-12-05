# Reacting to map open and save

Notice when the user opens, creates or saves a map, and do your mod's work at the right moment.

## Watch, don't hook

Wonderdraft has no "map opened" signal for mods. The steady way is to check
a few values a couple of times a second, and act when they change:

```gdscript
extends Node

var _last_path = null
var _last_canvas = null
var _was_saving = false


func _ready():
	var timer = Timer.new()
	timer.wait_time = 0.5
	timer.connect("timeout", self, "_check")
	add_child(timer)
	timer.start()


func _check():
	if not has_node("/root/global"):
		return
	var g = get_node("/root/global")
	if g.canvas != _last_canvas or g.map_file_path != _last_path:
		_last_canvas = g.canvas
		_last_path = g.map_file_path
		if g.canvas != null:
			_on_map_changed(g.map_file_path)
	if _was_saving and not g.is_saving:
		_on_saved(g.map_file_path)
	_was_saving = g.is_saving


func _on_map_changed(path):
	print("my-mod: map is now ", path if path != null else "a new map")


func _on_saved(path):
	print("my-mod: saved ", path)
```

A `Timer` child keeps the check cheap and out of every frame.

- **A map opened or was created:** the canvas or `map_file_path` changes.
  A new, unsaved map has `map_file_path` of `null`.
- **A save finished:** `is_saving` goes from `true` back to `false`.

> **Note:** Opening a map from the start screen finishes later than the
> call: `map_file_path` is set at once, and the map is ready when the start
> screen hides. Don't change the map until `/root/Editor/SplashContainer`
> is hidden and `is_saving`, `is_exporting` and `is_generating` are all
> `false`.

> **Note:** Wonderdraft rebuilds its editor when a map opens, and with it
> the canvas and every tool. Look them up again after a change. Never keep
> them from before.

## Saving a map yourself

```gdscript
func save_as(path):
	var g = get_node("/root/global")
	if g.is_saving:
		return false
	g.save_map(path)
	return true
```

`global.save_map(path)` takes an absolute path with `/` separators. It
writes without a dialog, sets `map_file_path` and clears `is_modified`.
Saving a map with content carries on in the background for a moment
(`is_saving` stays `true`).

> **Note:** Ask the user before saving over their map, or saving it
> somewhere new.

Reference: [Global](../reference/wonderdraft/Global.md).

Verified in Wonderdraft 1.1.8.2:
- `map_file_path` and `is_modified` on a new, saved and reopened map:
  2026-11-29.
- `save_map(path)`, and `is_saving` staying true for about 1.3 s while a
  map with content saves: 2026-11-29.
- Opening from the start screen finishing later: 2026-11-29.

Untested: the watcher on this page as a whole, run from a mod.
