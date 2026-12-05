# LabelTool

The label tool and the container for every label on the map.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/tools/label_tool.gd` · Node: `/root/Editor/VBoxContainer/HBoxContainer/Map_Container/Viewport/Canvas/Labels`

## Description

The label tool and the container for every label on the map. It holds the style settings that new labels start with, tracks the label being edited, and creates, loads and saves labels. Mods use it to add labels and change label styling.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Canvas](Canvas.md) | `canvas` (onready) | `$"../../Canvas"` | The map canvas. *untested* |
| [Cursor](Cursor.md) | `cursor` (onready) | `$"../Cursor"` | The shared cursor. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `instance` |  | The label currently being edited, if any. *untested* |
| [Font](https://docs.godotengine.org/en/3.0/classes/class_font.html) | `font` |  | The font new labels use. *untested* |
| int | `size` |  | The font size new labels use. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `color` |  | The text colour new labels use. *untested* |
| int | `outline_size` |  | The outline thickness new labels use. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `outline_color` |  | The outline colour new labels use. *untested* |
| int | `glow_size` |  | The glow size new labels use. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `glow_color` |  | The glow colour new labels use. *untested* |
| int | `align` | `LabelEdit.ALIGN_CENTER` | The text alignment new labels use. *untested* |
| float | `curvature` |  | The text curvature new labels use. *untested* |
| int | `extra_spacing_char` | `0` | The extra spacing between letters that new labels use. *untested* |
| bool | `active` |  | True while this is the current tool. *untested* |
| bool | `pre_resize_visibility` |  | Whether the labels were visible before a window resize began. *untested* |
| bool | `sharpen` | `false` | True when labels use the sharper text rendering. *untested* |
| int | `custom_z_index` | `0` | The layer index used when a custom layer is enabled. *untested* |
| bool | `custom_z_index_enabled` | `false` | True when new labels go on the chosen layer instead of the automatic one. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `Common` | *set in code* | The shared helper script. *untested* |
| `label` | *set in code* | The scene that new labels are created from. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `activate()` | Called when the tool becomes the current tool. *untested* |
| void | `deactivate()` | Called when another tool replaces this one. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `save_labels()` | Returns every label as save records. *untested* |
| void | `load_labels(labels)` | Creates labels from a list of save records. *untested* |
| void | `delete()` | Deletes the label being edited. *untested* |
| void | `on_new_label_focus(instance)` | Called when a label gains focus, to make it the one being edited. *untested* |
| void | `on_window_resize_begin()` | Hides the labels while the window is being resized. *untested* |
| void | `on_window_resize_end()` | Shows the labels again after the window resize ends. *untested* |
| void | `setup_export()` | Hides the edit handles before the map is exported. *untested* |
| void | `revert_export()` | Restores the edit handles after export. *untested* |
| void | `set_font(font)` | Sets the font for the current label and for new labels. *untested* |
| void | `set_text(text)` | Sets the text of the label being edited. (verified: live 2026-11-30) |
| void | `set_size(size)` | Sets the font size for the current label and for new labels. (verified: live 2026-11-30) |
| void | `set_color(color)` | Sets the text colour for the current label and for new labels. (verified: live 2026-11-30) |
| void | `set_outline_size(size)` | Sets the outline thickness for the current label and for new labels. *untested* |
| void | `set_outline_color(color)` | Sets the outline colour for the current label and for new labels. *untested* |
| void | `set_glow_size(size)` | Sets the glow size for the current label and for new labels. *untested* |
| void | `set_glow_color(color)` | Sets the glow colour for the current label and for new labels. *untested* |
| void | `set_align(value)` | Sets the text alignment for the current label and for new labels. *untested* |
| void | `set_curvature(value)` | Sets the text curvature for the current label and for new labels. *untested* |
| void | `set_letter_spacing(spacing)` | Sets the extra spacing between letters for the current label and for new labels. *untested* |
| void | `handle_input(event)` | Receives mouse events while this tool is current. *untested* |
| void | `update(delta)` | Called every frame while this tool is current. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `create_label(position)` | Creates a new label centred on a map position and makes it the one being edited. (verified: live 2026-11-30) |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `load_label(data)` | Creates one label from a save record and returns it. *untested* |
| void | `resume_focus()` | Gives keyboard focus back to the label being edited. *untested* |
| void | `scale_labels(scale)` | Scales every label by a factor. *untested* |
| void | `set_sharpen(value)` | Turns the sharper text rendering on or off for all labels. *untested* |
| void | `set_z_index(value)` | Sets the layer index for new labels and the one being edited. *untested* |
| int | `get_z_index()` | Returns the layer index new labels will use. *untested* |

## Notes

Tutorials: [Labels, paths and regions](../../tutorials/labels-paths-regions.md).

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
