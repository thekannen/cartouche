# SpriteEraserPanel

The side panel for the symbol eraser, with a brush size slider and filters for symbols, trees and mountains.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/sprite_eraser_panel.gd`

## Description

The side panel for the symbol eraser, with a brush size slider and filters for symbols, trees and mountains.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `brush_size` (onready) | `$Size_Spin_Slider` | The eraser size slider. *untested* |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `filter_all` (onready) | `$Filter_All_CheckBox` | The checkbox that toggles every layer filter at once. *untested* |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `filter_symbols` (onready) | `$Filter_Symbols_CheckBox` | The checkbox that includes symbols. *untested* |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `filter_trees` (onready) | `$Filter_Trees_CheckBox` | The checkbox that includes trees. *untested* |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `filter_mountains` (onready) | `$Filter_Mountains_CheckBox` | The checkbox that includes mountains. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Sets up the panel's controls from the current tool's limits and defaults; the editor calls it once at startup. *untested* |
| void | `on_show()` | Sends the filter checkboxes to the eraser when the panel appears. *untested* |
| void | `update_from_toggles()` | Sends the layer filter checkboxes to the eraser. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
