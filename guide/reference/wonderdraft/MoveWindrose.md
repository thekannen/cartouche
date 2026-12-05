# MoveWindrose

The windrose select-and-move tool.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/tools/move_windrose.gd`

## Description

The windrose select-and-move tool. It selects a windrose by clicking it, drags it with undo, and deletes it. Mods use it to delete the selected windrose.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `water` (onready) | `$"../../Water"` | The node that holds the windroses. *untested* |
| bool | `pressed` |  | True while a windrose is being dragged. *untested* |
| [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) | `highlighted` |  | The windrose under the pointer, if any. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `prev_position` |  | The windrose position when the drag began. *untested* |
| [WindroseTool](WindroseTool.md) | `windrose_tool` |  | The windrose placement tool, whose instance is the selected windrose. *untested* |
| [WindrosePanel](WindrosePanel.md) | `panel` |  | The windrose settings panel. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `activate()` | Called when the tool becomes the current tool. *untested* |
| void | `deactivate()` | Called when another tool replaces this one. *untested* |
| void | `handle_input(event)` | Receives mouse events while this tool is current. *untested* |
| void | `update(delta)` | Called every frame while this tool is current. *untested* |
| [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) | `intersects_point(point)` | Returns the visible windrose under a map position, or null. *untested* |
| void | `delete()` | Deletes the selected windrose as one undo step. (verified: live 2026-11-30) |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
