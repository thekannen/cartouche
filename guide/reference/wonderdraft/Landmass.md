# Landmass

The land layer of the map: a sprite that shades land, coast and freshwater from a mask image and a ground-colour image.

Extends: [Sprite](https://docs.godotengine.org/en/3.0/classes/class_sprite.html) · Script: `scripts/tools/landmass.gd` · Node: `/root/Editor/VBoxContainer/HBoxContainer/Map_Container/Viewport/Canvas/Landmass`

## Description

The land layer of the map: a sprite that shades land, coast and freshwater from a mask image and a ground-colour image. It holds the land data, the water level and coastline settings, and the generate and import routines. It also owns the PartialImageHistory helper class, which stores partial undo data.

## Signals

| Signal | Description |
| --- | --- |
| `generate_finished()` | Emitted when a land generation run has filled the mask. *untested* |

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Canvas](Canvas.md) | `canvas` (onready) | *set at start-up* | The map canvas this layer belongs to. *untested* |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `mask` | *set in code* | The land mask: alpha holds land height, and the red channel holds freshwater. *untested* |
| [Texture](https://docs.godotengine.org/en/3.0/classes/class_texture.html) | `mask_texture` | *set in code* | The texture the shader reads the mask from. *untested* |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `ground` | *set in code* | The ground-colour image painted under the land. *untested* |
| [Texture](https://docs.godotengine.org/en/3.0/classes/class_texture.html) | `ground_texture` | *set in code* | The texture the shader reads the ground from. *untested* |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `prev_mask` |  | The mask as it was before the current change, kept for undo. *untested* |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `prev_ground` |  | The ground image as it was before the current change, kept for undo. *untested* |
| [Rect2](https://docs.godotengine.org/en/3.0/classes/class_rect2.html) | `history_rect` |  | The area changed since the last partial undo record, or null. *untested* |
| [Object](https://docs.godotengine.org/en/3.0/classes/class_object.html) | `partial_mask_history` |  | Partial undo storage for the mask. *untested* |
| [Object](https://docs.godotengine.org/en/3.0/classes/class_object.html) | `partial_ground_history` |  | Partial undo storage for the ground. *untested* |
| float | `water_level` | `0.5` | The mask height at which land turns to water. *untested* |
| float | `coastal_fx` | `16` | The width of the coastline effect. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `coastal_color` | `Color("ffffff")` | The colour of the coastline effect. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `outline_color` | `Color("29420a")` | The colour of the land outline. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `freshwater_color` | `Color("7f476056")` | The fill colour of rivers and lakes. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `freshwater_outline_color` | `Color("22afd5")` | The outline colour of rivers and lakes. *untested* |
| int | `blur_size` | `19` | The size of the blur used by the standard land shader. *untested* |
| float | `old_water_level` | `water_level` | The last water level that was recorded for undo. *untested* |
| float | `old_coastal_fx` | `coastal_fx` | The last coastline distance that was recorded for undo. *untested* |
| float | `outline_blend` |  | How much the land outline blends into the land. *untested* |
| float | `old_outline_blend` |  | The last outline blend that was recorded for undo. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `soft_noise_script` | *set in code* | Preloaded script for the noise class. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `reset()` | Rebuilds the mask and ground from the loaded map, or makes them blank for a new map. *untested* |
| void | `update_shaders()` | Chooses the land shader and passes it the current images and settings. *untested* |
| void | `resize()` | Rescales the mask and ground to the canvas size after a map resize. *untested* |
| void | `extend(anchor)` | Crops or pads the mask and ground to the new canvas size from an anchor. *untested* |
| void | `update_history()` | Resets the undo snapshots to match the current images. *untested* |
| void | `build_gaussian_kernel()` | Prepares the blur kernel for the standard land shader. *untested* |
| float | `normpdf(var x, var sigma)` | Returns a bell-curve value used when building the blur kernel. *untested* |
| void | `set_texture(texture)` | Sets the ground texture for the theme and updates the default symbol colour from it. *untested* |
| void | `new_mask()` | Replaces the mask with a blank one, keeping the old one for undo. (verified: live 2026-11-30) |
| void | `new_ground()` | Replaces the ground image with a blank one, keeping the old one for undo. *untested* |
| void | `create_prev_mask()` | Makes the undo snapshot of the mask from the current one. *untested* |
| void | `create_partial_mask_history()` | Starts a fresh partial undo store for the mask. *untested* |
| void | `create_prev_ground()` | Makes the undo snapshot of the ground from the current one. *untested* |
| void | `create_partial_ground_history()` | Starts a fresh partial undo store for the ground. *untested* |
| void | `update_mask()` | Uploads the whole mask to its texture. *untested* |
| void | `partial_update_mask(rect)` | Uploads one rectangle of the mask to its texture and tracks it for undo. *untested* |
| void | `update_ground()` | Uploads the whole ground image to its texture. *untested* |
| void | `partial_update_ground(rect)` | Uploads one rectangle of the ground to its texture and tracks it for undo. *untested* |
| void | `record_mask()` | Records the whole-mask change as one undo step. (verified: live 2026-11-30) |
| void | `partial_record_mask()` | Records the tracked mask rectangle as one undo step. *untested* |
| void | `record_ground()` | Records the whole-ground change as one undo step. *untested* |
| void | `partial_record_ground()` | Records the tracked ground rectangle as one undo step. *untested* |
| void | `generate(period, octaves, persistence, pattern, _seed)` | Fills the mask with generated land from noise settings and a seed; emits generate_finished. (verified: live 2026-11-30) |
| void | `import(path)` | Loads an image file as a heightmap into the mask and records it. (verified: live 2026-11-30) |
| float | `noise_max_value(octaves)` | Returns the largest value a layered noise sum can reach for a number of octaves. *untested* |
| float | `perlin(n, x, y, detail)` | Returns a scaled Perlin noise sample from a noise object. *untested* |
| float | `open_simplex(n, x, y, detail)` | Returns a scaled simplex noise sample from a noise object. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `get_ground_color_at_pos(pos)` | Returns the ground colour at a map position. *untested* |
| void | `set_coastline_style(value)` | Selects the coastline style by number and sets up its pattern. *untested* |
| void | `update_pattern_uv()` | Refreshes the coastline pattern scale after the map or preferences change. *untested* |
| void | `set_water_level(value)` | Sets the water level without recording undo. *untested* |
| void | `set_coastal_fx_distance(value)` | Sets the coastline effect width without recording undo. *untested* |
| void | `set_outline_blend(value)` | Sets the outline blend without recording undo. *untested* |
| void | `record_outline_blend()` | Records the outline blend change as an undo step. *untested* |
| void | `on_water_level(value)` | Handler that applies a new water level from the panel. *untested* |
| void | `record_water_level()` | Records the water level change as an undo step. *untested* |
| void | `on_coastal_fx_distance(value)` | Handler that applies a new coastline width from the panel. *untested* |
| void | `record_coastal_fx_distance()` | Records the coastline width change as an undo step. *untested* |
| void | `on_coastal_color(color)` | Applies a new coastline colour. *untested* |
| void | `on_landmass_outline_color(color)` | Applies a new land outline colour. *untested* |
| void | `on_freshwater_color(color)` | Applies a new freshwater fill colour. *untested* |
| void | `on_freshwater_outline_color(color)` | Applies a new freshwater outline colour. *untested* |

## Inner classes

### Landmass.PartialImageHistory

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
