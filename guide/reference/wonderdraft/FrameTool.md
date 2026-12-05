# FrameTool

Controls the decorative frame drawn around the edge of the map.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/tools/frame_tool.gd`

## Description

Controls the decorative frame drawn around the edge of the map. A mod uses it to turn the frame on or off, or to choose its texture, size and tint.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `texture` |  | Name of the frame texture in use. *untested* |
| float | `size` | `1` | Current frame scale. *untested* |
| float | `max_size` | `2` | Largest allowed frame scale. *untested* |
| float | `min_size` | `0.25` | Smallest allowed frame scale. *untested* |
| float | `size_step` | `0.01` | Amount one size_up or size_down call changes the scale. *untested* |
| [FuncRef](https://docs.godotengine.org/en/3.0/classes/class_funcref.html) | `size_callback` |  | Function called with the new size after size_up or size_down. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `activate()` | Called when the tool is selected. *untested* |
| void | `deactivate()` | Called when the tool is left. *untested* |
| void | `reset()` | Returns the frame to its default state. *untested* |
| void | `resize(scale)` | Rescales the frame when the map is resized. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `save()` | Returns the frame settings (enabled, texture, size, tint) for saving. (verified: live 2026-11-30) |
| void | `load_data(data)` | Applies saved frame settings; the frame appears immediately. (verified: live 2026-11-30) |
| void | `handle_input(event)` | Receives input events while the tool is active. *untested* |
| void | `update(delta)` | Per-frame update while the tool is active. *untested* |
| void | `set_enabled(value)` | Shows or hides the frame. *untested* |
| void | `set_size(value)` | Sets the frame scale. *untested* |
| void | `set_size_callback(method)` | Sets the function called when the size changes. *untested* |
| void | `size_up()` | Increases the frame scale by one step, up to the maximum. *untested* |
| void | `size_down()` | Decreases the frame scale by one step, down to the minimum. *untested* |
| void | `set_texture(texture)` | Chooses the frame texture by name. *untested* |
| void | `set_tint(tint)` | Sets the frame colour. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
