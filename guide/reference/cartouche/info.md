# info

The Dictionary your mod's `_cartouche_init(info)` receives.

## Description

If your entry script has a `_cartouche_init(info)` method, Cartouche calls
it once, after making your node and before adding it to the tree (so before
`_ready`). `info` tells the mod where it lives and what it runs on. Keep it
if you need it later; it is a plain Dictionary.

Return `false` from `_cartouche_init` to decline startup. Cartouche then
frees your node, removes the data folder if it made one just now and left
it empty, and records **failed: startup declined**. Any other return value,
or none, carries on.

## Keys

| Key | Type | Description |
| --- | --- | --- |
| `id` | String | Your mod's id, from `mod.json`. Your node is also named this. |
| `version` | String | Your mod's version, from `mod.json`. |
| `mod_dir` | String | Your mod's folder, an absolute path with `/` separators. Read-only to you. |
| `data_dir` | String | Your mod's own writable folder. Cartouche creates it before the call. |
| `wonderdraft_version` | String or `null` | The Wonderdraft version Cartouche detected, such as `"1.1.8.2"`. |
| `cartouche` | [Cartouche](cartouche.md) | The loader itself, the same object as the name `Cartouche`. |

## Writing files

Write only in `data_dir`. Cartouche hashes `mod_dir` when it plans a start
and again before it loads your mod. A file your mod writes there changes the
hash, and your mod is then skipped at the next start with **skipped: changed
since plan**.

`data_dir` is `<state folder>/data/<id>`. It survives updates of your mod.
When the user removes the mod, it is kept unless they ask for it to be
removed too. A development run gets a fresh data folder of its own.

## Example

```gdscript
extends Node

var _data_dir = ""


func _cartouche_init(info):
	if info["wonderdraft_version"] == null:
		print("my-mod: unknown Wonderdraft version, not starting")
		return false
	_data_dir = info["data_dir"]


func _ready():
	var f = File.new()
	if f.open(_data_dir + "/started.txt", File.WRITE) == OK:
		f.store_line("started")
		f.close()
```

Verified in stock Godot 3.0.6 by the loader's fixture cases (`init`,
`startup-declined-no-data`, `data-dir-blocked`, `hash-mismatch`) and the
`example` end-to-end case.
