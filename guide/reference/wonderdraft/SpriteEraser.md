# SpriteEraser

The symbol eraser: removes placed symbols under a circular cursor and records the stroke as one undo step.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/tools/sprite_eraser.gd` · Node: `/root/Editor/VBoxContainer/HBoxContainer/Map_Container/Viewport/Canvas/Sprite_Tools/Erase_Sprite`

## Description

The symbol eraser: removes placed symbols under a circular cursor and records the stroke as one undo step. Mods use it to change the eraser size or the layers it affects.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Canvas](Canvas.md) | `canvas` (onready) | `$"../../../Canvas"` | The map canvas. *untested* |
| [Cursor](Cursor.md) | `cursor` (onready) | `$"../../Cursor"` | The shared brush cursor. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `prev_mouse_pos` |  | The pointer position at the last erase. *untested* |
| bool | `painting` |  | True while the eraser is being dragged. *untested* |
| bool | `brush_pressed` |  | True while the eraser button is held. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `serialization_list` | `[]` | The symbols erased in the current stroke, kept for the undo record. *untested* |
| float | `size` | `64` | The eraser diameter. *untested* |
| float | `max_size` | `128` | The largest allowed eraser diameter. *untested* |
| float | `min_size` | `2` | The smallest allowed eraser diameter. *untested* |
| float | `size_step` | `2` | How much one step changes the eraser diameter. *untested* |
| [FuncRef](https://docs.godotengine.org/en/3.0/classes/class_funcref.html) | `size_callback` |  | Called with the new size whenever it changes. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `activate()` | Called when the tool becomes the current tool. *untested* |
| void | `deactivate()` | Called when another tool replaces this one. *untested* |
| void | `set_layer(layer)` | Sets which symbol layers the eraser affects. *untested* |
| void | `handle_input(event)` | Receives mouse events while this tool is current. *untested* |
| void | `update(delta)` | Called every frame while this tool is current. *untested* |
| void | `paint(mouse_pos)` | Erases the symbols under the eraser circle at a position. *untested* |
| void | `set_size_callback(method)` | Registers a function to call when the eraser size changes. *untested* |
| void | `set_size(size)` | Sets the eraser diameter. *untested* |
| void | `size_up()` | Makes the eraser one step larger. *untested* |
| void | `size_down()` | Makes the eraser one step smaller. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
