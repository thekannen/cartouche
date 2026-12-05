# FxPanel

The Map Effects panel: water and ground textures, vignette, coastline styling, freshwater colours and colour grading.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/fx_panel.gd`

## Description

The Map Effects panel: water and ground textures, vignette, coastline styling, freshwater colours and colour grading. Its update_* methods set a control and the map together, which makes them the usual entry point for a mod that restyles a map.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [OptionButton](https://docs.godotengine.org/en/3.0/classes/class_optionbutton.html) | `water_texture_option` (onready) | `$Water_Texture_Option` | The water texture drop-down. *untested* |
| [OptionButton](https://docs.godotengine.org/en/3.0/classes/class_optionbutton.html) | `ground_texture_option` (onready) | `$Ground_Texture_Option` | The ground texture drop-down. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `vignette_strength` (onready) | `$Vignette_Slider` | The vignette strength slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `coastal_fx_distance` (onready) | `$Coastal_FX_Slider` | The coastal effect distance slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `landmass_outline_blend` (onready) | `$Landmass_Outline_Blend_Slider` | The landmass outline blend slider. *untested* |
| [OptionButton](https://docs.godotengine.org/en/3.0/classes/class_optionbutton.html) | `coastline_style` (onready) | `$Coastline_Style_Option` | The coastline style drop-down. *untested* |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `coastline_color` (onready) | `$Coastal_Color_Button` | The coastline colour button. *untested* |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `landmass_outline_color` (onready) | `$Landmass_Outline_Color_Button` | The landmass outline colour button. *untested* |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `freshwater_color` (onready) | `$Freshwater_Color_Button` | The freshwater colour button. *untested* |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `freshwater_outline_color` (onready) | `$Freshwater_Outline_Color_Button` | The freshwater outline colour button. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `color_filters` (onready) | `$ColorEdit_Container/ColorFilter_Edit` | The colour grading ramp editor. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `grading_strength` (onready) | `$ColorFilterStrength_Slider` | The colour grading strength slider. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `prev_water_texture` |  | The water texture name before the latest change, kept for the undo record. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `prev_ground_texture` |  | The ground texture name before the latest change, kept for the undo record. *untested* |
| int | `prev_coastline_style` |  | The coastline style index before the latest change, kept for the undo record. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `prev_coastline_color` |  | The coastline colour before the latest change, kept for the undo record. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `prev_landmass_outline_color` |  | The landmass outline colour before the latest change, kept for the undo record. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `prev_freshwater_color` |  | The freshwater colour before the latest change, kept for the undo record. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `prev_freshwater_outline_color` |  | The freshwater outline colour before the latest change, kept for the undo record. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Fills the texture and coastline style lists from the loaded assets. *untested* |
| void | `on_show()` | Called by the editor each time the panel is shown for its tool. *untested* |
| void | `update_water_texture(texture_name)` | Selects the named water texture and applies it to the map, warning if no such texture exists. *untested* |
| void | `update_ground_texture(texture_name)` | Selects the named ground texture and applies it to the map, warning if no such texture exists. *untested* |
| void | `update_vignette_strength(value)` | Sets the vignette strength on the slider and the map. *untested* |
| void | `update_coastline_fx_distance(value)` | Sets the coastal effect distance on the slider and the map. *untested* |
| void | `update_coastline_style(id)` | Selects the coastline style by index and applies it. *untested* |
| void | `update_coastline_color(color)` | Sets the coastline colour on the button and the map. *untested* |
| void | `update_landmass_outline_color(color)` | Sets the landmass outline colour on the button and the map. *untested* |
| void | `update_landmass_outline_blend(value)` | Sets the landmass outline blend on the slider and the map. *untested* |
| void | `update_freshwater_color(color)` | Sets the freshwater colour on the button and the map. *untested* |
| void | `update_freshwater_outline_color(color)` | Sets the freshwater outline colour on the button and the map. *untested* |
| void | `update_color_grading(data)` | Applies a colour grading dictionary with offsets, colors and strength to the editor and the map. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `get_color_grading()` | Returns the current colour grading as a dictionary with offsets, colors and strength. *untested* |
| void | `reset()` | Reapplies the water and ground textures chosen in the drop-downs to the map. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
