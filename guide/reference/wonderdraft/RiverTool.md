# RiverTool

The tool that draws rivers as meandering freshwater lines with a fading source.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/tools/river_tool.gd`

## Description

The tool that draws rivers as meandering freshwater lines with a fading source. A mod can drive its size and shape settings or cancel a river in progress.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [NodePath](https://docs.godotengine.org/en/3.0/classes/class_nodepath.html) | `rasterizer_path` |  | Path to the rasterizer node the river tool draws its finished river through, set in the editor scene. *untested* |
| [Canvas](Canvas.md) | `canvas` (onready) | `$"../../../Canvas"` | The map canvas. *untested* |
| [Landmass](Landmass.md) | `landmass` (onready) | `$"../../Landmass"` | The landmass tool the river is painted into. *untested* |
| [Cursor](Cursor.md) | `cursor` (onready) | `$"../../Cursor"` | The editor cursor. *untested* |
| [Rasterizer](Rasterizer.md) | `rasterizer` (onready) | *set at start-up* | The rasterizer that turns the river line into map pixels. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `rasterizer_container` (onready) | *set at start-up* | The node that holds the rasterizer. *untested* |
| [Texture](https://docs.godotengine.org/en/3.0/classes/class_texture.html) | `path_texture` (onready) | *set at start-up* | Texture used to draw the river. *untested* |
| [Gradient](https://docs.godotengine.org/en/3.0/classes/class_gradient.html) | `fade_in_gradient` (onready) | *set at start-up* | Gradient for the faded river source. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `line` |  | The river line being drawn. *untested* |
| [CatmullRom](CatmullRom.md) | `spline` |  | Spline that smooths the river. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `noise_seeds` | `[]` | Seeds for the meander noise. *untested* |
| int | `noise_index` |  | Which noise seed is in use. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `segments` |  | The river segments placed so far. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `pivot` |  | The last placed point. (verified: live 2026-11-30) |
| int | `pivot_index` |  | Index of the last placed point. *untested* |
| [SoftNoise](SoftNoise.md) | `noise` |  | The noise source for meanders. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `prev_direction` |  | Direction of the previous segment. *untested* |
| float | `start_size` | `2` | River width at its source. *untested* |
| float | `end_size` | `4` | River width at its mouth. *untested* |
| float | `max_size` | `16` | Largest allowed width. *untested* |
| float | `min_size` | `2` | Smallest allowed width. *untested* |
| float | `size_step` | `1` | Amount one size_up or size_down call changes the width. *untested* |
| [FuncRef](https://docs.godotengine.org/en/3.0/classes/class_funcref.html) | `size_callback` |  | Function called with the new size after size_up or size_down. *untested* |
| float | `start_tangent_length` | `0.2` | How strongly the river leaves its source. *untested* |
| float | `end_tangent_length` | `1` | How strongly the river arrives at its end. *untested* |
| bool | `fade_in` | `true` | Whether the source fades in. *untested* |
| float | `meander_distance` | `0.6` | How far the river wanders sideways. *untested* |
| float | `min_noise_distance` | `32` | Smallest wavelength of the meander. *untested* |
| float | `max_noise_distance` | `256` | Largest wavelength of the meander. *untested* |
| int | `noise_iterations` | `2` | How many noise layers combine in the meander. *untested* |
| float | `fade_in_distance` | `256` | Length over which the source fades in. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `soft_noise_script` | *set in code* | The SoftNoise script class. *untested* |
| `catmull_rom_script` | *set in code* | The CatmullRom script class. *untested* |
| `tool_color` | `Color(0.0, 0.75, 1.0, 1.0)` | Colour of the tool's preview. *untested* |
| `min_square_length` | `16` | Smallest squared distance between points. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `activate()` | Called when the tool is selected; hides the editor cursor. *untested* |
| void | `deactivate()` | Called when the tool is left; cancels any river in progress. *untested* |
| void | `handle_input(event)` | Receives mouse events while the tool is active. *untested* |
| void | `update(delta)` | Per-frame update; reshapes the river toward the cursor. *untested* |
| void | `paint(mouse_pos)` | Adds a river point at the given position. (verified: live 2026-11-30) |
| void | `create_line(mouse_pos)` | Starts a new river line at the given position. *untested* |
| void | `create_segment(mouse_pos)` | Adds a segment ending at the given position. *untested* |
| void | `regenerate_noise()` | Picks a new meander pattern. *untested* |
| void | `resize_line(length)` | Adjusts the river to a new length. *untested* |
| void | `cancel()` | Drops the river in progress. (verified: live 2026-11-30) |
| void | `capture()` | Finishes the river and paints it into the map. *untested* |
| float | `perlin(x, y, detail)` | Returns a noise value for a point at a given detail level. *untested* |
| void | `set_size_callback(method)` | Sets the function called when the size changes. *untested* |
| void | `set_size(size)` | Sets the river width. *untested* |
| void | `size_up()` | Increases the width by one step. *untested* |
| void | `size_down()` | Decreases the width by one step. *untested* |
| void | `next_noise()` | Switches to the next meander pattern. *untested* |
| void | `previous_noise()` | Switches to the previous meander pattern. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
