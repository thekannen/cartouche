# NewMapDialog

The dialog for starting a new map: size, template, theme and asset packs.

Extends: [WindowDialog](https://docs.godotengine.org/en/3.0/classes/class_windowdialog.html) · Script: `scripts/ui/new_map_dialog.gd` · Node: `/root/Editor/New_Map_Dialog`

## Description

The dialog for starting a new map: size, template, theme and asset packs. A mod can set its fields or listen for load_finished.

## Signals

| Signal | Description |
| --- | --- |
| `load_finished()` | Emitted when the dialog has finished loading its options. *untested* |

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `width_box` (onready) | `$Margins/Tabs/Settings/Box/CenterContainer/HBoxContainer/Gr…` | The map width box. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `height_box` (onready) | `$Margins/Tabs/Settings/Box/CenterContainer/HBoxContainer/Gr…` | The map height box. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `linked_aspect` (onready) | `$Margins/Tabs/Settings/Box/CenterContainer/HBoxContainer/Li…` | The button that links width and height. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `template_options` (onready) | `$Margins/Tabs/Settings/Box/Template_Options` | The size template drop-down. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `landscape` (onready) | `$Margins/Tabs/Settings/Box/Template_Orientation/Landscape` | The landscape orientation button. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `portrait` (onready) | `$Margins/Tabs/Settings/Box/Template_Orientation/Portrait` | The portrait orientation button. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `theme_options` (onready) | `$Margins/Tabs/Settings/Box/Theme_Options` | The theme drop-down. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `tabs` (onready) | `$Margins/Tabs` | The tab container. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `asset_tree` (onready) | `$Margins/Tabs/Assets` | The tree of asset packs. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `default_theme` | `"Eastward"` | The theme name selected by default. *untested* |
| float | `aspect_ratio` | `1.0` | The width to height ratio kept while the link is on. *untested* |
| bool | `is_tree_created` | `false` | True once the asset pack tree has been built. *untested* |
| [Variant](https://docs.godotengine.org/en/3.0/classes/class_variant.html) | `default_symbols` |  | The symbol sets that ship with the game. *untested* |
| [Variant](https://docs.godotengine.org/en/3.0/classes/class_variant.html) | `default_not_symbols` |  | The default non-symbol sets. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `default_packs` | `[]` | The names of the built-in asset packs. *untested* |
| [Variant](https://docs.godotengine.org/en/3.0/classes/class_variant.html) | `included_default_packs` |  | The built-in packs chosen for the new map. *untested* |
| [Variant](https://docs.godotengine.org/en/3.0/classes/class_variant.html) | `excluded_default_packs` |  | The built-in packs left out of the new map. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `custom_packs` | `[]` | The names of the user's custom asset packs. *untested* |
| [Variant](https://docs.godotengine.org/en/3.0/classes/class_variant.html) | `included_custom_packs` |  | The custom packs chosen for the new map. *untested* |
| [Variant](https://docs.godotengine.org/en/3.0/classes/class_variant.html) | `excluded_custom_packs` |  | The custom packs left out of the new map. *untested* |
| bool | `block_update_aspect` | `false` | Stops size edits from changing the other dimension. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `templates` | *set in code* | The preset map sizes offered in the template list. *untested* |
| `link_texture` | *set in code* | The icon for the linked width and height toggle. *untested* |
| `unlink_texture` | *set in code* | The icon for the unlinked width and height toggle. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `create_tree()` | Builds the asset pack tree. *untested* |
| void | `update_custom_assets_selection()` | Refreshes the custom pack selection. *untested* |
| void | `save_excluded_to_config()` | Saves the excluded packs to the user's settings. *untested* |
| void | `create_tree_checkbox(tree_item, label, checked)` | Adds a checkbox row with the given label to a tree item. *untested* |
| void | `select_all(line_edit)` | Selects all text in the given line edit. *untested* |
| void | `update_aspect_ratio()` | Recomputes the stored aspect ratio from the current size. *untested* |
| void | `update_by_aspect(by_width = true)` | Updates one dimension from the other using the aspect ratio. *untested* |
| void | `update_orientation_buttons()` | Updates the orientation buttons to match the size. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
