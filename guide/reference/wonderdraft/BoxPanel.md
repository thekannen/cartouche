# BoxPanel

The side panel for the box tool, shown when the box tool is active.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/box_panel.gd`

## Description

The side panel for the box tool, shown when the box tool is active. A mod can read its controls or use update_from_selection to mirror the size of a selected box.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `tint` (onready) | `$Tint_Color_Picker` | The tint colour picker. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `scale` (onready) | `$Scale_Spin_Slider` | The box size slider. *untested* |
| [ItemList](https://docs.godotengine.org/en/3.0/classes/class_itemlist.html) | `styles` (onready) | `$Style_ItemList` | The list of box style textures. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Sets up the panel's controls from the current tool's limits and defaults; the editor calls it once at startup. *untested* |
| void | `on_show()` | Applies the picker's current tint to the box tool when the panel appears. *untested* |
| void | `update_from_selection(scale)` | Moves the size slider to the given scale, for when an existing box is selected. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
