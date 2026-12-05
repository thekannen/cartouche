# PathV2

A drawn path on the map: a textured, wobbly line made from a list of points.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/objects/path_v2.gd`

## Description

A drawn path on the map: a textured, wobbly line made from a list of points. Path nodes live under the map's Paths layer, and a mod reads or edits their points, colour, width and style, or saves and reloads them as dictionaries.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `points` |  | The path's control points, in the node's local space. *untested* |
| [Line2D](https://docs.godotengine.org/en/3.0/classes/class_line2d.html) | `line` |  | The child line that draws the path. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `color` |  | The path's colour. *untested* |
| float | `roughness` |  | How much the path wobbles away from a straight line. *untested* |
| [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) | `widget` |  | The child that draws point handles when the path is being edited. *untested* |
| [Rect2](https://docs.godotengine.org/en/3.0/classes/class_rect2.html) | `rect` |  | The bounding box of the control points. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `rect_points` |  | The four corners of the bounding box. *untested* |
| [SoftNoise](SoftNoise.md) | `noise` |  | The noise source that drives the wobble. *untested* |
| int | `noise_seed` |  | The seed that makes the wobble repeatable. *untested* |
| float | `noise_factor` |  | A scale for the wobble, derived from the path's width. *untested* |
| bool | `straight` | `false` | When true the path is drawn as plain straight segments with no wobble. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `Widget` | *set in code* | Preloaded script for the point-handle widget. *untested* |
| `soft_noise_script` | *set in code* | Preloaded script for the noise class. *untested* |
| `catmull_rom_script` | *set in code* | Preloaded script for the spline helper. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `save()` | Returns the path as a save-format dictionary. *untested* |
| void | `load(data)` | Rebuilds the path from a save-format dictionary. *untested* |
| bool | `is_selected()` | Returns true when this is the only path selected for point editing. *untested* |
| bool | `is_highlighted()` | Returns true when the pointer is hovering over this path in the Move Paths tool. *untested* |
| int | `get_selected_point()` | Returns the index of the control point under the pointer, or -1. *untested* |
| void | `update_points()` | Rebuilds the drawn line and bounding box after the points change. *untested* |
| void | `set_points(value)` | Setter for points; stores the array without redrawing. *untested* |
| void | `add_point(position)` | Appends a control point at a world position. *untested* |
| void | `remove_point(index)` | Removes the control point at an index. *untested* |
| void | `remove_last_point()` | Removes the final control point. *untested* |
| void | `insert(index)` | Inserts a control point at the pointer's position before the given index. *untested* |
| void | `move_last_point()` | Moves the final control point to follow the pointer. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `get_snap_angle_target()` | Returns the pointer position, snapped to fixed angles when the snap keys are held. *untested* |
| void | `move_point(index, delta)` | Moves one control point by an offset. *untested* |
| void | `resize(value)` | Scales the path's position and points by a factor, as when the map is resized. *untested* |
| [Rect2](https://docs.godotengine.org/en/3.0/classes/class_rect2.html) | `get_aabb()` | Returns the box that contains all control points. *untested* |
| void | `set_color(value)` | Sets the path's colour and refreshes it. *untested* |
| void | `update_color()` | Applies the stored colour to the line. *untested* |
| void | `set_width(width)` | Sets the line width. *untested* |
| void | `set_style(style)` | Sets the line's texture from a texture object. *untested* |
| void | `set_style_by_path(path)` | Sets the style from a texture resource path found in the global path styles. *untested* |
| int | `get_closest_point()` | Returns the index of the segment nearest the pointer, or -1 if none is close. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `subdivide(points, distance)` | Returns a copy of the points with long segments split into shorter ones. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `smooth_line_chaikin(points, tension, iterations, loop)` | Returns a rounded version of a point list using corner cutting. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `noisify(points)` | Returns a point list with the wobble applied sideways. *untested* |
| float | `perlin(x, y, detail)` | Returns a noise value used for the wobble at a position and detail level. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
