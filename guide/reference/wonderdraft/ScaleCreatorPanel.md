# ScaleCreatorPanel

The side panel for the scale bar: size, segments, colours, number display, font and the Create and Delete buttons.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/scale_creator_panel.gd`

## Description

The side panel for the scale bar: size, segments, colours, number display, font and the Create and Delete buttons. A mod can restore a saved bar through load_data.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [SpinBox](https://docs.godotengine.org/en/3.0/classes/class_spinbox.html) | `width` (onready) | `$Size_Container/Width_SpinBox` | The bar width box. *untested* |
| [SpinBox](https://docs.godotengine.org/en/3.0/classes/class_spinbox.html) | `height` (onready) | `$Size_Container/Height_SpinBox` | The bar height box. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `segments` (onready) | `$Segments_Spin_Slider` | The number of segments slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `line_width` (onready) | `$Line_Width_Spin_Slider` | The line width slider. *untested* |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `color_1` (onready) | `$Custom_Colors_Container/ColorPickerButton_1` | The first bar colour. *untested* |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `color_2` (onready) | `$Custom_Colors_Container/ColorPickerButton_2` | The second bar colour. *untested* |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `color_3` (onready) | `$Custom_Colors_Container/ColorPickerButton_3` | The third bar colour. *untested* |
| [SpinBox](https://docs.godotengine.org/en/3.0/classes/class_spinbox.html) | `segment_distance` (onready) | `$Segment_Distance_SpinBox` | The distance one segment stands for. *untested* |
| [OptionButton](https://docs.godotengine.org/en/3.0/classes/class_optionbutton.html) | `scale_number_options` (onready) | `$Scale_Number_Options` | The drop-down that chooses which numbers appear. *untested* |
| [OptionButton](https://docs.godotengine.org/en/3.0/classes/class_optionbutton.html) | `font_options` (onready) | `$Font_Options` | The font drop-down. *untested* |
| [SpinBox](https://docs.godotengine.org/en/3.0/classes/class_spinbox.html) | `font_size` (onready) | `$Font_Settings/Font_Size_SpinBox` | The font size box. *untested* |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `font_color` (onready) | `$Font_Settings/Font_Color_Picker` | The font colour picker. *untested* |
| [SpinBox](https://docs.godotengine.org/en/3.0/classes/class_spinbox.html) | `outline_width` (onready) | `$Font_Outline_Settings/Font_Outline_Width_SpinBox` | The font outline width box. *untested* |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `outline_color` (onready) | `$Font_Outline_Settings/Font_Outline_Color_Picker` | The font outline colour picker. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `create` (onready) | `$Button_Container/Create_Button` | The Create button. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `delete` (onready) | `$Button_Container/Delete_Button` | The Delete button. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `font_id_lookup` | `{}` | Maps font names to their index in the font drop-down. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `font_data_lookup` | `{}` | Maps font names to their font data. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Sets the slider limits, fills the number and font lists and loads the map's saved scale bar. *untested* |
| void | `on_show()` | Refreshes the Create and Delete buttons when the panel is shown. *untested* |
| void | `update_buttons()` | Enables Create when no bar exists and Delete when one does. *untested* |
| void | `load_data(data)` | Fills the controls from a saved scale bar dictionary and passes it to the scale tool. *untested* |
| void | `update_from_resize(font_size, size)` | Updates the width, height and font size boxes after the bar is resized on the map. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
