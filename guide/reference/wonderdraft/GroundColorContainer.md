# GroundColorContainer

The grid that holds the colour swatches of a ground or water palette and lets them be dragged into a new order.

Extends: [GridContainer](https://docs.godotengine.org/en/3.0/classes/class_gridcontainer.html) · Script: `scripts/ui/ground_color_container.gd`

## Description

The grid that holds the colour swatches of a ground or water palette and lets them be dragged into a new order.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `drop_preview_line` | `null` | The marker that shows where a dragged swatch would land. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| bool | `can_drop_data(pos, data)` | Returns whether the dragged data is a palette swatch and the drop position is a valid slot. *untested* |
| void | `drop_data(pos, data)` | Moves a dropped swatch to the slot nearest the drop position. *untested* |
| void | `forward_drop(pos, data)` | Accepts a drop that landed on a child swatch and treats it as a drop at the mouse position. *untested* |
| int | `get_closest_child(pos)` | Returns the index of the child nearest to the given position. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
