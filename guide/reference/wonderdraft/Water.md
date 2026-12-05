# Water

The ocean layer of the map: a sprite that draws the water texture with hue, saturation, value and stain settings, plus an optional painted tint.

Extends: [Sprite](https://docs.godotengine.org/en/3.0/classes/class_sprite.html) · Script: `scripts/tools/water.gd` · Node: `/root/Editor/VBoxContainer/HBoxContainer/Map_Container/Viewport/Canvas/Water`

## Description

The ocean layer of the map: a sprite that draws the water texture with hue, saturation, value and stain settings, plus an optional painted tint. Mods read or change the water colour here. It also owns the PartialImageHistory helper class for partial undo data.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Canvas](Canvas.md) | `canvas` (onready) | *set at start-up* | The map canvas this layer belongs to. *untested* |
| float | `h` | `0.0` | The water hue shift. *untested* |
| float | `s` | `0.0` | The water saturation shift. *untested* |
| float | `v` | `0.0` | The water value (brightness) shift. *untested* |
| float | `stain` | `0.0` | How strongly the stain pattern shows in the water. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `texture_offset` |  | The offset of the water texture. *untested* |
| bool | `has_tint` | `false` | True when the painted tint layer is in use. *untested* |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `tint` | *set in code* | The painted water tint image. *untested* |
| [Texture](https://docs.godotengine.org/en/3.0/classes/class_texture.html) | `tint_texture` | *set in code* | The texture the shader reads the tint from. *untested* |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `prev_tint` |  | The tint as it was before the current change, kept for undo. *untested* |
| [Rect2](https://docs.godotengine.org/en/3.0/classes/class_rect2.html) | `history_rect` |  | The area changed since the last partial undo record, or null. *untested* |
| [Object](https://docs.godotengine.org/en/3.0/classes/class_object.html) | `partial_tint_history` |  | Partial undo storage for the tint. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `Windrose` | *set in code* | Preloaded script for the compass rose class. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `reset()` | Rebuilds the tint from the loaded map, or makes it blank for a new map. *untested* |
| void | `resize()` | Rescales the tint to the canvas size after a map resize. *untested* |
| void | `extend(anchor)` | Crops or pads the tint to the new canvas size from an anchor. *untested* |
| void | `update_history()` | Resets the undo snapshot to match the current tint. *untested* |
| void | `enable_tint()` | Creates a blank tint layer and switches to the tintable water shader. *untested* |
| void | `update_shaders()` | Chooses the water shader and passes it the tint. *untested* |
| [Vector3](https://docs.godotengine.org/en/3.0/classes/class_vector3.html) | `get_hsv()` | Returns the hue, saturation and value shifts together. *untested* |
| void | `set_texture(texture)` | Sets the water texture. *untested* |
| void | `set_texture_offset(flip_x, flip_y, offset)` | Sets the water texture's flips and offset. *untested* |
| void | `set_hue(value)` | Sets the hue shift. *untested* |
| void | `set_saturation(value)` | Sets the saturation shift. *untested* |
| void | `set_value(value)` | Sets the value shift. *untested* |
| void | `set_stain(value)` | Sets the stain strength. *untested* |
| void | `set_hsv(h, s, v)` | Sets the hue, saturation and value shifts together. *untested* |
| void | `new_tint()` | Replaces the tint with a blank image, keeping the old one for undo. *untested* |
| void | `create_prev_tint()` | Makes the undo snapshot of the tint from the current one. *untested* |
| void | `create_partial_tint_history()` | Starts a fresh partial undo store for the tint. *untested* |
| void | `update_tint()` | Uploads the whole tint to its texture. *untested* |
| void | `partial_update_tint(rect)` | Uploads one rectangle of the tint to its texture and tracks it for undo. *untested* |
| void | `record_tint()` | Records the whole-tint change as one undo step. *untested* |
| void | `partial_record_tint()` | Records the tracked tint rectangle as one undo step. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `get_water_color_at_pos(pos)` | Returns the painted tint colour at a map position. *untested* |

## Inner classes

### Water.PartialImageHistory

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `image` |  | The full image the deltas apply to. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `deltas` | `[]` | The stored changed rectangles, in order. *untested* |
| int | `desired_size` | `0` | How many deltas are currently in effect. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| int | `add(delta)` | Adds a changed rectangle after dropping any redo entries, and returns its index. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
