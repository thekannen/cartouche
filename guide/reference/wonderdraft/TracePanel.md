# TracePanel

The side panel for the trace image: file choice, scale, opacity, rotation, blend mode and draw order.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/trace_panel.gd`

## Description

The side panel for the trace image: file choice, scale, opacity, rotation, blend mode and draw order. A mod can restore a saved trace through load_data.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `file_selector` (onready) | `$File_Selector` | The control for choosing the image file. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `scale_slider` (onready) | `$Scale_Spin_Slider` | The image scale slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `opacity_slider` (onready) | `$Opacity_Spin_Slider` | The image opacity slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `rotation_slider` (onready) | `$Rotation_Spin_Slider` | The image rotation slider. *untested* |
| [OptionButton](https://docs.godotengine.org/en/3.0/classes/class_optionbutton.html) | `blend_mode` (onready) | `$Blend_OptionButton` | The drop-down for normal or additive blending. *untested* |
| [OptionButton](https://docs.godotengine.org/en/3.0/classes/class_optionbutton.html) | `sorting` (onready) | `$Sort_OptionButton` | The drop-down that chooses whether the image draws below or above the map. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Sets up the lists and sliders and loads the map's saved trace image if there is one. *untested* |
| void | `on_show()` | Called by the editor each time the panel is shown for its tool. *untested* |
| void | `load_data(data)` | Fills the controls from a saved trace dictionary and passes it to the trace tool. *untested* |
| void | `update_rotation(angle)` | Moves the rotation slider to the given angle. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
