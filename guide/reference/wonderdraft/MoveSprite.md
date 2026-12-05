# MoveSprite

The symbol select-and-edit tool.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/tools/move_sprite.gd` · Node: `/root/Editor/VBoxContainer/HBoxContainer/Map_Container/Viewport/Canvas/Sprite_Tools/Move_Sprite`

## Description

The symbol select-and-edit tool. It keeps the current selection of symbols and offers edits for it: move, rotate, scale, mirror, change layer, recolour, clone, merge and delete. Mods set the selection and call these methods to edit symbols with undo support.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| bool | `is_dragging` |  | True while the selection is being dragged. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `selected` | `{}` | The selected symbols, keyed by node. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `prev_position` |  | The pointer position at the last drag step. *untested* |
| [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) | `highlighted` |  | The symbol under the pointer, if any. *untested* |
| bool | `is_creating_dragbox` | `false` | True while a selection rectangle is being dragged out. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `drag_start_position` |  | Where the selection rectangle started. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `drag_end_position` |  | Where the selection rectangle currently ends. *untested* |
| [Rect2](https://docs.godotengine.org/en/3.0/classes/class_rect2.html) | `dragbox` |  | The current selection rectangle. *untested* |
| int | `layer` |  | The symbol layers that can be selected. *untested* |
| float | `max_brush_scale` | `1` | The largest scale a selected symbol can be resized to. *untested* |
| float | `min_brush_scale` | `0.1` | The smallest scale a selected symbol can be resized to. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `clone_list` |  | The copies made by a clone drag, kept for the undo record. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `pre_color_change` | `null` | The selected symbols as they were before a colour edit began. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `brush_scale_step` | `0.05` | The amount one size step changes a symbol's scale. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `activate()` | Called when the tool becomes the current tool. *untested* |
| void | `deactivate()` | Called when another tool replaces this one; clears the selection. *untested* |
| void | `draw_sprite_box(selected)` | Draws the selection outline around one symbol. *untested* |
| void | `set_layer(layer)` | Sets which symbol layers can be selected. *untested* |
| void | `set_z_index(value)` | Sets the layer index of the selected symbols as one undo step. *untested* |
| void | `adjust_z_index(value)` | Shifts the layer index of the selected symbols by an amount, as one undo step. (verified: live 2026-11-30) |
| void | `handle_input(event)` | Receives mouse events while this tool is current. *untested* |
| void | `update(delta)` | Called every frame while this tool is current. *untested* |
| void | `highlight_position()` | Highlights the symbol under the pointer. *untested* |
| bool | `is_in_layer(sprite)` | Returns whether a symbol is visible, unlocked and on a selectable layer. *untested* |
| bool | `test(sprite)` | Returns whether a symbol falls inside the selection rectangle and can be selected. *untested* |
| void | `update_ui()` | Refreshes the symbol panel to match the selection. *untested* |
| void | `size_up()` | Makes the selected symbols one step larger. *untested* |
| void | `size_down()` | Makes the selected symbols one step smaller. *untested* |
| void | `sprite_size_up(sprite)` | Makes one symbol one step larger, without recording undo. *untested* |
| void | `sprite_size_down(sprite)` | Makes one symbol one step smaller, without recording undo. *untested* |
| void | `change_rotation(angle)` | Adds an angle in degrees to the rotation of the selected symbols, as one undo step. (verified: live 2026-11-30) |
| void | `reset_rotation()` | Sets the selected symbols back to no rotation, as one undo step. (verified: live 2026-11-30) |
| void | `nudge(direction)` | Moves the selected symbols by an offset, as one undo step. (verified: live 2026-11-30) |
| void | `delete()` | Deletes the selected symbols as one undo step. (verified: live 2026-11-30) |
| void | `merge()` | Combines the selected symbols into a single image symbol. Runs over several frames. *untested* |
| void | `begin_clone()` | Starts a clone drag by adding copies of the selected symbols. *untested* |
| void | `end_clone(moved, delta)` | Finishes a clone drag and records it as one undo step. *untested* |
| void | `override_scale(value)` | Sets the scale of the selected symbols to one value, as one undo step. (verified: live 2026-11-30) |
| void | `change_custom_color(index, color)` | Changes one custom colour of the selected symbols as the user edits it. *untested* |
| void | `record_custom_colors_change()` | Records the pending colour edit as one undo step. *untested* |
| void | `mirror()` | Flips the selected symbols horizontally, as one undo step. (verified: live 2026-11-30) |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
