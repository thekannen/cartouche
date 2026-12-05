# GridPanel

The side panel for the map grid: pattern, layer, cell size, line width and colour.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/grid_panel.gd`

## Description

The side panel for the map grid: pattern, layer, cell size, line width and colour. A mod can restore a saved grid through load_data.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [OptionButton](https://docs.godotengine.org/en/3.0/classes/class_optionbutton.html) | `pattern` (onready) | `$Pattern_OptionButton` | The grid pattern drop-down: none, square, flat hex or pointed hex. *untested* |
| [OptionButton](https://docs.godotengine.org/en/3.0/classes/class_optionbutton.html) | `layer` (onready) | `$Layer_OptionButton` | The drop-down that chooses which layer the grid draws on. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `size` (onready) | `$Size_Spin_Slider` | The grid cell size slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `line_width` (onready) | `$Line_Width_Spin_Slider` | The grid line width slider. *untested* |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `color` (onready) | `$Color_Picker` | The grid line colour picker. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Fills the pattern and layer lists and sets slider limits; loads the map's saved grid if there is one. *untested* |
| void | `on_show()` | Called by the editor each time the panel is shown for its tool. *untested* |
| void | `load_data(data)` | Fills the controls from a saved grid dictionary and passes it to the grid tool. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
