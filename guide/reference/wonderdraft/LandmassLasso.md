# LandmassLasso

The lasso tool for selecting an area of land, then filling, erasing, cutting, copying, pasting, mirroring, moving, resizing or rotating it.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/tools/landmass_lasso.gd` · Node: `/root/Editor/VBoxContainer/HBoxContainer/Map_Container/Viewport/Canvas/Landmass/Landmass_Lasso`

## Description

The lasso tool for selecting an area of land, then filling, erasing, cutting, copying, pasting, mirroring, moving, resizing or rotating it. It also defines the Clipping inner class, which holds a lifted piece of land.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| bool | `active` | `false` | True while the tool is the current tool. *untested* |
| [PoolVector2Array](https://docs.godotengine.org/en/3.0/classes/class_poolvector2array.html) | `points` | *set in code* | The selection outline, in map pixels. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `original_points` | `[]` | The outline as first closed, before any move, scale or rotation. *untested* |
| bool | `closed` | `false` | True once the outline is closed into a selection. *untested* |
| [PoolIntArray](https://docs.godotengine.org/en/3.0/classes/class_poolintarray.html) | `indices` |  | The triangulation of the selection outline. *untested* |
| [Rect2](https://docs.godotengine.org/en/3.0/classes/class_rect2.html) | `rect` |  | The bounding box of a lifted or pasted piece. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `anchors` |  | The four corners of a lifted piece after rotation. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `offset` | `Vector2(0, 0)` | How far the selection or lifted piece has been moved. *untested* |
| bool | `is_dragging` | `false` | True while the selection is being dragged. *untested* |
| bool | `is_resizing` | `false` | True while a corner handle is being dragged. *untested* |
| bool | `is_mouse_over` | `false` | True while the pointer is over the selection. *untested* |
| bool | `is_drag_rotating` | `false` | True while the piece is being rotated by dragging. *untested* |
| bool | `is_mouse_in_rotate_area` | `false` | True when the pointer is just outside a corner, where a drag rotates. *untested* |
| bool | `is_pasted` | `false` | True while a pasted piece is held and not yet confirmed. *untested* |
| [Object](https://docs.godotengine.org/en/3.0/classes/class_object.html) | `clipping` |  | The lifted piece of land being held, or null. *untested* |
| [Sprite](https://docs.godotengine.org/en/3.0/classes/class_sprite.html) | `preview` | *set in code* | The sprite that shows the held piece. *untested* |
| [Texture](https://docs.godotengine.org/en/3.0/classes/class_texture.html) | `preview_texture` | *set in code* | The texture of the held piece. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `preview_offset` | `Vector2(0, 0)` | The offset of the preview inside its sprite. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `clipping_scale` | `Vector2(1, 1)` | The scale applied to the held piece. *untested* |
| [Rect2](https://docs.godotengine.org/en/3.0/classes/class_rect2.html) | `pre_resize_rect` |  | The piece's rectangle before a resize began. *untested* |
| int | `resize_mode` | `RESIZE_MODE.NONE` | Which corner is being resized, as a RESIZE_MODE value. *untested* |
| float | `pre_drag_rotation` | `0` | The piece's rotation when a rotate drag began. *untested* |
| bool | `awaiting_change` | `false` | True while a change is waiting to be applied on a later frame. *untested* |
| bool | `is_capturing` | `false` | True while the tool is rendering a capture of the selection. *untested* |

## Enums

| Name | Values | Description |
| --- | --- | --- |
| `RESIZE_MODE` | `NONE, TOP_LEFT, TOP_RIGHT, BOTTOM_LEFT, BOTTOM_RIGHT` | The corner being resized: NONE, TOP_LEFT, TOP_RIGHT, BOTTOM_LEFT or BOTTOM_RIGHT. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `activate()` | Called when the tool is chosen. *untested* |
| void | `deactivate()` | Called when another tool is chosen; may ask about a piece still held. *untested* |
| void | `clear()` | Drops the selection and any held piece and resets the panel buttons. *untested* |
| void | `finish()` | Closes the outline into a selection, or warns if the shape crosses itself. (verified: live 2026-11-30) |
| void | `handle_input(event)` | Handles clicks and drags for drawing, moving, resizing and rotating. *untested* |
| bool | `is_point_in_polygon(point)` | Returns whether a map position lies inside the selection or held piece. *untested* |
| void | `update(delta)` | Per-frame update of the preview and cursor. *untested* |
| void | `draw_lines(color, width)` | Draws the selection outline or the held piece's box. *untested* |
| void | `capture(action)` | Renders the selected area and passes the image to a callback. *untested* |
| void | `prepare_move()` | Lifts the selected land so it can be moved. *untested* |
| void | `rasterize_rotation()` | Bakes a turned piece into an image. *untested* |
| void | `confirm_move()` | Puts the held piece down at its new place and records the change. *untested* |
| void | `cancel_move()` | Drops the held piece without applying it. *untested* |
| void | `fill()` | Turns the selected area into land as one undo step. (verified: live 2026-11-30) |
| void | `erase()` | Turns the selected area into water as one undo step. (verified: live 2026-11-30) |
| void | `cut()` | Copies the selected land to the clipboard and removes it. *untested* |
| void | `copy()` | Copies the selected land to the clipboard. *untested* |
| void | `paste()` | Brings the clipboard land back as a held piece. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `rotate_point(angle, t, inv, point)` | Returns a point turned by an angle around a transform's origin. *untested* |
| void | `update_anchors()` | Recomputes the corner anchors of the held piece. *untested* |
| void | `update_points()` | Recomputes the outline points after the piece is turned. *untested* |
| void | `mirror()` | Flips the selection or held piece left to right. *untested* |

## Inner classes

### LandmassLasso.Clipping

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `mask` |  | The lifted land mask. *untested* |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `ground` |  | The lifted ground colours. *untested* |
| float | `water_level` |  | The water level the lifted mask was cut at. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `normalize(new_water_level)` | Adjusts the lifted mask so it matches a different water level. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
