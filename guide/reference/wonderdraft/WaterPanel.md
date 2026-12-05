# WaterPanel

The Water panel: hue, saturation, value, stain amount, random mirroring and random offsets of the water texture.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/water_panel.gd`

## Description

The Water panel: hue, saturation, value, stain amount, random mirroring and random offsets of the water texture. A mod can set the water colour with update_water_hsv or reroll it with randomize_water.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `water_hue` (onready) | `$Water_Hue_Slider` | The hue slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `water_saturation` (onready) | `$Water_Saturation_Slider` | The saturation slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `water_value` (onready) | `$Water_Value_Slider` | The value (brightness) slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `stain_amount` (onready) | `$Stain_Amount_Slider` | The stain amount slider. *untested* |
| [CheckButton](https://docs.godotengine.org/en/3.0/classes/class_checkbutton.html) | `random_mirroring` (onready) | `$Random_Mirroring_CheckButton` | The switch that allows random flipping of the water texture. *untested* |
| [CheckButton](https://docs.godotengine.org/en/3.0/classes/class_checkbutton.html) | `random_offset` (onready) | `$Random_Offset_CheckButton` | The switch that allows a random offset of the water texture. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `prev_hsv` |  | The hue, saturation and value before the latest change, kept for the undo record. *untested* |
| float | `prev_stain` |  | The stain amount before the latest change, kept for the undo record. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Sets up the panel's controls from the current tool's limits and defaults; the editor calls it once at startup. *untested* |
| void | `on_show()` | Called by the editor each time the panel is shown for its tool. *untested* |
| void | `reset()` | Restores the water texture offset and stain from the map's data, or randomizes them for a new map. *untested* |
| void | `update_water_hsv(h, s, v)` | Sets the sliders and the water to the given hue, saturation and value. *untested* |
| void | `randomize_water()` | Picks a new random texture flip, offset and stain, respecting the two switches. *untested* |
| void | `set_stain(value)` | Sets the stain amount on the slider and the water. *untested* |
| void | `update_random_mirror(value)` | Sets the random mirroring switch and removes any flip when it is turned off. *untested* |
| void | `update_random_offsets(value)` | Sets the random offset switch and removes any offset when it is turned off. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
