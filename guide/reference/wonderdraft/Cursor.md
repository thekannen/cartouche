# Cursor

The brush cursor that follows the mouse over the map.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/cursor.gd`

## Description

The brush cursor that follows the mouse over the map. It draws a brush circle or a symbol preview and finds which symbols lie under the pointer. It is reachable as the cursor property of Global.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Sprite](https://docs.godotengine.org/en/3.0/classes/class_sprite.html) | `sprite` (onready) | `$Sprite` | The preview sprite shown in sprite and lake modes. *untested* |
| [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) | `sprites_parent` (onready) | `$"../Sprites"` | The layer node that holds the map's symbols. *untested* |
| float | `radius` |  | The brush circle radius in map pixels. *untested* |
| bool | `mirror` |  | True when the preview symbol is flipped. *untested* |
| int | `mode` | `CURSOR_MODE_CIRCLE` | The current cursor shape, one of the CursorMode values. *untested* |
| bool | `active` | `false` | True while the cursor is shown for the current tool. *untested* |
| int | `layer` |  | The symbol layer mask the cursor tests against. *untested* |

## Enums

| Name | Values | Description |
| --- | --- | --- |
| `CursorMode` | `CURSOR_MODE_CIRCLE, CURSOR_MODE_SPRITE, CURSOR_MODE_LAKE` | Enum of cursor shapes: CURSOR_MODE_CIRCLE, CURSOR_MODE_SPRITE and CURSOR_MODE_LAKE. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `activate()` | Turns the cursor on for the current tool. *untested* |
| void | `deactivate()` | Turns the cursor off and hides the preview sprite. *untested* |
| void | `set_radius(radius)` | Sets the brush circle radius. *untested* |
| void | `set_mode(mode)` | Sets the cursor shape. *untested* |
| void | `set_sprite_custom_colors(colors, custom_color_mode)` | Tints the preview symbol with three custom colours. *untested* |
| void | `set_sprite_rotation(value)` | Sets the rotation of the preview symbol. *untested* |
| void | `set_sprite_offset(value)` | Sets the drawing offset of the preview symbol. *untested* |
| void | `disable_custom_colors()` | Removes any tint or outline from the preview symbol. *untested* |
| void | `set_sprite_outline(outline_width, outline_color)` | Gives the preview symbol an outline of the given width and colour. *untested* |
| void | `set_layer(layer)` | Sets the symbol layer mask the cursor tests against. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `intersect_point(offset = null)` | Returns the symbol under the pointer, optionally shifted by an offset, or null. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `intersect_circle()` | Returns the symbols that touch the brush circle around the pointer. *untested* |
| void | `draw_circle_arc(center, radius, angle_from, angle_to)` | Draws a dashed black and white arc of a circle around a centre point. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
