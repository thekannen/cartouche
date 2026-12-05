# MeasuringPanel

The side panel for the measuring tool: line colour, tick interval, scale use and area measuring.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/measuring_panel.gd`

## Description

The side panel for the measuring tool: line colour, tick interval, scale use and area measuring.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `color` (onready) | `$Color_Picker` | The measuring line colour picker. *untested* |
| [SpinBox](https://docs.godotengine.org/en/3.0/classes/class_spinbox.html) | `interval` (onready) | `$Interval_SpinBox` | The tick interval box. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Does nothing; the panel needs no setup. *untested* |
| void | `on_show()` | Applies the picker's colour to the measuring tool when the panel appears. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
