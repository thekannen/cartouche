# ScaleCreator

The tool that places the map's scale bar and holds the settings for it.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/tools/scale_creator.gd`

## Description

The tool that places the map's scale bar and holds the settings for it. A mod can save, restore or clear the bar, or change the settings its panel offers.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Scale](Scale.md) | `instance` |  | The scale bar currently on the map, or null. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `size` | `Vector2(256, 16)` | Size of the bar. *untested* |
| int | `segments` | `5` | Number of segments. *untested* |
| float | `segment_distance` | `100` | Distance in map units one segment stands for. *untested* |
| float | `line_width` | `3` | Thickness of the bar's lines. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `colors` | `[ Color(0, 0, 0, 1), Color(1, 1, 1, 1), Color(0, 0, 0, 1) ]` | Colours used for the bar. *untested* |
| int | `numbers_display` | `3` | Which of the numbers are shown. *untested* |
| [Font](https://docs.godotengine.org/en/3.0/classes/class_font.html) | `font` |  | Font for the text. *untested* |
| int | `font_size` | `16` | Size of the text. *untested* |
| float | `outline_width` | `2` | Thickness of the text outline. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `font_color` | `Color(1, 1, 1, 1)` | Colour of the text. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `outline_color` | `Color(0, 0, 0, 1)` | Colour of the text outline. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `units` | `"Miles"` | Units text, such as miles. *untested* |
| bool | `pressed` |  | True while the mouse button is held for dragging the bar. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `prev_position` |  | Cursor position at the previous drag step. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `Scale` | *set in code* | The Scale script class. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `activate()` | Called when the tool is selected. *untested* |
| void | `deactivate()` | Called when the tool is left. *untested* |
| void | `create()` | Places a scale bar with the current settings. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `save()` | Returns the bar's settings for saving, or null when there is none. (verified: live 2026-11-30) |
| void | `load_data(data)` | Places a bar from saved settings. (verified: live 2026-11-30) |
| void | `handle_input(event)` | Receives input events while the tool is active. *untested* |
| void | `update(delta)` | Per-frame update while the tool is active. *untested* |
| void | `clear()` | Removes the scale bar. (verified: live 2026-11-30) |
| void | `on_window_resize_begin()` | Called when the window starts resizing. *untested* |
| void | `on_window_resize_end()` | Called when the window finishes resizing. *untested* |
| void | `set_color(index, color)` | Sets one of the bar's colours by index. *untested* |
| void | `set_width(value)` | Sets the bar's width. *untested* |
| void | `set_height(value)` | Sets the bar's height. *untested* |
| void | `set_segments(value)` | Sets the number of segments. *untested* |
| void | `set_line_width(value)` | Sets the line thickness. *untested* |
| void | `set_segment_distance(value)` | Sets what distance one segment stands for. *untested* |
| void | `set_numbers_display(id)` | Chooses which numbers are shown. *untested* |
| void | `set_font(font)` | Sets the font. *untested* |
| void | `set_font_size(value)` | Sets the text size. *untested* |
| void | `set_font_color(color)` | Sets the text colour. *untested* |
| void | `set_outline_width(value)` | Sets the text outline thickness. *untested* |
| void | `set_outline_color(color)` | Sets the text outline colour. *untested* |
| void | `set_units(text)` | Sets the units text. *untested* |
| float | `get_width_per_unit()` | Returns how wide one unit is on the bar. *untested* |
| void | `resize(scale)` | Rescales the bar when the map is resized. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
