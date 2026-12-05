# DrawPath

The path drawing tool and the owner of every path on the map.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/tools/draw_path.gd` · Node: `/root/Editor/VBoxContainer/HBoxContainer/Map_Container/Viewport/Canvas/Path_Tools/Draw_Path`

## Description

The path drawing tool and the owner of every path on the map. It holds the colour, style, width and roughness that new paths start with, and creates, loads and saves paths. Mods use it to add paths from save-format records or to restyle the selected paths.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Canvas](Canvas.md) | `canvas` (onready) | `$"../../../Canvas"` | The map canvas. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `paths` (onready) | `$"../../Paths"` | The node that holds every path. *untested* |
| [Cursor](Cursor.md) | `cursor` (onready) | `$"../../Cursor"` | The shared cursor. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `color_picker` (onready) | *set at start-up* | The colour button in the path panel. *untested* |
| [Line2D](https://docs.godotengine.org/en/3.0/classes/class_line2d.html) | `line` |  | The older-format line being drawn, if any. *untested* |
| [PathV2](PathV2.md) | `path` |  | The path currently being drawn, if any. *untested* |
| [CatmullRom](CatmullRom.md) | `spline` |  | The curve helper used to smooth drawn paths. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `noise_seeds` | `[]` | The candidate noise seeds for the path being drawn. *untested* |
| int | `noise_index` |  | Which candidate seed is in use. *untested* |
| int | `segments` |  | The segment count of the older-format line. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `pivot` |  | The anchor point of the current segment of the older-format line. *untested* |
| int | `pivot_index` |  | The point index of that anchor. *untested* |
| [SoftNoise](SoftNoise.md) | `noise` |  | The noise that gives the path its hand-drawn wobble. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `prev_direction` |  | The direction of the previous segment of the older-format line. *untested* |
| int | `prev_segment_points` |  | The point count of the previous segment. *untested* |
| float | `start_size` | `4` | The path width at its start. *untested* |
| float | `end_size` | `4` | The path width at its end. *untested* |
| float | `max_size` | `64` | The largest allowed path width. *untested* |
| float | `min_size` | `1.5` | The smallest allowed path width. *untested* |
| float | `size_step` | `0.5` | How much one step changes the path width. *untested* |
| float | `roughness` | `1` | How much hand-drawn wobble new paths get. *untested* |
| float | `start_tangent_length` | `16` | The start tangent length of the older-format line. *untested* |
| float | `end_tangent_length` | `16` | The end tangent length of the older-format line. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `color` | `Color(0.306, 0.11, 0.02, 1.0)` | The colour new paths use. *untested* |
| [Texture](https://docs.godotengine.org/en/3.0/classes/class_texture.html) | `style` |  | The texture style new paths use. *untested* |
| [FuncRef](https://docs.godotengine.org/en/3.0/classes/class_funcref.html) | `size_callback` |  | Called with the new width whenever it changes. *untested* |
| bool | `draw_in_front` | `false` | True when new paths are drawn in front of symbols. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `pre_color_data` |  | The selected paths as they were before a colour edit began. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `old_size_data` |  | The selected paths as they were before a width edit began. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `Common` | *set in code* | The shared helper script. *untested* |
| `Path` | *set in code* | The path script this tool creates. *untested* |
| `soft_noise_script` | *set in code* | The noise script used for path wobble. *untested* |
| `catmull_rom_script` | *set in code* | The curve script used to smooth paths. *untested* |
| `min_square_length` | `16` | The squared distance the pointer must move before another point is added. *untested* |
| `front_z_distance` | `999` | The layer index used for paths drawn in front. *untested* |
| `draw_in_front_meta` | `"draw_in_front"` | The metadata key that marks a path as drawn in front. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `reset()` | Sets the path panel's colour button to the tool's colour. *untested* |
| void | `activate()` | Called when the tool becomes the current tool. *untested* |
| void | `deactivate()` | Called when another tool replaces this one; abandons any unfinished path. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `save_paths()` | Returns every path as save records. *untested* |
| void | `load_paths(paths)` | Creates paths from a list of save records. *untested* |
| void | `load_path(path)` | Creates one path from a save-format record. Records no undo step. (verified: live 2026-11-30) |
| bool | `is_in_front(path)` | Returns whether a path is marked as drawn in front. *untested* |
| void | `set_path_z(path)` | Sets a path's layer from its in-front mark. *untested* |
| void | `scale_all(value)` | Scales every path by a factor. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `get_move_selection()` | Returns the paths selected in the path move tool. *untested* |
| void | `set_color(color)` | Sets the colour for new paths and for the selected paths. *untested* |
| void | `pre_popup_color()` | Remembers the selected paths before a colour edit, so it can be undone. *untested* |
| void | `post_popup_color()` | Records the colour edit as one undo step. *untested* |
| void | `set_style(style)` | Sets the texture style for new paths and for the selected paths. *untested* |
| void | `set_size_callback(method)` | Registers a function to call when the path width changes. *untested* |
| void | `set_size(size)` | Sets the path width for new paths and for the selected paths. *untested* |
| void | `confirm_size(size)` | Records a finished width edit as one undo step. *untested* |
| void | `set_roughness(roughness)` | Sets the wobble for new paths and for the path being drawn. *untested* |
| void | `set_draw_in_front(value)` | Sets whether new and selected paths are drawn in front of symbols. *untested* |
| void | `replace_all_path_color()` | Recolours every path on the map with the current colour. *untested* |
| void | `handle_input(event)` | Receives mouse events while this tool is current. *untested* |
| void | `update(delta)` | Called every frame while this tool is current. *untested* |
| void | `update_path_v1(straight)` | Updates the older-format line being drawn. *untested* |
| void | `update_path_v2(straight)` | Updates the path being drawn. *untested* |
| void | `paint_v1(mouse_pos)` | Adds a point to the older-format line at a position. *untested* |
| void | `paint_v2(mouse_pos)` | Starts a path or adds a point to it at a position. *untested* |
| [PathV2](PathV2.md) | `create_path(position)` | Starts a new path at a position and returns it. *untested* |
| void | `create_line(mouse_pos)` | Starts a new older-format line at a position. *untested* |
| void | `create_segment(mouse_pos)` | Starts a new segment of the older-format line at a position. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `get_snap_angle_target()` | Returns the pointer position, snapped to a fixed angle when the snap keys are held. *untested* |
| void | `regenerate_noise()` | Prepares fresh noise seeds for the next path. *untested* |
| void | `resize_line(length)` | Changes the point count of the older-format line. *untested* |
| void | `finish()` | Ends the path being drawn and records it as one undo step. *untested* |
| void | `cancel()` | Abandons the path being drawn and removes it. (verified: live 2026-11-30) |
| float | `perlin(x, y, detail)` | Returns a noise value for a point at a given detail level. *untested* |
| void | `size_up()` | Makes new paths one step wider. *untested* |
| void | `size_down()` | Makes new paths one step narrower. *untested* |
| void | `next_noise()` | Switches to the next noise seed, changing the wobble of the path being drawn. *untested* |
| void | `previous_noise()` | Switches to the previous noise seed, changing the wobble of the path being drawn. *untested* |

## Notes

Tutorials: [Labels, paths and regions](../../tutorials/labels-paths-regions.md).

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
