# MoveLabel

The label select-and-move tool.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/tools/move_label.gd`

## Description

The label select-and-move tool. It keeps the current selection of labels, lets the user drag them as a group, and deletes them with undo. Mods set the selection and call delete to remove labels.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `labels` (onready) | `$"../../Labels"` | The node that holds every label. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `selected` | `{}` | The selected labels, keyed by node. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `prev_position` |  | The pointer position at the last drag step. *untested* |
| bool | `is_dragging` |  | True while the selection is being dragged. *untested* |
| bool | `is_creating_dragbox` | `false` | True while a selection rectangle is being dragged out. *untested* |
| bool | `is_hovering` | `false` | True while the pointer is over a selected label. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `drag_start_position` |  | Where the selection rectangle started. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `drag_end_position` |  | Where the selection rectangle currently ends. *untested* |
| [Rect2](https://docs.godotengine.org/en/3.0/classes/class_rect2.html) | `dragbox` |  | The current selection rectangle. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `activate()` | Called when the tool becomes the current tool. *untested* |
| void | `deactivate()` | Called when another tool replaces this one; clears the selection. *untested* |
| void | `handle_input(event)` | Receives mouse events while this tool is current. *untested* |
| void | `update(delta)` | Called every frame while this tool is current. *untested* |
| bool | `test(label)` | Returns whether a label lies inside the selection rectangle. *untested* |
| void | `delete()` | Deletes the selected labels as one undo step. (verified: live 2026-11-30) |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
