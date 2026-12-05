# WizardPanel

The Land Wizard panel that generates a landmass from a pattern, roughness, detail, water level and an optional seed.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/wizard_panel.gd`

## Description

The Land Wizard panel that generates a landmass from a pattern, roughness, detail, water level and an optional seed. Its generate button replaces all land and records one undo step.

## Signals

| Signal | Description |
| --- | --- |
| `generate_finished()` | Emitted when the background generation has finished. *untested* |

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [OptionButton](https://docs.godotengine.org/en/3.0/classes/class_optionbutton.html) | `pattern` (onready) | `$Pattern_Options` | The pattern drop-down. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `roughness` (onready) | `$Roughness_Slider` | The roughness slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `detail` (onready) | `$Detail_Slider` | The detail slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `water_level` (onready) | `$Water_Level_Slider` | The water level slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `seed_box` (onready) | `$Seed_Box` | The box that holds the seed controls. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `advanced` (onready) | `$Advanced_Button` | The button that shows or hides the seed controls. *untested* |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `seed_manual` (onready) | `$Seed_Box/Align/Seed_CheckBox` | The checkbox that lets you type the seed yourself. *untested* |
| [SpinBox](https://docs.godotengine.org/en/3.0/classes/class_spinbox.html) | `seed_edit` (onready) | `$Seed_Box/Align/Seed_SpinBox` | The seed box. *untested* |
| bool | `advanced_pressed` | `false` | Whether the seed controls are shown. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `pattern_enums` | `[Image.GENERATE_MODE_UNIFORM, Image.GENERATE_MODE_CONTINENT…` | The generation modes in the order of the pattern list. (verified: live 2026-11-30) |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Fills the pattern list and sets the slider limits, taking the water level from the map if it has one. *untested* |
| void | `on_show()` | Called by the editor each time the panel is shown for its tool. *untested* |
| float | `get_density()` | Returns the point density that the current pattern and roughness give for the map size. (verified: live 2026-11-30) |
| float | `get_water_level()` | Returns the water level slider's value scaled to the level the landmass uses. *untested* |
| void | `set_water_level(value)` | Moves the water level slider to match a landmass water level. *untested* |
| void | `update_water_level(value)` | Sets the slider and applies the given water level to the landmass. *untested* |
| void | `invert_water_level()` | Flips the water level so that land and water swap. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
