# Territory

A region outline with a translucent fill, drawn from a list of points with optional corner smoothing.

Extends: [Plexigon2D](../engine-classes.md#plexigon2d) · Script: `scripts/objects/territory.gd`

## Description

A region outline with a translucent fill, drawn from a list of points with optional corner smoothing. It extends Plexigon2D and lives under the map's Territories layer; mods read or edit its points, colour and style.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `points` |  | The region's corner points, in the node's local space. *untested* |
| float | `smoothing` | `0.2` | How strongly the corners are rounded; 0 draws them sharp. *untested* |
| [Line2D](https://docs.godotengine.org/en/3.0/classes/class_line2d.html) | `line` |  | The child line that draws the border. *untested* |
| [TerritoryWidget](TerritoryWidget.md) | `widget` |  | The child that draws point handles during editing. *untested* |
| [Rect2](https://docs.godotengine.org/en/3.0/classes/class_rect2.html) | `rect` |  | The bounding box of the points. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `rect_points` |  | The four corners of the bounding box. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `Widget` | *set in code* | Preloaded script for the handle widget. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| bool | `is_selected()` | Returns true when the territory tool has this region selected. *untested* |
| bool | `is_highlighted()` | Returns true when the pointer is hovering over this region. *untested* |
| int | `get_selected_point()` | Returns the index of the point under the pointer, or -1. *untested* |
| void | `update_points(close)` | Redraws the fill and border from the points; the argument says whether the outline is closed. *untested* |
| void | `set_points(value)` | Setter for points; stores the array without redrawing. *untested* |
| void | `add_point()` | Appends a point at the pointer's position. *untested* |
| void | `remove_point(index)` | Removes the point at an index and redraws. *untested* |
| void | `insert(index)` | Inserts a point at the pointer's position before the given index. *untested* |
| void | `move_last_point()` | Moves the final point to follow the pointer. *untested* |
| void | `move_point(index, delta)` | Moves one point by an offset and redraws. *untested* |
| void | `resize(value)` | Scales the region's position and points by a factor. *untested* |
| void | `set_color_alpha(value, alpha)` | Sets the fill colour and its opacity together. *untested* |
| void | `set_color(value)` | Sets the region's colour. *untested* |
| void | `set_alpha(alpha)` | Sets the fill opacity. *untested* |
| void | `update_color()` | Applies the stored colour and opacity to the border and fill. *untested* |
| void | `set_width(width)` | Sets the border width. *untested* |
| void | `set_style(style)` | Sets the border texture from a texture object. *untested* |
| void | `set_style_by_path(path)` | Sets the border style from a texture resource path found in the global border styles. *untested* |
| int | `get_closest_point()` | Returns the index of the edge nearest the pointer, or -1 if none is close. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `smooth_line_chaikin(points, tension, iterations, loop)` | Returns a rounded version of a point list using corner cutting. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
