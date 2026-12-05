# Windrose

One compass rose placed on the map, drawn as lines, circles and a fade.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/tools/windrose.gd`

## Description

One compass rose placed on the map, drawn as lines, circles and a fade. WindroseTool creates it; a mod can restyle it or read its settings.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `color` |  | Colour of the rose. *untested* |
| [Gradient](https://docs.godotengine.org/en/3.0/classes/class_gradient.html) | `gradient` |  | Gradient used for the fading line ends. *untested* |
| float | `line_width` |  | Thickness of the lines. *untested* |
| int | `circles` |  | Number of circles. *untested* |
| int | `divisions` |  | Number of compass directions. *untested* |
| bool | `fade_out` |  | Whether the lines fade toward their tips. *untested* |
| float | `inner_radius` |  | Radius where the lines start. *untested* |
| float | `outer_radius` |  | Radius where the lines end. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `recreate(color, gradient, divisions, line_width, circles, inner_radius, outer_radius, fade_out)` | Rebuilds the rose with new settings. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `save()` | Returns the rose's settings for saving. *untested* |
| void | `create()` | Builds the rose's lines and circles. *untested* |
| void | `create_line(windline)` | Builds one of the rose's lines. *untested* |
| void | `highlight(value)` | Turns the selection highlight on or off. *untested* |
| void | `change_windrose_color(color)` | Changes the rose's colour. *untested* |
| bool | `intersects_point(point)` | Returns whether a point lies on the rose. *untested* |
| void | `scale(value)` | Scales the rose by a factor. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
