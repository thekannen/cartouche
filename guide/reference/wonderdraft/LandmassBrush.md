# LandmassBrush

The shared base for the land brushes: it tracks the brush image and size, the held button and the pointer path, and calls paint every frame while painting.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/tools/landmass_brush.gd`

## Description

The shared base for the land brushes: it tracks the brush image and size, the held button and the pointer path, and calls paint every frame while painting. The land, ground, water, lake, raise and erase tools all extend it.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Landmass](Landmass.md) | `landmass` (onready) | *set at start-up* | The land layer this brush paints on. *untested* |
| [Canvas](Canvas.md) | `canvas` |  | The map canvas. *untested* |
| [Cursor](Cursor.md) | `cursor` |  | The map cursor. *untested* |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `brush` | *set in code* | The brush tip image, resized to the current size. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `brush_file` |  | The resource path the brush tip was loaded from. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `prev_mouse_pos` |  | The pointer position at the previous paint call. *untested* |
| bool | `painting` | `false` | True once a stroke has continued past its first frame. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `brush_offset` |  | The offset from the pointer to the brush's top-left corner. *untested* |
| [Rect2](https://docs.godotengine.org/en/3.0/classes/class_rect2.html) | `brush_rect` |  | The brush tip's rectangle. *untested* |
| int | `brush_size` |  | The brush diameter in map pixels. *untested* |
| bool | `brush_pressed` |  | True while the paint button is held. *untested* |
| int | `max_brush_size` | `512` | The largest allowed brush size. *untested* |
| int | `min_brush_size` | `4` | The smallest allowed brush size. *untested* |
| int | `brush_size_step` | `1` | The size change for one keyboard step. *untested* |
| int | `brush_size_wheel_step` | `4` | The size change for one wheel notch. *untested* |
| [FuncRef](https://docs.godotengine.org/en/3.0/classes/class_funcref.html) | `size_callback` |  | Called with the new size when the size changes. *untested* |
| [FuncRef](https://docs.godotengine.org/en/3.0/classes/class_funcref.html) | `size_callback_alt` |  | A second callback called with the new size when the size changes. *untested* |
| float | `pressure` | `1` | The pen pressure of the latest motion, 1 when there is none. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `activate()` | Shows the circle cursor sized to the brush when the tool is chosen. *untested* |
| void | `deactivate()` | Called when another tool is chosen; does nothing here. *untested* |
| void | `init_brush(file, size)` | Loads a brush tip image from a file and resizes it. *untested* |
| void | `set_size_callback(method)` | Sets the function called when the size changes. *untested* |
| void | `set_size_callback_alt(method)` | Sets a second function called when the size changes. *untested* |
| void | `set_size(size)` | Sets the brush size within the allowed range. *untested* |
| void | `handle_input(event)` | Handles clicks, wheel size changes and pen pressure for the tool. *untested* |
| void | `record_history()` | Records the finished stroke as one undo step. *untested* |
| void | `update(delta)` | Per-frame update that paints while the button is held. *untested* |
| void | `draw_update()` | Asks the node to redraw. *untested* |
| void | `paint(mouse_pos)` | Paints at a position; each subclass supplies the effect. *untested* |
| void | `update_mask()` | Uploads the whole land mask. *untested* |
| void | `partial_update_mask(rect)` | Uploads one rectangle of the land mask. *untested* |
| void | `brush_size_up()` | Grows the brush by one wheel step. *untested* |
| void | `brush_size_down()` | Shrinks the brush by one wheel step. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
