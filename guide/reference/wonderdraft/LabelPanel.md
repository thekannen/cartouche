# LabelPanel

The side panel for the label tool: font, size, colours, outline, glow, alignment, curvature, layer, presets and a name generator.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/label_panel.gd`

## Description

The side panel for the label tool: font, size, colours, outline, glow, alignment, curvature, layer, presets and a name generator. A mod can add presets, read the controls or mirror a selected label into the panel.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [OptionButton](https://docs.godotengine.org/en/3.0/classes/class_optionbutton.html) | `font_presets` (onready) | `$Label_Preset_Container/Label_Preset_Options` | The label preset drop-down. *untested* |
| [OptionButton](https://docs.godotengine.org/en/3.0/classes/class_optionbutton.html) | `font_options` (onready) | `$Font_Options` | The font drop-down. *untested* |
| [SpinBox](https://docs.godotengine.org/en/3.0/classes/class_spinbox.html) | `font_size` (onready) | `$Font_Size_SpinBox` | The font size box. *untested* |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `font_color_picker` (onready) | `$Font_Color_Picker` | The font colour picker. *untested* |
| [SpinBox](https://docs.godotengine.org/en/3.0/classes/class_spinbox.html) | `font_outline_width` (onready) | `$Outline/Font_Outline_Width_SpinBox` | The outline width box. *untested* |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `font_outline_color_picker` (onready) | `$Outline/Font_Outline_Color_Picker` | The outline colour picker. *untested* |
| [SpinBox](https://docs.godotengine.org/en/3.0/classes/class_spinbox.html) | `font_glow_width` (onready) | `$Glow/Font_Glow_Width_SpinBox` | The glow width box. *untested* |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `font_glow_color_picker` (onready) | `$Glow/Font_Glow_Color_Picker` | The glow colour picker. *untested* |
| [SpinBox](https://docs.godotengine.org/en/3.0/classes/class_spinbox.html) | `font_letter_spacing` (onready) | `$Font_Letter_Spacing_SpinBox` | The extra letter spacing box. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `align_left` (onready) | `$Alignment_Container/Align_Left` | The left-align button. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `align_center` (onready) | `$Alignment_Container/Align_Center` | The centre-align button. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `align_right` (onready) | `$Alignment_Container/Align_Right` | The right-align button. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `label_curvature` (onready) | `$Label_Curvature_Container/Curve_Spin_Slider` | The label curvature slider. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `delete` (onready) | `$Delete_Button` | The button that deletes the selected label. *untested* |
| Variant | `generate` (onready) | `$Name_Generator_Container/Name_Generator_Button` | Returns a random capitalised name of the kind chosen in the generator drop-down; the property of the same name holds the Generate button. *untested* |
| [OptionButton](https://docs.godotengine.org/en/3.0/classes/class_optionbutton.html) | `generate_options` (onready) | `$Name_Generator_Container/Name_Generator_Options` | The drop-down that chooses the kind of name to generate. *untested* |
| [OptionButton](https://docs.godotengine.org/en/3.0/classes/class_optionbutton.html) | `layer` (onready) | `$Layer/Layer_Options` | The symbol layer drop-down. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `presets` | `{}` | The label presets, keyed by preset name. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `font_id_lookup` | `{}` | Maps font names to their index in the font drop-down. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `font_data_lookup` | `{}` | Maps font names to their font data. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Fills the font, name generator and layer lists and sets the curvature range. *untested* |
| void | `resume_focus()` | Hands keyboard focus back to the label being edited. *untested* |
| void | `update_from_label(data)` | Copies a label's data dictionary into the panel's controls and enables deleting. *untested* |
| void | `update_presets()` | Rebuilds the preset drop-down from the presets and applies the first one. *untested* |
| void | `set_presets(presets)` | Replaces all label presets with the given dictionary. *untested* |
| void | `set_preset(preset)` | Applies a preset dictionary to the controls and to the label tool. *untested* |
| void | `update_preset_from_label(data)` | Selects the preset matching a label's data, or clears the selection when none matches. *untested* |
| void | `fallback_to_default_settings()` | Applies plain default label settings when no preset exists. *untested* |
| void | `add_preset(name)` | Saves the current label settings as a preset with the given name. *untested* |
| void | `remove_preset()` | Deletes the currently selected preset. *untested* |
| void | `set_enable_delete(value)` | Enables or disables the delete and name generator buttons. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `generate()` | Returns a random capitalised name of the kind chosen in the generator drop-down; the property of the same name holds the Generate button. *untested* |
| void | `on_show()` | Called by the editor each time the panel is shown for its tool. *untested* |
| void | `enable_layers(value)` | Shows or hides the layer drop-down depending on whether symbol layers are enabled. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
