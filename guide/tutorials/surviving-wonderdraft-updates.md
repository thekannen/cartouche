# Surviving Wonderdraft updates

Keep your mod working, or failing politely, when a Wonderdraft update changes the classes it uses.

Wonderdraft isn't built for mods. Its classes, node paths and method names
can change in any update without notice. Cartouche gives you three
defences.

## 1. List the versions you tested

```json
"supported_wonderdraft": ["1.1.8.2"]
```

Cartouche starts your mod only on the Wonderdraft versions in your
`mod.json`. After an update, your mod stays off for users, marked **off: not
declared for** their version, until you test it and publish a release that lists the new version. A user can still
choose **Force** to try it.

> **Note:** When Wonderdraft itself changes, Cartouche pauses all mods
> until the user reopens the manager. The **Mods** menu says so. Nothing
> runs against a Wonderdraft that no plan was made for.

## 2. Check before you call

```gdscript
func _safe_canvas():
	if not has_node("/root/global"):
		return null
	var g = get_node("/root/global")
	if not ("canvas" in g) or g.canvas == null:
		return null
	return g.canvas


func place_if_possible(record):
	var canvas = _safe_canvas()
	if canvas == null or not canvas.paint_sprite.has_method("load_sprite"):
		print("my-mod: this Wonderdraft has no load_sprite; skipping")
		return null
	return canvas.paint_sprite.load_sprite(record)
```

- `has_node(path)` before `get_node(path)`.
- `object.has_method("name")` before calling a method.
- `"name" in object` before reading a property.

Wonderdraft may carry on without a word after a call to a method that isn't
there, and using a missing node or value can close it. A check turns that into
a clear message.

> **Note:** Godot 3.0 has no `has_signal`. Look through
> `object.get_signal_list()` instead.

## 3. Decline to start

Check what you depend on in `_cartouche_init`, and return `false` if
something is missing. Put lines like these at the start of your own
`_cartouche_init`; a script has only one:

```gdscript
func _cartouche_init(info):
	var needed = ["load_sprite", "set_sprite_rotation"]
	# Not in the tree yet: look up absolute paths through the main loop.
	var root = Engine.get_main_loop().root
	if not root.has_node("global"):
		return false
	var g = root.get_node("global")
	if g.canvas != null:
		for method_name in needed:
			if not g.canvas.paint_sprite.has_method(method_name):
				print("my-mod: missing ", method_name, "; not starting")
				return false
```

The user sees **failed: startup declined** in the **Mods** menu and the
manager, instead of a mod that breaks halfway through a map.

> **Note:** No map is open when your mod starts, so `canvas` may be
> `null` then. Check map-dependent methods again when a map opens; see
> [Reacting to map open and save](reacting-to-map-open-and-save.md).

## Use what is documented

- Prefer members this guide's [reference](../reference/wonderdraft/README.md)
  describes, and those marked **verified**.
- Members starting with `_` are Wonderdraft's internals, left out of the
  reference. Don't build on them: expect them to change.
- Use the canvas's properties (`canvas.paint_sprite`, `canvas.history`)
  rather than long node paths.
- Use Wonderdraft's own undo records, so that a change in how the map
  stores things is Wonderdraft's job, not yours.

Verified: the plan's Wonderdraft check (fixture cases `fingerprint-match`,
`fingerprint-stale`, `mods-menu-paused`) and declining startup
(`startup-declined-no-data`), in stock Godot 3.0.6. That Godot 3.0 has no
`has_signal`: 2026-11-30.
