# FramePanel

The side panel for the map frame: enable switch, tint, size and style list.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/frame_panel.gd`

## Description

The side panel for the map frame: enable switch, tint, size and style list. A mod can restore a saved frame through load_data.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [CheckButton](https://docs.godotengine.org/en/3.0/classes/class_checkbutton.html) | `enable_check` (onready) | `$Enable_CheckButton` | The switch that turns the frame on or off. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `tint` (onready) | `$Tint_Color_Picker` | The frame tint colour picker. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `scale` (onready) | `$Scale_Spin_Slider` | The frame size slider. *untested* |
| [ItemList](https://docs.godotengine.org/en/3.0/classes/class_itemlist.html) | `styles` (onready) | `$Style_ItemList` | The list of frame style textures. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Sets up the panel's controls from the current tool's limits and defaults; the editor calls it once at startup. *untested* |
| void | `on_show()` | Called by the editor each time the panel is shown for its tool. *untested* |
| void | `load_data(data)` | Fills the controls from a saved frame dictionary and passes it to the frame tool. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
