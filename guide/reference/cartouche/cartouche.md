# Cartouche

The loader's own node, which every mod can reach by the name `Cartouche`.

Node: `/root/Cartouche` · Extends: [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html)

## Description

Cartouche's loader is a Godot autoload named `Cartouche`. Wonderdraft starts
it before its own editor scene. It reads the plan the manager wrote, loads
each planned mod's entry script, calls the mod's `_cartouche_init(info)` and
adds the mod's node as its child. Because it is an autoload, any script can
use the name `Cartouche` directly. `info["cartouche"]` holds the same object.

A mod's node lives at `/root/Cartouche/<mod id>`. It sits outside
Wonderdraft's editor scene, so it stays when Wonderdraft reloads the editor
(opening a map does that).

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| [ModTool](mod-tool.md) | `CreateModTool(mod, id, name, icon)` | Adds a panel to Cartouche's mod dock and an item to the **Mods** menu. Returns the panel, or `null` on bad arguments. |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `LOADER_VERSION` | `"1.2.2"` | The loader's version. Compare it to require a minimum Cartouche. |

## Method Descriptions

### CreateModTool

`ModTool CreateModTool(Node mod, String id, String name, Variant icon)`

Makes a panel in the mod dock: a strip over the left edge of the map, one
panel open at a time. The panel also gets a button in the dock and an item
in the **Mods** menu; either one opens or closes it. Call it from
`_cartouche_init` or later.

- `mod`: your mod's own node (`self`). A node that is not a running mod's
  is refused.
- `id`: 1 to 40 letters, digits, `-` and `_`, unique within your mod. Calling
  again with the same mod and id returns the same panel.
- `name`: the panel's title. Empty means the id.
- `icon`: a [Texture](https://docs.godotengine.org/en/3.0/classes/class_texture.html),
  the path of a PNG inside your mod's folder (relative, with no `res://` and
  no `..`), or `null`. With `null` the panel uses your `mod.json` icon,
  and without one the dock button shows the first letter of the name. An
  icon read from a path is scaled so its longer side is 20 pixels, to match
  Wonderdraft's own icons; a `Texture` is used as it is.

On bad arguments it writes one `panel` line to `loader.log` and returns
`null`. It never stops your mod. A panel shows only if its mod started.

```gdscript
func _cartouche_init(info):
	var panel = Cartouche.CreateModTool(self, "settings", "My Mod", null)
	if panel == null:
		return
	panel.CreateLabel("Options")
```

Verified in stock Godot 3.0.6 by the loader's fixture cases (`mod-panel`,
`mod-panel-bad-args`, `dock-reload`).

## What the loader does at startup

1. It reads `plan.json` from Cartouche's state folder. The manager writes
   this file, and it lists only the mods that are on and that support this
   Wonderdraft version (or were forced).
2. It checks that Wonderdraft is the build the plan was made for. If not,
   it loads no mods, and the **Mods** menu says
   "Mods paused: Wonderdraft changed".
3. For each mod, in plan order, it hashes the mod's folder. If the hash
   differs from the one in the plan, the mod is skipped. Your mod must not
   write into its own folder; see [info](info.md).
4. It loads the entry script and makes an instance, which must be a `Node`.
   It creates the mod's data folder, then calls `_cartouche_init(info)` if
   the script has it. Returning `false` declines startup.
5. It adds the node as a child named after the mod's id, which runs
   `_ready`.
6. It writes the outcome of every mod to `last_run.json` and `loader.log`,
   then adds the **Mods** menu.

Each outcome is one of: **started**, **forced**, **skipped:** *reason*, or
**failed:** *reason*. The manager's **Mod diagnostics** shows them. See
[Testing your mod](../../getting-started/testing.md).

## Logs

The loader writes to `loader.log` in the state folder
(`%USERPROFILE%\.cartouche` on Windows, `~/.cartouche` on macOS and
Linux), or in the run's own folder for a development run: one line per mod
outcome, plus one per refused panel call or unreadable icon. Your own `print()` output goes to Wonderdraft's
standard output, which a **Run in Wonderdraft** development run captures.
