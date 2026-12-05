# TerritoryTool

The tool for drawing and editing regions (territories), the coloured, bordered areas that can snap to coastlines.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/tools/territory_tool.gd`

## Description

The tool for drawing and editing regions (territories), the coloured, bordered areas that can snap to coastlines. A mod uses it to add, load, save or delete regions and to change the style of the selected one.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| float | `max_width` | `20` | Largest allowed border width. *untested* |
| float | `min_width` | `2` | Smallest allowed border width. *untested* |
| float | `width_step` | `0.5` | Amount one width change moves the border width. *untested* |
| float | `width` | `10` | Current border width. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `panel` |  | The region panel. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `style` |  | Border style texture in use. *untested* |
| float | `smoothing` | `0.2` | How strongly region outlines are smoothed. *untested* |
| [Territory](Territory.md) | `highlighted` |  | The region under the cursor. *untested* |
| [Territory](Territory.md) | `selected` |  | The selected region. *untested* |
| [Territory](Territory.md) | `current` |  | The region being drawn. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `selected_old_data` |  | Saved state of the selected region before an edit, for undo. *untested* |
| bool | `selected_changed` | `false` | True when the selected region has been edited. *untested* |
| bool | `painting` | `false` | True while the user is drawing a region. *untested* |
| bool | `edit_mode` | `false` | True when the tool edits existing regions instead of drawing new ones. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `last_pos` |  | Position of the most recently added point. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `snap_polygons` |  | Coastline outlines that new points can snap to. *untested* |
| [BitMap](https://docs.godotengine.org/en/3.0/classes/class_bitmap.html) | `clip_bitmap` |  | Bitmap of the land used for snapping. *untested* |
| float | `pixel_area` | `0` | Area of the region being drawn, in pixels. *untested* |
| float | `unit_area` | `0` | Area of the region being drawn, in map scale units. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `Territory` | *set in code* | The Territory script class. *untested* |
| `next_point_distance_sqr` | `1024` | Minimum squared distance between drawn points. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `activate()` | Called when the tool is selected. *untested* |
| void | `deactivate()` | Called when the tool is left. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `save_territories()` | Returns every region for saving. *untested* |
| void | `load_territories(data)` | Adds a list of saved regions to the map. *untested* |
| [Territory](Territory.md) | `load_territory(data, id = null)` | Adds one saved region to the map and returns it. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `save_territory(territory)` | Returns one region's saved data. *untested* |
| void | `create()` | Starts a new region. *untested* |
| void | `set_style(style)` | Sets the border style. *untested* |
| void | `update(delta)` | Per-frame update while the tool is active. *untested* |
| void | `handle_input(event)` | Receives mouse and key events while the tool is active. *untested* |
| void | `paint()` | Adds a point to the region being drawn. *untested* |
| void | `record_edit(value = 0)` | Records an edit to the selected region for undo. *untested* |
| void | `clear()` | Discards the region being drawn. *untested* |
| void | `finish()` | Finishes and records the region being drawn. *untested* |
| void | `resize(value)` | Rescales regions when the map is resized. *untested* |
| void | `delete_selected()` | Deletes the selected region. *untested* |
| void | `set_color(color)` | Sets the colour of the selected region. *untested* |
| void | `set_inner_opacity(value)` | Sets the fill opacity of the selected region. *untested* |
| void | `set_smoothing(value)` | Sets how strongly outlines are smoothed. *untested* |
| void | `set_width(width)` | Sets the border width. *untested* |
| void | `set_sorting(value)` | Sets where the selected region sits in the drawing order. *untested* |
| void | `calculate_snapping_data()` | Prepares the coastline data used for snapping. *untested* |
| bool | `is_point_needed(var old_points, var new_point)` | Returns whether a point is far enough from the others to keep. *untested* |
| float | `get_generate_progress()` | Returns how far the snapping data has been prepared. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `snap_to_land(var first, var second)` | Snaps two points to the nearest coastline, returning the result. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `get_closest_point(points, pos, maxSqrPixelDistance)` | Returns the nearest point to a position within a maximum distance. *untested* |

## Notes

Tutorials: [Labels, paths and regions](../../tutorials/labels-paths-regions.md).

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
