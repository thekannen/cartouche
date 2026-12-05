# RiverPanel

The side panel for the river tool, with size, roughness, meander distance and a fade-in switch.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/river_panel.gd`

## Description

The side panel for the river tool, with size, roughness, meander distance and a fade-in switch.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `brush_size` (onready) | `$Size_Spin_Slider` | The river width slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `roughness` (onready) | `$Roughness_Spin_Slider` | The roughness slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `meader_distance` (onready) | `$Meander_Distance_Spin_Slider` | The meander distance slider. *untested* |
| [CheckButton](https://docs.godotengine.org/en/3.0/classes/class_checkbutton.html) | `fade_in` (onready) | `$Fade_In_CheckButton` | The switch that makes the river fade in from its source. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Sets up the panel's controls from the current tool's limits and defaults; the editor calls it once at startup. *untested* |
| void | `on_show()` | Called by the editor each time the panel is shown for its tool. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
