# LayersPanel

The Symbol Layers panel: a switch that enables layers and a row of visibility, lock and name controls for each.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/layers_panel.gd`

## Description

The Symbol Layers panel: a switch that enables layers and a row of visibility, lock and name controls for each. A mod can read the rows or toggle layers through its handlers.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [CheckButton](https://docs.godotengine.org/en/3.0/classes/class_checkbutton.html) | `enable_check` (onready) | `$Enable_CheckButton` | The switch that enables symbol layers. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `layers_container` (onready) | `$Layers_Container` | The box that holds the layer rows. *untested* |
| [GridContainer](https://docs.godotengine.org/en/3.0/classes/class_gridcontainer.html) | `layers` (onready) | `$Layers_Container/Layers_Scroll/GridContainer` | The grid of controls for all layers. *untested* |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `layer_vis` (onready) | `$Layers_Container/Layers_Scroll/GridContainer/Layer_Vis` | The visibility checkbox that is copied for each layer. *untested* |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `layer_lock` (onready) | `$Layers_Container/Layers_Scroll/GridContainer/Layer_Lock` | The lock checkbox that is copied for each layer. *untested* |
| [LineEdit](https://docs.godotengine.org/en/3.0/classes/class_lineedit.html) | `layer_name` (onready) | `$Layers_Container/Layers_Scroll/GridContainer/Layer_Name` | The name field that is copied for each layer. *untested* |
| [Label](https://docs.godotengine.org/en/3.0/classes/class_label.html) | `layer_offset` (onready) | `$Layers_Container/Layers_Scroll/GridContainer/Layer_Offset` | The offset label that is copied for each layer. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Builds one row per symbol layer and hides layers that were saved as hidden. *untested* |
| void | `on_show()` | Called by the editor each time the panel is shown for its tool. *untested* |
| void | `on_toggle_visibility(enable, index)` | Shows or hides every symbol and label on the layer at the given index. *untested* |
| void | `on_toggle_lock(enable, index)` | Locks or unlocks the layer at the given index. *untested* |
| void | `on_layer_name_changed(text, index)` | Renames the layer at the given index and updates the other panels that list layers. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
