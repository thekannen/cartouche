# TraceTool

The tool that shows a reference image over the map for tracing.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/tools/trace_tool.gd` · Node: `/root/Editor/VBoxContainer/HBoxContainer/Map_Container/Viewport/Canvas/Overlay_Tools/Trace_Tool`

## Description

The tool that shows a reference image over the map for tracing. It sets the image, its opacity, blend mode, size, rotation and sort order, and saves and restores those settings with the map.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Sprite](https://docs.godotengine.org/en/3.0/classes/class_sprite.html) | `trace_image` (onready) | `$"../../Overlay/Trace_Image"` | The sprite that shows the reference image. *untested* |
| bool | `pressed` |  | True while the image is being dragged. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `prev_position` |  | The image's position when the drag began. *untested* |
| float | `size` | `1.0` | The image's scale. *untested* |
| float | `min_size` | `0.1` | The smallest allowed scale. *untested* |
| float | `max_size` | `4.0` | The largest allowed scale. *untested* |
| float | `size_step` | `0.05` | The scale change for one step. *untested* |
| [FuncRef](https://docs.godotengine.org/en/3.0/classes/class_funcref.html) | `size_callback` |  | Called with the new scale when it changes. *untested* |
| int | `shader_id` | `0` | The number of the blend mode in use. *untested* |
| int | `sorting` | `3000` | The draw order the image is given. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `activate()` | Hides the map cursor when the tool is chosen. *untested* |
| void | `deactivate()` | Called when another tool is chosen; does nothing here. *untested* |
| void | `load_data(data)` | Restores the image and its settings from a save dictionary. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `save()` | Returns the image and its settings as a save dictionary, or null when there is no image. (verified: live 2026-11-30) |
| void | `set_file(path)` | Loads an image file as the reference image, centred on the map; null clears it. (verified: live 2026-11-30) |
| void | `set_opacity(value)` | Sets the image's opacity. *untested* |
| void | `set_shader(ID)` | Sets the image's blend mode by number. *untested* |
| void | `resize(scale)` | Scales the image's position and size after a map resize. *untested* |
| void | `handle_input(event)` | Handles dragging, wheel resizing and rotation of the image. *untested* |
| void | `update(delta)` | Per-frame update that keeps the image visible and handles size keys. *untested* |
| void | `setup_export()` | Shows or hides the image according to the export options. *untested* |
| void | `revert_export()` | Called after an export; does nothing here. *untested* |
| void | `set_size_callback(method)` | Sets the function called when the scale changes. *untested* |
| void | `set_size(size)` | Sets the image's scale. *untested* |
| void | `size_up()` | Enlarges the image by one step. *untested* |
| void | `size_down()` | Shrinks the image by one step. *untested* |
| void | `change_rotation(angle)` | Turns the image by an angle in degrees. *untested* |
| void | `set_rotation(angle)` | Sets the image's rotation in degrees. *untested* |
| void | `set_sorting(value)` | Sets the image's draw order. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
