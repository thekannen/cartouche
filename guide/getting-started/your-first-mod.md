# Your first mod

From an empty folder to a mod running inside Wonderdraft, in about ten minutes.

## What you need

- Wonderdraft, installed and working.
- Cartouche, installed. See [Install Cartouche](../../README.md#install).
- A text editor. Wonderdraft runs **Godot 3.0** GDScript, so leave out
  newer syntax: no `:=`, no `->`, no typed variables, and no
  `Dictionary.get()`. See [The entry script](the-entry-script.md#godot-30-gdscript).

## 1. Make the folder

A mod is a folder holding a `mod.json` and at least one `.gd` script.
Open Cartouche and choose **Open mods folder**. Make a folder there named
after your mod's id, for example `hello-map`:

```
mods/
  hello-map/
    mod.json
    main.gd
```

The id is 2 to 40 characters of lowercase letters, digits and `-`. The
folder name and the id must match.

## 2. Write mod.json

```json
{
  "app": "wonderdraft",
  "id": "hello-map",
  "name": "Hello map",
  "version": "0.1.0",
  "entry": "main.gd",
  "supported_wonderdraft": ["1.1.8.2"]
}
```

`supported_wonderdraft` lists the Wonderdraft versions you have tested.
Cartouche starts your mod only on those versions. Cartouche's **Wonderdraft**
page shows which version you have. Every field is explained in
[mod.json](mod-json.md).

## 3. Write the entry script

```gdscript
extends Node


func _cartouche_init(info):
	print("hello-map: starting on Wonderdraft ", info["wonderdraft_version"])


func _ready():
	print("hello-map: ready")
```

The entry script must extend `Node`. Cartouche makes one instance of it,
calls `_cartouche_init(info)` and then adds it to the tree, which runs
`_ready`. Both methods are optional. See [The entry script](the-entry-script.md).

## 4. Turn it on

In Cartouche, find **Hello map** in the list and turn it on. The status
should say it is planned for your Wonderdraft version. If it says
**unsupported**, the version in `supported_wonderdraft` doesn't match.

## 5. Run it

Start Wonderdraft, or choose **Mods ▸ Restart Wonderdraft to Apply** if it
is already open. Open the **Mods** menu: below the menu items, your mod is
listed as **Loaded**.

> **Note:** Your `print` lines go to Wonderdraft's output, which a normal
> start doesn't show. Use a development run to see them; see
> [Testing your mod](testing.md).

## 6. Add a panel

Most mods want a few settings. Replace `_cartouche_init` with:

```gdscript
func _cartouche_init(info):
	var panel = Cartouche.CreateModTool(self, "main", "Hello map", null)
	if panel == null:
		return
	panel.CreateNote("A first mod.")
	panel.CreateCheckButton("Say hello", "hello", true)
```

Restart Wonderdraft. **Mods ▸ Hello map** now opens a panel over the left
edge of the map, and the check button remembers its value between starts.
See [A settings panel](../tutorials/a-settings-panel.md).

> **Note:** Cartouche records each mod's files in its plan. It writes the
> plan when the manager starts, when you change a mod's settings there, and
> when you run `cartouche plan`. If you edit a mod after that, it is skipped
> as **changed since plan**. Reopen the manager (or run `cartouche plan`)
> before the next start. A development run does this for you; see
> [Testing your mod](testing.md).

## Next

- [The example mod](../../mods/example-hello/main.gd) is a complete small mod.
- [Rules for mods](rules.md): what a mod may and may not do.
- [Tutorials](../README.md#tutorials): working with the map.
