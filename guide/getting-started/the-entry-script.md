# The entry script

How Cartouche starts your mod's script, in what order, and what it hands you.

A **node** is one part of the running program, such as a button or your mod.
Nodes sit inside other nodes, like folders in folders; together they are the
**tree**. A **path** such as `/root/Editor` says where a node is.

## The shape

```gdscript
extends Node

var _info = {}


func _cartouche_init(info):
	_info = info


func _ready():
	print("my-mod started in ", _info["mod_dir"])
```

The script named by `entry` in `mod.json` must extend `Node` (or a class
that extends it, such as `Node2D` or `Control`). Cartouche makes exactly one
instance at each Wonderdraft start.

## The order

1. Cartouche makes your node with `new()`. Your `_init`, if you have one,
   runs now. Keep it trivial.
2. Cartouche calls `_cartouche_init(info)`, if you have it. See
   [info](../reference/cartouche/info.md) for the keys.
3. Cartouche adds your node to the tree as `/root/Cartouche/<your id>`, so
   `_ready` runs.
4. Then the next mod in the plan starts.

> **Note:** During `_cartouche_init` your node is not in the tree yet, so
> `has_node("/root/...")` and `get_node("/root/...")` fail: Godot prints
> "Can't use get_node() with absolute paths from outside the active scene
> tree" and `has_node` returns `false`. Reach the tree through
> `Engine.get_main_loop().root` there instead (verified in stock Godot
> 3.0.6), or wait for `_ready`.
> Verified in Wonderdraft 1.1.8.2 on 2026-12-11 (a mod that checked
> `has_node("/root/global")` in `_cartouche_init` was always declined).

Cartouche defers each mod's start to the end of Wonderdraft's first frame,
so the editor scene (`/root/Editor`) has normally been added by then. No map
is open yet, though: Wonderdraft shows its start screen. Anything that needs
a map has to wait for one:

```gdscript
func _ready():
	set_process(true)


func _process(delta):
	var splash = get_node("/root/Editor/SplashContainer") if has_node("/root/Editor/SplashContainer") else null
	if splash != null and not splash.visible:
		set_process(false)
		_on_map_open()


func _on_map_open():
	print("my-mod: a map is open")
```

The start screen being hidden when a map is open was verified in
Wonderdraft 1.1.8.2 on 2026-11-29. That editor nodes exist when your mod
starts is untested in Wonderdraft itself. Check with `has_node` first.
For more ways to react to maps, see
[Reacting to map open and save](../tutorials/reacting-to-map-open-and-save.md).

> **Note:** Wonderdraft rebuilds its editor scene when it opens a map. Your
> own node lives under `/root/Cartouche`, so it stays. Nodes of the editor
> that you found earlier are gone. Look them up again when you need them.

## Declining to start

If `_cartouche_init` finds that the mod can't work here, return `false`. A script
has only one `_cartouche_init`, so put lines like these at the start of yours:

```gdscript
func _cartouche_init(info):
	# Not in the tree yet: look up absolute paths through the main loop.
	var root = Engine.get_main_loop().root
	if not root.has_node("global"):
		print("my-mod: Wonderdraft's globals are missing; not starting")
		return false
```

Cartouche frees your node and records **failed: startup declined**, which
users see in the **Mods** menu and in the manager. Any other return value,
or none, means carry on.

## When a mod fails

A mistake in how the script is written, such as a missing `:`, means it can't
load. Cartouche records **skipped: script failed to load**, shows that in the
**Mods** menu, and goes on with the next mod.

A mistake that shows only while the script runs is different. It may end the
function it is in, but the mod still counts as loaded, and other mods start as
usual. Wonderdraft may say nothing about it:
[Testing your mod](testing.md#find-out-why-it-does-the-wrong-thing) shows how to
find it. If Wonderdraft closes while your mod is starting, the outcome is
**failed: did not finish**.

## Where to keep state

- Settings the user picks: a [panel](../tutorials/a-settings-panel.md)
  remembers them for you.
- Anything else: files in `info["data_dir"]`. See
  [Saving mod data](../tutorials/saving-mod-data.md).
- Never write into your own mod folder. Cartouche checks that folder before
  each start, and a mod whose files changed is skipped.

## Godot 3.0 GDScript

Wonderdraft runs Godot 3.0, which is older than most Godot tutorials. In
particular:

| Newer Godot | Godot 3.0 |
| --- | --- |
| `var x := 1` | `var x = 1` |
| `func f() -> int:` | `func f():` |
| `var x: int = 1` | `var x = 1` |
| `d.get("key", 0)` | `d["key"] if d.has("key") else 0` |
| `Crypto`, `OpenSimplexNoise` | not available (Wonderdraft has its own noise; see [Engine classes](../reference/engine-classes.md)) |

`seed` is a reserved name in 3.0, so don't name a variable `seed`. Use
tabs to indent, and never mix tabs and spaces in one file.

The [Godot 3.0 class reference](https://docs.godotengine.org/en/3.0/classes/)
is the right one to read.
