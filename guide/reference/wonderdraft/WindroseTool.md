# WindroseTool

The tool that places compass roses.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/tools/windrose_tool.gd`

## Description

The tool that places compass roses. While active it shows a preview that follows the cursor, and a mod can restyle that preview or load and save the placed roses.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Gradient](https://docs.godotengine.org/en/3.0/classes/class_gradient.html) | `gradient` |  | The colour gradient the windrose tool uses, set in the editor scene. *untested* |
| [Canvas](Canvas.md) | `canvas` (onready) | `$"../../../Canvas"` | The map canvas. *untested* |
| [Water](Water.md) | `water` (onready) | `$"../../Water"` | The water layer the roses are placed in. *untested* |
| [Cursor](Cursor.md) | `cursor` (onready) | `$"../../Cursor"` | The editor cursor. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `color` | `Color(1.0, 1.0, 1.0, 1.0)` | Colour for new roses. (verified: live 2026-11-30) |
| float | `line_width` | `2` | Line thickness for new roses. *untested* |
| float | `inner_radius` | `4` | Inner radius for new roses. *untested* |
| float | `outer_radius` | `512` | Outer radius for new roses. *untested* |
| int | `divisions` | `8` | Number of compass directions for new roses. *untested* |
| bool | `fade_out` | `false` | Whether new roses fade toward their tips. *untested* |
| int | `circles` | `2` | Number of circles for new roses. *untested* |
| [Windrose](Windrose.md) | `instance` |  | The preview rose that follows the cursor, or the selected rose when moving. (verified: live 2026-11-30) |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `Windrose` | *set in code* | The Windrose script class. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `reset()` | Resets the tool's settings. *untested* |
| void | `activate()` | Called when the tool is selected; creates the preview rose. *untested* |
| void | `deactivate()` | Called when the tool is left; removes the preview rose. *untested* |
| void | `set_color(color)` | Sets the colour of new roses. (verified: live 2026-11-30) |
| void | `set_divisions(value)` | Sets the number of compass directions. *untested* |
| void | `set_width(value)` | Sets the line thickness. *untested* |
| void | `set_inner_radius(value)` | Sets the inner radius. *untested* |
| void | `set_outer_radius(value)` | Sets the outer radius. *untested* |
| void | `set_fade_out(value)` | Turns the fade toward the tips on or off. *untested* |
| void | `set_circles(value)` | Sets the number of circles. *untested* |
| void | `update_from_move_tool(color, direction, width, inner_radius, outer_radius, fade_out, circles)` | Copies a selected rose's settings into the tool's controls. *untested* |
| void | `scale_all(value)` | Scales every rose by a factor, used when the map is resized. *untested* |
| void | `handle_input(event)` | Receives mouse and key events while the tool is active. *untested* |
| void | `paint(mouse_pos)` | Places the preview rose at the given position. *untested* |
| void | `update(delta)` | Per-frame update; the preview follows the cursor. *untested* |
| [Windrose](Windrose.md) | `create_windrose()` | Builds a rose from the tool's current settings. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `save_windroses()` | Returns every placed rose for saving. *untested* |
| [Windrose](Windrose.md) | `load_windrose(data)` | Builds a rose from saved data and returns it. *untested* |
| void | `recreate()` | Rebuilds the preview rose from the current settings. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
