# AreaCreatorDialog

The dialog for creating a detail map from a chosen rectangle of the current map.

Extends: [WindowDialog](https://docs.godotengine.org/en/3.0/classes/class_windowdialog.html) · Script: `scripts/ui/area_creator_dialog.gd`

## Description

The dialog for creating a detail map from a chosen rectangle of the current map. A mod can open it, drive its fields, or read the area the user picked.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `margin` (onready) | `$MarginContainer` | The margin container that holds the dialog contents. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `zoom` (onready) | `$MarginContainer/Main_Container/Zoom/Zoom_SpinBox` | The zoom spin box for the new map. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `resolution` (onready) | `$MarginContainer/Main_Container/Resolution` | The label showing the resolution the new map would have. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `include_checklist` (onready) | `$MarginContainer/Main_Container/Include_Checklist` | The container of include checkboxes. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `include_symbols` (onready) | `$MarginContainer/Main_Container/Include_Checklist/Symbols_C…` | The checkbox for including symbols. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `include_trees` (onready) | `$MarginContainer/Main_Container/Include_Checklist/Trees_Che…` | The checkbox for including trees. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `include_mountains` (onready) | `$MarginContainer/Main_Container/Include_Checklist/Mountains…` | The checkbox for including mountains. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `include_paths` (onready) | `$MarginContainer/Main_Container/Include_Checklist/Paths_Che…` | The checkbox for including paths. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `include_labels` (onready) | `$MarginContainer/Main_Container/Include_Checklist/Labels_Ch…` | The checkbox for including labels. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `create` (onready) | `$MarginContainer/Main_Container/Buttons/Create_Button` | The Create button. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `block_input` (onready) | `$Block_Input` | The overlay shown while the user is dragging out an area. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `x` (onready) | `$MarginContainer/Main_Container/Dimensions/SpinBox_X` | The spin box for the area's left edge. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `y` (onready) | `$MarginContainer/Main_Container/Dimensions/SpinBox_Y` | The spin box for the area's top edge. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `w` (onready) | `$MarginContainer/Main_Container/Dimensions/SpinBox_W` | The spin box for the area's width. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `h` (onready) | `$MarginContainer/Main_Container/Dimensions/SpinBox_H` | The spin box for the area's height. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `include_filters` | `{}` | Which kinds of map content are included in the new map. *untested* |
| bool | `selecting_area` | `false` | True while the user is picking an area on the map. *untested* |
| [Rect2](https://docs.godotengine.org/en/3.0/classes/class_rect2.html) | `selected_area` |  | The map rectangle currently chosen for the new map. *untested* |
| bool | `is_updating_area` | `false` | True while the dialog is refreshing its fields from the chosen area. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `begin_selection()` | Dims the dialog and lets the user drag out an area on the map. *untested* |
| void | `end_selection()` | Ends area picking and restores the dialog. *untested* |
| void | `on_select_area(area)` | Receives the area the user picked and fills in the fields. *untested* |
| void | `update_area(area)` | Sets the chosen area, clipped to the map, and refreshes the fields. *untested* |
| void | `update_resolution(value)` | Refreshes the resolution label for the given zoom value. *untested* |
| void | `sanitize_map()` | Prepares the open map before the new area map is built. *untested* |
| void | `resize(area)` | Resizes the map to the given area. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
