# MoveSpritePanel

The side panel for the select and move tool for symbols, trees and mountains.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/move_sprite_panel.gd`

## Description

The side panel for the select and move tool for symbols, trees and mountains. It filters what can be picked, changes the layer, merges, overrides the scale and recolours custom-colour symbols for the current selection.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `filter_all` (onready) | `$Filter_All_CheckBox` | The checkbox that toggles every layer filter at once. *untested* |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `filter_symbols` (onready) | `$Filter_Symbols_CheckBox` | The checkbox that includes symbols. *untested* |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `filter_trees` (onready) | `$Filter_Trees_CheckBox` | The checkbox that includes trees. *untested* |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `filter_mountains` (onready) | `$Filter_Mountains_CheckBox` | The checkbox that includes mountains. *untested* |
| [Label](https://docs.godotengine.org/en/3.0/classes/class_label.html) | `layer_label` (onready) | `$Layer_Label` | The label above the layer list. *untested* |
| [ItemList](https://docs.godotengine.org/en/3.0/classes/class_itemlist.html) | `layers` (onready) | `$Layer_List` | The list of symbol layers for the selection. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `merge` (onready) | `$Merge_Button` | The button that merges the selected sprites. *untested* |
| [SpinBox](https://docs.godotengine.org/en/3.0/classes/class_spinbox.html) | `override_scale_box` (onready) | `$Override_Scale_Container/Override_Scale_SpinBox` | The box for the scale to apply to the selection. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `override_scale_button` (onready) | `$Override_Scale_Container/Override_Scale_Button` | The button that applies the override scale. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `custom_colors_anchor` (onready) | `$Custom_Colors` | The section that holds the custom colour pickers. *untested* |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `custom_colors_r` (onready) | `$Custom_Colors/Custom_Colors_Container/ColorPickerButton_R` | The picker for the red custom colour. *untested* |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `custom_colors_g` (onready) | `$Custom_Colors/Custom_Colors_Container/ColorPickerButton_G` | The picker for the green custom colour. *untested* |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `custom_colors_b` (onready) | `$Custom_Colors/Custom_Colors_Container/ColorPickerButton_B` | The picker for the blue custom colour. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Fills the layer list and wires the custom colour pickers. *untested* |
| void | `on_show()` | Resets the panel to its no-selection look when the tool is shown. *untested* |
| void | `update_from_toggles()` | Sends the layer filter checkboxes to the move tool. *untested* |
| void | `update_from_tool(selection)` | Updates the layer list, custom colours and buttons to match an array of selected sprites. *untested* |
| void | `on_custom_colors_changed()` | Records the custom colour change on the move tool when a picker closes. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
