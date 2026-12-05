# ResizeMapDialog

The dialog for changing the map's size, with an anchor grid and a choice between scaling and extending.

Extends: [WindowDialog](https://docs.godotengine.org/en/3.0/classes/class_windowdialog.html) · Script: `scripts/ui/resize_map_dialog.gd`

## Description

The dialog for changing the map's size, with an anchor grid and a choice between scaling and extending. A mod can read its limits or call its resize helpers.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `width_box` (onready) | `$MarginContainer/VBoxContainer/CenterContainer/HBoxContaine…` | The new width box. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `height_box` (onready) | `$MarginContainer/VBoxContainer/CenterContainer/HBoxContaine…` | The new height box. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `linked_aspect` (onready) | `$MarginContainer/VBoxContainer/CenterContainer/HBoxContaine…` | The button that links width and height. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `anchor_container` (onready) | `$MarginContainer/VBoxContainer/CenterContainer2/Anchor_Cont…` | The grid of anchor buttons. *untested* |
| Variant | `scale_map` (onready) | `$MarginContainer/VBoxContainer/Scale_Map_CheckButton` | Resizes the map and scales its contents; also names the scale option control. *untested* |
| float | `aspect_ratio` | `1.0` | The width to height ratio kept while the link is on. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `anchor_button_map` | `[[null, null, null], [null, null, null], [null, null, null]]` | The anchor buttons arranged in a grid. *untested* |
| int | `anchor_index` | `4` | The selected anchor cell. *untested* |
| bool | `is_editing` | `false` | True while the dialog is changing its own fields. *untested* |
| int | `MAX_SIZE` | `8192` | The largest map side the dialog accepts. *untested* |
| int | `MIN_SIZE` | `512` | The smallest map side the dialog accepts. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `arrow_n` | *set in code* | The north arrow icon. *untested* |
| `arrow_s` | *set in code* | The south arrow icon. *untested* |
| `arrow_e` | *set in code* | The east arrow icon. *untested* |
| `arrow_w` | *set in code* | The west arrow icon. *untested* |
| `map_anchor` | *set in code* | The icon for the anchor cell. *untested* |
| `link_texture` | *set in code* | The icon for the linked width and height toggle. *untested* |
| `unlink_texture` | *set in code* | The icon for the unlinked width and height toggle. *untested* |
| `anchor_icon_map` | `[[null, arrow_n, null], [arrow_w, map_anchor, arrow_e], [nu…` | The icons for the nine anchor cells. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `disable_anchor(value)` | Enables or disables the anchor grid. *untested* |
| void | `update_anchor(button)` | Moves the anchor to the given button. *untested* |
| void | `select_all(line_edit)` | Selects all text in the given line edit. *untested* |
| void | `scale_map()` | Resizes the map and scales its contents; also names the scale option control. *untested* |
| void | `extend_map()` | Resizes the map without scaling its contents. *untested* |
| void | `sanitize_map()` | Prepares the open map before resizing. *untested* |
| void | `update_aspect_ratio()` | Recomputes the stored aspect ratio from the current size. *untested* |
| void | `update_by_aspect(by_width = true)` | Updates one dimension from the other using the aspect ratio. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
