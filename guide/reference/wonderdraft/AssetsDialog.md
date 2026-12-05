# AssetsDialog

The dialog that lists the default and custom asset packs and lets the user switch them on or off for the open map.

Extends: [WindowDialog](https://docs.godotengine.org/en/3.0/classes/class_windowdialog.html) · Script: `scripts/ui/assets_dialog.gd`

## Description

The dialog that lists the default and custom asset packs and lets the user switch them on or off for the open map. A mod reads it to see which packs are available.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `tree` (onready) | `$Margins/Tree` | The tree listing asset packs and their checkboxes. *untested* |
| [Variant](https://docs.godotengine.org/en/3.0/classes/class_variant.html) | `default_symbols` |  | The symbol sets that ship with the game. *untested* |
| [Variant](https://docs.godotengine.org/en/3.0/classes/class_variant.html) | `default_not_symbols` |  | The default non-symbol sets, such as trees and mountains. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `default_packs` | `[]` | The names of the built-in asset packs. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `custom_packs` | `[]` | The names of the user's custom asset packs. *untested* |
| bool | `changed` | `false` | True when the user has changed the selection. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `create_tree()` | Builds the pack tree from the available packs. *untested* |
| void | `update_assets_selection()` | Applies the checked packs to the open map. *untested* |
| void | `create_tree_checkbox(tree_item, label, checked)` | Adds a checkbox row with the given label to a tree item. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
