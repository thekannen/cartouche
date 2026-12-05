# PaintLandmassPanel

The side panel for the landmass painting brush, with a single brush size slider.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/paint_landmass_panel.gd`

## Description

The side panel for the landmass painting brush, with a single brush size slider. A mod can use it to read or move the slider.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `brush_size` (onready) | `$Size_Spin_Slider` | The brush size slider. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Sets up the panel's controls from the current tool's limits and defaults; the editor calls it once at startup. *untested* |
| void | `on_show()` | Called by the editor each time the panel is shown for its tool. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
