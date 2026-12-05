# LakeTool

The lake stamp tool: it previews a random lake shape under the cursor and, on a click, blends it into the freshwater channel of the land mask.

Extends: [LandmassBrush](LandmassBrush.md) · Script: `scripts/tools/lake_tool.gd` · Node: `/root/Editor/VBoxContainer/HBoxContainer/Map_Container/Viewport/Canvas/Landmass/Lake_Tool`

## Description

The lake stamp tool: it previews a random lake shape under the cursor and, on a click, blends it into the freshwater channel of the land mask. It extends LandmassBrush.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `lake` | *set in code* | The small generated lake shape. *untested* |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `lake_resized` | *set in code* | The lake shape scaled to the brush size. *untested* |
| [Texture](https://docs.godotengine.org/en/3.0/classes/class_texture.html) | `lake_texture` | *set in code* | The texture shown on the cursor. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `lake_seeds` |  | The ten shape seeds the user can step through. *untested* |
| int | `lake_seed_id` | `0` | Which seed is in use. *untested* |
| float | `roughness` | `1` | How ragged the lake outline is. *untested* |
| float | `roughness_min` | `0` | The lowest allowed roughness. *untested* |
| float | `roughness_max` | `1` | The highest allowed roughness. *untested* |
| float | `roughness_step` | `0.05` | The roughness change per step. *untested* |
| [FuncRef](https://docs.godotengine.org/en/3.0/classes/class_funcref.html) | `roughness_callback` |  | Called with the new roughness when it changes. *untested* |
| int | `detail` | `2` | How much fine detail the outline has. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `lake_detail_size` | `128` | The pixel size of the generated lake shape. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `activate()` | Shows the lake cursor and generates a shape. *untested* |
| void | `init_brush(file, size)` | Sets the lake size and refreshes the preview. *untested* |
| void | `handle_input(event)` | Handles clicks, plus sideways wheel scrolling to change the shape. *untested* |
| void | `generate()` | Generates the lake shape from the current seed, detail and roughness. *untested* |
| void | `generate_seeds()` | Draws a new set of shape seeds. *untested* |
| void | `update_resized()` | Rescales the lake shape to the brush size and refreshes the cursor. *untested* |
| void | `paint(mouse_pos)` | Stamps the lake into the land mask at a position, then picks a new shape. *untested* |
| void | `set_detail(value)` | Sets the outline detail and regenerates the shape. *untested* |
| void | `set_roughness(value)` | Sets the roughness and regenerates the shape. *untested* |
| void | `set_roughness_callback(method)` | Sets the function called when the roughness changes. *untested* |
| void | `roughness_up()` | Raises the roughness by one step. *untested* |
| void | `roughness_down()` | Lowers the roughness by one step. *untested* |
| void | `brush_size_up()` | Grows the lake, or changes shape or roughness when a modifier key is held. *untested* |
| void | `brush_size_down()` | Shrinks the lake, or changes shape or roughness when a modifier key is held. *untested* |
| void | `prev_pattern()` | Selects the previous lake shape. *untested* |
| void | `next_pattern()` | Selects the next lake shape. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
