# Scale

One scale bar placed on the map, built from boxes, divider lines, numbers and a units label.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/tools/scale.gd`

## Description

One scale bar placed on the map, built from boxes, divider lines, numbers and a units label. A mod can restyle it or read its settings; ScaleCreator places it.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `colors` |  | The colours used for the bar's segments. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `size` |  | Overall size of the bar. *untested* |
| float | `line_width` |  | Thickness of the bar's lines. *untested* |
| int | `segments` |  | Number of segments. *untested* |
| float | `segment_distance` |  | Distance in map units one segment stands for. *untested* |
| int | `numbers_display` |  | Which of the numbers are shown. *untested* |
| [Font](https://docs.godotengine.org/en/3.0/classes/class_font.html) | `font` |  | Font for the numbers and units. *untested* |
| int | `font_size` |  | Size of the text. *untested* |
| float | `outline_width` |  | Thickness of the text outline. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `font_color` |  | Colour of the text. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `outline_color` |  | Colour of the text outline. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `units` |  | Text of the units label, such as miles. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `units_label` |  | The label showing the units. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `primary_boxes` |  | The bar's first-colour boxes. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `secondary_boxes` |  | The bar's second-colour boxes. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `lines` |  | The bar's divider lines. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `numbers` |  | The bar's number labels. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `recreate()` | Rebuilds the bar from its current settings. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `save()` | Returns the bar's settings for saving. *untested* |
| void | `create()` | Builds the bar's parts. *untested* |
| void | `create_box(x1, x2, y1, y2)` | Adds one coloured box to the bar. *untested* |
| void | `create_line()` | Adds the bar's outline. *untested* |
| void | `create_divider(x, y1, y2)` | Adds one divider line. *untested* |
| void | `create_numbers()` | Adds the number labels. *untested* |
| void | `create_number(x, y, width, text)` | Adds one number label. *untested* |
| void | `create_units()` | Adds the units label. *untested* |
| void | `set_color(index, color)` | Sets one of the bar's colours by index. *untested* |
| void | `set_line_width(value)` | Sets the line thickness. *untested* |
| void | `set_size(size)` | Sets the bar's size. *untested* |
| void | `set_segments(value)` | Sets the number of segments. *untested* |
| void | `set_segment_distance(value)` | Sets what distance one segment stands for. *untested* |
| void | `set_numbers_display(id)` | Chooses which numbers are shown. *untested* |
| void | `set_font(font)` | Sets the font. *untested* |
| void | `set_font_size(value)` | Sets the text size. *untested* |
| void | `set_font_color(color)` | Sets the text colour. *untested* |
| void | `set_outline_width(value)` | Sets the text outline thickness. *untested* |
| void | `set_outline_color(color)` | Sets the text outline colour. *untested* |
| void | `set_units(text)` | Sets the units text. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
