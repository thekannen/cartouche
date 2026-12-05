# WindrosePanel

The side panel for the compass rose: colour, number of directions, width, radii, fade and circles.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/windrose_panel.gd`

## Description

The side panel for the compass rose: colour, number of directions, width, radii, fade and circles. A mod can mirror a selected rose into it with update_from_move_tool.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `color_picker` (onready) | `$Windrose_Color_Picker` | The colour picker. *untested* |
| [SpinBox](https://docs.godotengine.org/en/3.0/classes/class_spinbox.html) | `direction` (onready) | `$Windrose_Directions_SpinBox` | The number of directions box. *untested* |
| [SpinBox](https://docs.godotengine.org/en/3.0/classes/class_spinbox.html) | `width` (onready) | `$Windrose_Width_SpinBox` | The line width box. *untested* |
| [SpinBox](https://docs.godotengine.org/en/3.0/classes/class_spinbox.html) | `inner_radius` (onready) | `$Windrose_Inner_Radius_SpinBox` | The inner radius box. *untested* |
| [SpinBox](https://docs.godotengine.org/en/3.0/classes/class_spinbox.html) | `outer_radius` (onready) | `$Windrose_Outer_Radius_SpinBox` | The outer radius box. *untested* |
| [CheckButton](https://docs.godotengine.org/en/3.0/classes/class_checkbutton.html) | `fade_out` (onready) | `$Windrose_Fade_Out_CheckButton` | The switch that fades the rose towards its edge. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `circles` (onready) | `$Windrose_Inner_Circles_Slider` | The slider for the number of inner circles. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `delete` (onready) | `$Delete_Button` | The button that deletes the selected rose. *untested* |
| bool | `edit_override` | `false` | True while the panel is being filled from a rose, so control changes are not sent back to the tool. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Sets the starting values on the controls and the windrose tool. *untested* |
| void | `on_show()` | Called by the editor each time the panel is shown for its tool. *untested* |
| void | `update_color(color)` | Sets the colour on the picker and the windrose tool. *untested* |
| void | `update_from_move_tool(color, direction, width, inner_radius, outer_radius, fade_out, circles)` | Mirrors a selected rose's settings into the controls without changing the rose. *untested* |
| void | `set_move_mode(value)` | Shows or hides the delete button depending on whether a placed rose is being edited. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
