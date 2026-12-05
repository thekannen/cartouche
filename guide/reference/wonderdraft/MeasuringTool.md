# MeasuringTool

The ruler: the user clicks points on the map and it shows the length, or the enclosed area, in pixels or in map scale units.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/tools/measuring_tool.gd`

## Description

The ruler: the user clicks points on the map and it shows the length, or the enclosed area, in pixels or in map scale units. A mod can read the result or set the options.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `points` | `[]` | The points placed so far. *untested* |
| bool | `is_adding_points` | `false` | True while a measurement is in progress. *untested* |
| float | `distance` | `0` | Total length of the measured line. *untested* |
| float | `area` | `0` | Area enclosed by the points when area mode is on. *untested* |
| float | `interval` | `0` | Spacing of the tick marks along the line. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `color` | `Color(1, 1, 1, 1)` | Colour of the measuring line. *untested* |
| bool | `use_scale` | `false` | Whether results use the map scale rather than pixels. *untested* |
| bool | `measure_area` | `false` | Whether the tool measures an enclosed area instead of a length. *untested* |
| [Label](https://docs.godotengine.org/en/3.0/classes/class_label.html) | `label` (onready) | `$Label` | The label that displays the result. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `activate()` | Called when the tool is selected; hides the editor cursor. *untested* |
| void | `deactivate()` | Called when the tool is left. *untested* |
| void | `handle_input(event)` | Receives mouse events while the tool is active. *untested* |
| void | `update(delta)` | Per-frame update; refreshes the line and the result. *untested* |
| void | `mark()` | Adds a point at the cursor. *untested* |
| void | `end()` | Finishes the current measurement. *untested* |
| void | `clear()` | Removes the measurement. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `get_target_position()` | Returns the position the next point would take. *untested* |
| void | `set_color(color)` | Sets the line colour. *untested* |
| void | `set_interval(value)` | Sets the tick spacing. *untested* |
| void | `set_use_scale(value)` | Switches between pixels and map scale units. *untested* |
| void | `set_measure_area(value)` | Switches between measuring length and area. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
