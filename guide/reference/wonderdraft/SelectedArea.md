# SelectedArea

A drag-box overlay used to choose a rectangle of the map, such as the area for a detail map.

Extends: [NinePatchRect](https://docs.godotengine.org/en/3.0/classes/class_ninepatchrect.html) · Script: `scripts/tools/selected_area.gd`

## Description

A drag-box overlay used to choose a rectangle of the map, such as the area for a detail map. The dialog that starts it receives the chosen box and any later resizes.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| bool | `enabled` | `false` | True while the overlay is accepting input. *untested* |
| bool | `selected` | `false` | True once a box has been chosen. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `drag_start_position` |  | Where the current drag began, in map space. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `drag_end_position` |  | Where the current drag ended. *untested* |
| bool | `is_creating_dragbox` | `false` | True while the first box is being dragged out. *untested* |
| [Rect2](https://docs.godotengine.org/en/3.0/classes/class_rect2.html) | `dragbox` |  | The chosen rectangle. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `instigator` |  | The dialog or tool that asked for the selection. *untested* |
| [Rect2](https://docs.godotengine.org/en/3.0/classes/class_rect2.html) | `resize_original_box` |  | The box as it was when a resize drag began. *untested* |
| bool | `is_resizing` | `false` | True while an edge is being dragged. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `resize_mode` | *set in code* | Which edges the pointer is over, and whether resizing is possible. *untested* |

## Enums

| Name | Values | Description |
| --- | --- | --- |
| `RESIZE_V_MODE` | `RESIZE_NONE RESIZE_TOP RESIZE_BOTTOM` | The vertical edge being resized: none, top or bottom. *untested* |
| `RESIZE_H_MODE` | `RESIZE_NONE RESIZE_LEFT RESIZE_RIGHT` | The horizontal edge being resized: none, left or right. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `start(instigator)` | Shows the overlay and begins a selection for the given requester. *untested* |
| void | `stop()` | Hides the overlay and forgets the requester. *untested* |
| void | `on_select_area()` | Marks the box as chosen and tells the requester. *untested* |
| void | `update_area_display()` | Redraws the overlay so it frames the chosen box. *untested* |
| void | `resize()` | Resizes the box from the dragged edge and informs the requester. *untested* |
| void | `resize_from_ui(area)` | Sets the box from a rectangle supplied by the dialog. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
