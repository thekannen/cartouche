# Node paths

Where things are in Wonderdraft's scene tree, as a mod sees it.

## Description

Wonderdraft builds its editor as one Godot scene, `/root/Editor`. A mod
reaches its parts with `get_node()`. The paths below were read from
Wonderdraft 1.1.8.2 while it ran. Each says when it was seen or verified.
Any Wonderdraft update can move them, so check that a node exists before
you use it:

```gdscript
func _canvas():
	var path = "/root/Editor/VBoxContainer/HBoxContainer/Map_Container/Viewport/Canvas"
	if not has_node(path):
		print("my-mod: no map canvas here")
		return null
	return get_node(path)
```

Wonderdraft reloads the editor scene when it opens a map. Nodes you found
before then are gone afterwards. Look them up again when you need them,
rather than keeping them.

## Autoloads

| Path | Script | Description | Status |
| --- | --- | --- | --- |
| `/root/global` | [Global](wonderdraft/Global.md) | The editor's global state: the open map's file, size and flags, asset lists, preferences. | seen 2026-11-29 |
| `/root/common` | [Common](wonderdraft/Common.md) | Shared helper functions. | seen 2026-11-29 |
| `/root/cache` | [Cache](wonderdraft/Cache.md) | Texture cache. | seen 2026-11-29 |
| `/root/Cartouche` | [Cartouche](cartouche/cartouche.md) | Cartouche's loader. Your mod's node is its child, `/root/Cartouche/<mod id>`. | Cartouche's own |

## The editor

| Path | Script | Description | Status |
| --- | --- | --- | --- |
| `/root/Editor` | [Editor](wonderdraft/Editor.md) | The editor scene's root. | seen 2026-11-29 |
| `/root/Editor/SplashContainer` | | The start screen. It is visible until a map is open. | verified 2026-11-29 |
| `/root/Editor/VBoxContainer/Menu_Bar/HBoxContainer/MenuButton` | | Wonderdraft's **Menu**. Cartouche puts its **Mods** menu after it. | seen 2026-12-01 |
| `/root/Editor/VBoxContainer/HBoxContainer/Map_Container` | [CanvasContainer](wonderdraft/CanvasContainer.md) | The map view. | verified 2026-11-30 |
| `.../Map_Container/Viewport` | | The viewport the map is drawn in. | verified 2026-11-30 |
| `.../Map_Container/Viewport/Canvas` | [Canvas](wonderdraft/Canvas.md) | The map itself. It holds every layer and tool. | seen 2026-11-29 |
| `/root/Editor/VBoxContainer/HBoxContainer/Tools_Panel` | | The toolbar on the left. | verified 2026-11-30 |
| `/root/Editor/VBoxContainer/HBoxContainer/Contextual_Panel` | [ContextualPanel](wonderdraft/ContextualPanel.md) | The side panel for the current tool. | verified 2026-11-30 |
| `/root/Editor/Export_Dialog` | [ExportDialog](wonderdraft/ExportDialog.md) | The export file dialog. | verified 2026-11-30 |
| `/root/Editor/Theme_Dialog` | [ThemeDialog](wonderdraft/ThemeDialog.md) | The theme dialog. | verified 2026-11-30 |
| `/root/Editor/New_Map_Dialog` | [NewMapDialog](wonderdraft/NewMapDialog.md) | The new-map dialog. | verified 2026-11-29 |

## The map's layers

Children of `Canvas` (seen 2026-11-29):

| Name | What it holds |
| --- | --- |
| `Water` | The water layer ([Water](wonderdraft/Water.md)). |
| `Landmass` | The land mask and ground colours ([Landmass](wonderdraft/Landmass.md)). Its tools are its own children. |
| `Paths` | Paths and rivers ([PathV2](wonderdraft/PathV2.md)). |
| `Sprites` | Symbols, a `YSort`. |
| `Territories` | Regions ([Territory](wonderdraft/Territory.md)). |
| `Grid` | The grid overlay. |
| `Boxes` | Text boxes. |
| `Labels` | Map labels. |
| `Overlay` | The frame, the scale bar and other overlays. |
| `FX` | Map effects. |

The other tools sit under `*_Tools` children of `Canvas`, for example
`Canvas/Sprite_Tools/Paint_Sprite` ([SpriteBrush](wonderdraft/SpriteBrush.md)),
`Move_Sprite` and `Erase_Sprite` (seen 2026-11-29).

`Canvas` also keeps a reference to each layer and tool in its own
properties (`paint_sprite`, `sprites`, `history`, `current_tool`, ...), and
the map size in `size`. Using those properties is steadier than spelling
out paths. See [Canvas](wonderdraft/Canvas.md).

## Toolbar buttons and side panels

Each tool has a toolbar button at

`/root/Editor/VBoxContainer/HBoxContainer/Tools_Panel/Tools_Sort/Tools_Scroll/Tools_Container/<Group>/<Name> Button`

for example `Territories_Tools/Territory Button` (verified 2026-11-30).
Pressing it is what a click does: emit its `pressed` signal. That selects
the tool **and** sets up its side panel. Selecting a tool any other way can
leave its panel unset and crash Wonderdraft on the next click (seen twice
with the region tool, 2026-11-30).

Side panels sit at
`.../Contextual_Panel/HBoxContainer/Panel_V/<Name>_Panel`, such as
`Grid_Panel`, `Frame_Panel`, `Water_Panel`, `Windrose_Panel` and
`Box_Panel` (verified 2026-11-30).

## Seen versus verified

**verified** means a running Wonderdraft was driven through that node, and
the result checked, on that date. **seen** means the node was found there
while Wonderdraft ran, but not used. All of it was on Wonderdraft 1.1.8.2.
