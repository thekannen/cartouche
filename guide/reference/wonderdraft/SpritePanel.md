# SpritePanel

The side panel for placing symbols, trees and mountains: the picker grid, scale, rotation, set filter, search, layer, custom colours and spray options.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/sprite_panel.gd`

## Description

The side panel for placing symbols, trees and mountains: the picker grid, scale, rotation, set filter, search, layer, custom colours and spray options. A mod can switch the type or set, step through sprites or change the custom colours.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `button_template` (onready) | `$Sprite_Button` | The picker button that is copied for each sprite. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `symbol_scale` (onready) | `$Spin_Slider` | The symbol scale slider, in percent. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `lock_symbol_scale` (onready) | `$Symbol_Scale_Box/Lock_Button` | The button that locks the scale against changes. *untested* |
| [OptionButton](https://docs.godotengine.org/en/3.0/classes/class_optionbutton.html) | `symbol_set` (onready) | `$Single_Only/Symbol_Set/Symbol_Set_Options` | The drop-down that filters symbols by set. *untested* |
| [GridContainer](https://docs.godotengine.org/en/3.0/classes/class_gridcontainer.html) | `container` (onready) | `$ScrollContainer/GridContainer` | The grid that holds the picker buttons. *untested* |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `color_picker_r` (onready) | `$Single_Only/Custom_Colors_Container/ColorPickerButton_R` | The picker for the red custom colour. *untested* |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `color_picker_g` (onready) | `$Single_Only/Custom_Colors_Container/ColorPickerButton_G` | The picker for the green custom colour. *untested* |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `color_picker_b` (onready) | `$Single_Only/Custom_Colors_Container/ColorPickerButton_B` | The picker for the blue custom colour. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `single_only` (onready) | `$Single_Only` | The section shown only when placing single symbols. *untested* |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `mirror` (onready) | `$Single_Only/Mirror_CheckBox` | The checkbox that mirrors the symbol. *untested* |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `shuffle` (onready) | `$Single_Only/Shuffle_CheckBox` | The checkbox that picks a random symbol after each placement. *untested* |
| [Label](https://docs.godotengine.org/en/3.0/classes/class_label.html) | `rotation_label` (onready) | `$Single_Only/Rotation_Label` | The label above the rotation slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `rotation` (onready) | `$Single_Only/Rotation_Spin_Slider` | The symbol rotation slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `multi_only` (onready) | `$Multi_Only` | The section shown only for trees and mountains. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `intensity` (onready) | `$Multi_Only/Intensity_Spin_Slider` | The density slider for tree and mountain brushes. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `collision_scale` (onready) | `$Multi_Only/Collision_Scale_Spin_Slider` | The slider that sets how close tree and mountain sprites may sit. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `advanced` (onready) | `$Single_Only/Advanced_Button` | The button that shows or hides the advanced options. *untested* |
| [OptionButton](https://docs.godotengine.org/en/3.0/classes/class_optionbutton.html) | `layer` (onready) | `$Layer/Layer_Options` | The symbol layer drop-down. *untested* |
| [LineEdit](https://docs.godotengine.org/en/3.0/classes/class_lineedit.html) | `searchbar` (onready) | `$Single_Only/Symbol_Search/SearchBar` | The symbol search field. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `spray_size` (onready) | `$Multi_Only/Spray_Size_Spin_Slider` | The spray radius slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `outline_box` (onready) | `$Single_Only/OutlineBox` | The section with the outline options. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `outline_width` (onready) | `$Single_Only/OutlineBox/OutlineAlign/Outline_Spin_Slider` | The symbol outline width slider. *untested* |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `outline_color` (onready) | `$Single_Only/OutlineBox/OutlineAlign/Outline_Color` | The symbol outline colour picker. *untested* |
| [Texture](https://docs.godotengine.org/en/3.0/classes/class_texture.html) | `lock_icon` |  | Icon shown when a symbol setting is locked. *untested* |
| [Texture](https://docs.godotengine.org/en/3.0/classes/class_texture.html) | `unlock_icon` |  | Icon shown when a symbol setting is unlocked. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `current_selected` |  | The picker button that is currently chosen. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `current_set` |  | The picker buttons of the chosen symbol set, or null when all sets show. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `current_type` |  | The kind of sprite being placed, such as symbols. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `set_buttons_lookup` | `{}` | Maps each symbol set to its picker buttons. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `type_buttons_lookup` | `{}` | Maps each sprite type to its picker buttons. *untested* |
| bool | `advanced_pressed` | `false` | Whether the advanced options are shown. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `type_selected_memory` | `{}` | Remembers the chosen button for each sprite type. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Sets slider limits and the layer list and creates the picker buttons. *untested* |
| void | `on_show()` | Clears the search field when the panel is shown. *untested* |
| void | `create_buttons()` | Creates a picker button for every available symbol, tree and mountain. *untested* |
| void | `set_type(type)` | Switches the panel to symbols, trees or mountains and shows the matching buttons and options. *untested* |
| void | `reset_custom_colors(colors)` | Sets the three custom colour pickers from an array of colours and applies them. *untested* |
| void | `load_custom_colors(colors, update_old_custom_color_symbols = false)` | Sets the custom colours from a saved array, optionally recolouring symbols already on the map. *untested* |
| void | `update_custom_colors()` | Sends the custom colour pickers to the symbol brush and to every picker button. *untested* |
| void | `update_symbol_scale_limits()` | Refreshes the scale slider's range from the symbol brush. *untested* |
| void | `change_selection(button)` | Marks the given picker button as the chosen one and remembers it for the current type. *untested* |
| void | `on_paint()` | Called after each placement; picks a random sprite when shuffle is on. *untested* |
| void | `prev_sprite()` | Selects the previous visible picker button. *untested* |
| void | `next_sprite()` | Selects the next visible picker button. *untested* |
| void | `change_rotation(value)` | Turns the symbol by the given number of degrees, wrapping around. *untested* |
| void | `reset_rotation()` | Sets the symbol rotation back to zero. *untested* |
| void | `set_set(set)` | Shows only the symbol set with the given path, warning if it does not exist. *untested* |
| void | `reset_set()` | Shows the buttons of the current set, or all of them when no set is chosen. *untested* |
| void | `enable_layers(value)` | Shows or hides the layer drop-down and tells the brush whether layers are in use. *untested* |
| void | `update_custom_colors_shaders()` | Refreshes the custom colour shader on every picker button. *untested* |
| void | `update_button_colors(hover_color, pressed_color)` | Sets the hover and pressed colours on every picker button. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
