# LakePanel

The side panel for the lake tool, with brush size, roughness and detail sliders.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/lake_panel.gd`

## Description

The side panel for the lake tool, with brush size, roughness and detail sliders.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `brush_size` (onready) | `$Size_Spin_Slider` | The brush size slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `roughness` (onready) | `$Roughness_Spin_Slider` | The shoreline roughness slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `detail` (onready) | `$Detail_Spin_Slider` | The shoreline detail slider. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Sets up the panel's controls from the current tool's limits and defaults; the editor calls it once at startup. *untested* |
| void | `on_show()` | Called by the editor each time the panel is shown for its tool. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
