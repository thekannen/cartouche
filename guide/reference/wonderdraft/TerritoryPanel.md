# TerritoryPanel

The side panel for the region (territory) tool: colour, border style, width, sorting, inner opacity and smoothing.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/territory_panel.gd`

## Description

The side panel for the region (territory) tool: colour, border style, width, sorting, inner opacity and smoothing. It also starts the coastline calculation used for snapping borders to land.

## Signals

| Signal | Description |
| --- | --- |
| `generate_finished()` | Emitted when the coastline calculation finishes. *untested* |

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `content` (onready) | `$Content` | The box that holds all the controls. *untested* |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `color_picker` (onready) | `$Content/Color_Button` | The border colour button. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `button_template` (onready) | `$Content/Path_Style_Radio` | The style button that is copied for each border style. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `width` (onready) | `$Content/Width_Spin_Slider` | The border width slider. *untested* |
| [SpinBox](https://docs.godotengine.org/en/3.0/classes/class_spinbox.html) | `sorting` (onready) | `$Content/Sorting_SpinBox` | The box that adjusts the region's draw order. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `container` (onready) | `$Content/ScrollContainer/VBoxContainer` | The box that holds the border style buttons. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `inner_opacity` (onready) | `$Content/Inner_Opacity_Spin_Slider` | The fill opacity slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `smoothing` (onready) | `$Content/Smoothing_Spin_Slider` | The border smoothing slider. *untested* |
| [Label](https://docs.godotengine.org/en/3.0/classes/class_label.html) | `area` (onready) | `$Content/Area_Label` | The label that shows the region's area. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `styles` | `{}` | Maps border style texture paths to their buttons. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `current_selected` |  | The style button that is currently chosen. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Builds the style buttons and sets the slider limits from the territory tool. *untested* |
| void | `on_show()` | Gives the territory tool a reference to this panel when it is shown. *untested* |
| void | `create_buttons()` | Rebuilds the border style buttons and selects the dashed style. *untested* |
| void | `set_from_territory(territory)` | Mirrors the colour, width, sorting, opacity and style of a region into the controls. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `get_color()` | Returns the chosen border colour. *untested* |
| float | `get_width()` | Returns the chosen border width. *untested* |
| float | `get_sorting_adjustment()` | Returns the chosen draw order adjustment. *untested* |
| float | `get_inner_opacity()` | Returns the chosen fill opacity. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
