# GroundColorButton

A colour swatch in the ground and water colour palettes.

Extends: [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) · Script: `scripts/ui/ground_color_button.gd`

## Description

A colour swatch in the ground and water colour palettes. Choosing it sets the brush colour, and its right-click menu changes, names or removes the colour; swatches can also be dragged to reorder them.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Label](https://docs.godotengine.org/en/3.0/classes/class_label.html) | `label` (onready) | `$Label` | The name label drawn on the swatch. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `panel` |  | The palette panel that owns this swatch. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `color` |  | The colour this swatch stands for. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `color_name` |  | The name shown on the swatch. *untested* |
| [PopupMenu](https://docs.godotengine.org/en/3.0/classes/class_popupmenu.html) | `context_menu` |  | The right-click menu with Change Color, Name Color and Remove. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `set_color(color, show_warnings = true)` | Sets the swatch colour, its tooltip and label contrast, optionally warning when the colour is nearly transparent. *untested* |
| void | `set_name(name)` | Sets the name shown on the swatch. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `get_color_name()` | Returns the name shown on the swatch. *untested* |
| void | `change_color(color)` | Changes the swatch colour and, if the swatch is selected, the brush colour too. *untested* |
| void | `change_name(name)` | Changes the swatch name. *untested* |
| void | `on_context_menu_pressed(index)` | Handles a choice from the right-click menu by its index. *untested* |
| [Variant](https://docs.godotengine.org/en/3.0/classes/class_variant.html) | `get_drag_data(pos)` | Starts a drag so the swatch can be moved within the palette. *untested* |
| bool | `can_drop_data(pos, data)` | Returns whether the dragged data is a swatch that may be dropped here. *untested* |
| void | `drop_data(pos, data)` | Passes a dropped swatch to the palette's container to reorder it. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
