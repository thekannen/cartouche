# GroundColorPanel

The side panel for the ground colour brush: brush shape, size, opacity, velocity, a colour palette and the layer filters.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/ground_color_panel.gd`

## Description

The side panel for the ground colour brush: brush shape, size, opacity, velocity, a colour palette and the layer filters. A mod can swap in a new palette with set_ground_colors.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [VSplitContainer](https://docs.godotengine.org/en/3.0/classes/class_vsplitcontainer.html) | `vsplit` (onready) | `$Scroll/VSplit` | The split between the brush list and the colour controls. *untested* |
| [ItemList](https://docs.godotengine.org/en/3.0/classes/class_itemlist.html) | `brush_list` (onready) | `$Scroll/VSplit/Top/Brush_List` | The list of brush shapes. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `brush_size` (onready) | `$Scroll/VSplit/Bottom/Spin_Slider` | The brush size slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `brush_opacity` (onready) | `$Scroll/VSplit/Bottom/Opacity_Spin_Slider` | The brush opacity slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `brush_velocity` (onready) | `$Scroll/VSplit/Bottom/Velocity_Spin_Slider` | The brush velocity slider. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `button_template` (onready) | `$Scroll/VSplit/Bottom/Ground_Color_Button` | The swatch that is copied for each palette colour. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `container` (onready) | `$Scroll/VSplit/Bottom/ScrollContainer/GridContainer` | The grid that holds the swatches. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `add_color_button` (onready) | `$Scroll/VSplit/Bottom/ScrollContainer/GridContainer/Ground_…` | The button that adds a new colour. *untested* |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `eraser_button` (onready) | `$Scroll/VSplit/Bottom/ScrollContainer/GridContainer/Ground_…` | The eraser entry of the palette. *untested* |
| [ColorPicker](https://docs.godotengine.org/en/3.0/classes/class_colorpicker.html) | `picker` (onready) | `$Scroll/VSplit/Bottom/ColorPicker` | The free colour picker shown in manual mode. *untested* |
| [CheckButton](https://docs.godotengine.org/en/3.0/classes/class_checkbutton.html) | `manual_color` (onready) | `$Scroll/VSplit/Bottom/Manual_Color_CheckButton` | The switch between the palette and the free colour picker. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `filter_button` (onready) | `$Scroll/VSplit/Bottom/Filter_Button` | The button that shows or hides the layer filters. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `filter_container` (onready) | `$Scroll/VSplit/Bottom/Filter_Container` | The box that holds the layer filter checkboxes. *untested* |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `filter_all` (onready) | `$Scroll/VSplit/Bottom/Filter_Container/Filter_All_CheckBox` | The checkbox that toggles every layer filter at once. *untested* |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `filter_ground` (onready) | `$Scroll/VSplit/Bottom/Filter_Container/Filter_Ground_CheckB…` | The checkbox that includes the ground. *untested* |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `filter_symbols` (onready) | `$Scroll/VSplit/Bottom/Filter_Container/Filter_Symbols_Check…` | The checkbox that includes symbols. *untested* |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `filter_trees` (onready) | `$Scroll/VSplit/Bottom/Filter_Container/Filter_Trees_CheckBox` | The checkbox that includes trees. *untested* |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `filter_mountains` (onready) | `$Scroll/VSplit/Bottom/Filter_Container/Filter_Mountains_Che…` | The checkbox that includes mountains. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `colors` |  | The palette colours, in order. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `color_names` |  | The names of the palette colours, in order. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `selected` |  | The swatch that is currently chosen. *untested* |
| bool | `filter_pressed` | `false` | Whether the layer filter box is currently open. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Fills the brush list and sets the slider limits from the ground brush. *untested* |
| void | `on_show()` | Called when the panel is shown; refreshes the layer filters and restores the saved position of the split. *untested* |
| void | `set_ground_colors(colors, color_names)` | Replaces the palette with the given colours and names and selects the first one. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `get_colors()` | Returns the palette colours in order. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `get_color_names()` | Returns the palette colour names in order. *untested* |
| void | `add_color(color)` | Adds a colour to the palette, selects it and makes it the brush colour. *untested* |
| void | `remove_color(button)` | Removes the given swatch from the palette. *untested* |
| void | `set_color(color)` | Turns the eraser off and makes the given colour the ground brush colour. *untested* |
| bool | `are_all_filters_enabled()` | Returns whether every individual layer filter is checked. *untested* |
| void | `update_from_toggles()` | Sends the layer filter checkboxes to the ground brush. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
