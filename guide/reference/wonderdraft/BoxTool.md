# BoxTool

The tool that places, selects, moves, resizes and deletes decorative boxes, the nine-patch panels that sit on the map's box layer.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/tools/box_tool.gd`

## Description

The tool that places, selects, moves, resizes and deletes decorative boxes, the nine-patch panels that sit on the map's box layer. A mod uses it to restyle the selected box or to read the boxes for saving.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `texture` |  | Name of the box texture used for new boxes and applied to the selected box. (verified: live 2026-11-30) |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `tint` |  | Colour applied to new boxes and to the selected box. (verified: live 2026-11-30) |
| float | `size` | `1` | Border scale for new boxes and the selected box. *untested* |
| float | `max_size` | `2` | Largest allowed border scale. *untested* |
| float | `min_size` | `0.25` | Smallest allowed border scale. *untested* |
| float | `size_step` | `0.01` | Amount one size_up or size_down call changes the scale. *untested* |
| [FuncRef](https://docs.godotengine.org/en/3.0/classes/class_funcref.html) | `size_callback` |  | Function the tool calls with the new size after size_up or size_down. *untested* |
| bool | `is_dragging` |  | True while a box is being dragged. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `highlighted` |  | The box under the cursor, or null. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `selected` |  | The currently selected box, or null. (verified: live 2026-11-30) |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `prev_position` |  | Cursor position at the previous drag step. *untested* |
| bool | `is_creating_dragbox` | `false` | True while the user drags out the rectangle for a new box. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `drag_start_position` |  | Map position where the new-box drag began. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `drag_end_position` |  | Map position where the new-box drag currently ends. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `dragbox` |  | The box being created during a drag. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `resize_target` |  | The box currently being resized. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `resize_mode` | *set in code* | Which edges are being resized, in the vertical and horizontal parts, plus an enabled flag. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `resize_start_size` |  | Size of the box when the resize began. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `resize_start_position` |  | Position of the box when the resize began. *untested* |
| bool | `is_resizing` | `false` | True while a box is being resized. *untested* |

## Enums

| Name | Values | Description |
| --- | --- | --- |
| `RESIZE_V_MODE` | `RESIZE_NONE RESIZE_TOP RESIZE_BOTTOM` | Vertical resize choices: none, top edge or bottom edge. *untested* |
| `RESIZE_H_MODE` | `RESIZE_NONE RESIZE_LEFT RESIZE_RIGHT` | Horizontal resize choices: none, left edge or right edge. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `activate()` | Called when the tool is selected; hides the editor cursor. *untested* |
| void | `deactivate()` | Called when the tool is left; clears the highlighted and selected boxes. *untested* |
| void | `scale_all(value)` | Multiplies the position and size of every box by a factor, used when the map is resized. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `save()` | Returns the box nodes for saving. *untested* |
| void | `load_boxes(boxes)` | Adds a list of saved boxes to the map. *untested* |
| void | `load_box(box)` | Adds one saved box to the map and gives it an id. *untested* |
| void | `on_undo()` | Clears the highlight and selection after an undo. *untested* |
| void | `on_redo()` | Clears the highlight and selection after a redo. *untested* |
| void | `set_texture(texture)` | Sets the texture name for new boxes and restyles the selected box. *untested* |
| void | `set_tint(tint)` | Sets the tint for new boxes and recolours the selected box. *untested* |
| void | `set_size(value)` | Sets the border scale and applies it to the selected box. *untested* |
| void | `set_size_callback(method)` | Sets the function called when the size changes. *untested* |
| void | `size_up()` | Increases the border scale by one step, up to the maximum. *untested* |
| void | `size_down()` | Decreases the border scale by one step, down to the minimum. *untested* |
| void | `create_box()` | Adds a new box using the current texture, size and tint, and selects it. *untested* |
| void | `handle_input(event)` | Receives mouse and key events while the tool is active. *untested* |
| void | `update(delta)` | Per-frame update while the tool is active. *untested* |
| void | `highlight_position()` | Highlights the box under the cursor. *untested* |
| void | `select(selected)` | Makes the given box the selected one. *untested* |
| void | `delete()` | Deletes the selected box as one undo step. (verified: live 2026-11-30) |
| void | `resize()` | Resizes the box being dragged by an edge or corner. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
