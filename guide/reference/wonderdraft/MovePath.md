# MovePath

The path select-and-edit tool.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/tools/move_path.gd`

## Description

The path select-and-edit tool. It keeps the current selection of paths, lets the user move them or edit their points, and deletes them with undo. Mods set the selection and call delete or set_roughness.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `paths` (onready) | `$"../../Paths"` | The node that holds every path. *untested* |
| [Canvas](Canvas.md) | `canvas` (onready) | `$"../../../Canvas"` | The map canvas. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `selected` | `{}` | The selected paths, keyed by node. *untested* |
| [PathV2](PathV2.md) | `highlighted` |  | The path under the pointer, if any. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `prev_position` |  | The pointer position at the last drag step. *untested* |
| bool | `is_dragging` |  | True while the selection is being dragged. *untested* |
| bool | `is_creating_dragbox` | `false` | True while a selection rectangle is being dragged out. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `drag_start_position` |  | Where the selection rectangle started. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `drag_end_position` |  | Where the selection rectangle currently ends. *untested* |
| [Rect2](https://docs.godotengine.org/en/3.0/classes/class_rect2.html) | `dragbox` |  | The current selection rectangle. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `old_data` |  | The selected paths as they were before the current edit, for undo. *untested* |
| bool | `dragging_point` | `false` | True while a single path point is being dragged. *untested* |
| bool | `edit_points` | `false` | True when the tool is in point-editing mode. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `activate()` | Called when the tool becomes the current tool. *untested* |
| void | `deactivate()` | Called when another tool replaces this one. *untested* |
| void | `draw_path_box(selected)` | Draws the selection outline around one path. *untested* |
| void | `handle_input(event)` | Receives mouse events while this tool is current. *untested* |
| void | `update(delta)` | Called every frame while this tool is current. *untested* |
| [PathV2](PathV2.md) | `intersect_point(point)` | Returns the visible path under a map position, or null. *untested* |
| bool | `test(path)` | Returns whether a path lies entirely inside the selection rectangle. *untested* |
| void | `delete()` | Deletes the selected paths as one undo step. (verified: live 2026-11-30) |
| void | `update_ui()` | Refreshes the path panel to match the selection. *untested* |
| void | `set_roughness(roughness)` | Sets the roughness of the selected paths. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
