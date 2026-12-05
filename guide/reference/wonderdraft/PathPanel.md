# PathPanel

The side panel for the path tool and for editing existing paths: colour, width, roughness, style list and the in-front switch.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/path_panel.gd`

## Description

The side panel for the path tool and for editing existing paths: colour, width, roughness, style list and the in-front switch. A mod can mirror a selected path into it with update_from_move_tool.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [ColorPickerButton](https://docs.godotengine.org/en/3.0/classes/class_colorpickerbutton.html) | `color_picker` (onready) | `$Path_Color_Button` | The path colour button. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `button_template` (onready) | `$Path_Style_Radio` | The style button that is copied for each path style. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `brush_size` (onready) | `$Width_Spin_Slider` | The path width slider. *untested* |
| [Label](https://docs.godotengine.org/en/3.0/classes/class_label.html) | `roughness_label` (onready) | `$Roughness_Label` | The label above the roughness slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `roughness` (onready) | `$Roughness_Spin_Slider` | The path roughness slider. *untested* |
| [CheckButton](https://docs.godotengine.org/en/3.0/classes/class_checkbutton.html) | `edit_points` (onready) | `$Edit_Points_CheckButton` | The switch for editing a selected path's points. *untested* |
| [CheckButton](https://docs.godotengine.org/en/3.0/classes/class_checkbutton.html) | `in_front` (onready) | `$In_Front_CheckButton` | The switch that draws the path in front of other objects. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `container` (onready) | `$ScrollContainer/VBoxContainer` | The box that holds the style buttons. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `delete` (onready) | `$Delete_Button` | The button that deletes the selected path. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `current_selected` |  | The style button that is currently chosen. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Builds the style buttons and sets the slider limits from the path tool. *untested* |
| void | `on_show()` | Called by the editor each time the panel is shown for its tool. *untested* |
| void | `update_path_color(color, var update_old_paths = false)` | Sets the colour on the picker and the path tool, and optionally recolours every existing path. *untested* |
| void | `update_from_move_tool(color, width, style, in_front)` | Mirrors the colour, width, style and in-front state of a selected path into the controls. *untested* |
| void | `set_move_mode(value)` | Switches between drawing a new path and editing a selected one, which shows the delete and edit-points controls. *untested* |
| void | `create_buttons()` | Rebuilds the style buttons from the available path styles. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
