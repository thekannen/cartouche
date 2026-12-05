# CanvasContainer

The view onto the map: it owns the camera, zoom levels, panning and edge scrolling, and forwards input to the canvas.

Extends: [ViewportContainer](https://docs.godotengine.org/en/3.0/classes/class_viewportcontainer.html) · Script: `scripts/canvas_container.gd` · Node: `/root/Editor/VBoxContainer/HBoxContainer/Map_Container`

## Description

The view onto the map: it owns the camera, zoom levels, panning and edge scrolling, and forwards input to the canvas. Mods use it to move or zoom the view, for example to fit the map on screen.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Viewport](https://docs.godotengine.org/en/3.0/classes/class_viewport.html) | `viewport` (onready) | `$Viewport` | The viewport the map is drawn in. *untested* |
| [Camera2D](https://docs.godotengine.org/en/3.0/classes/class_camera2d.html) | `camera` (onready) | `$Viewport/Camera2D` | The camera that views the map. *untested* |
| [Editor](Editor.md) | `editor` (onready) | *set at start-up* | The editor root. *untested* |
| [OptionButton](https://docs.godotengine.org/en/3.0/classes/class_optionbutton.html) | `zoom_options` (onready) | *set at start-up* | The zoom level drop-down in the menu bar. *untested* |
| [Canvas](Canvas.md) | `canvas` |  | The map canvas, set when the container is initialised. *untested* |
| int | `prev_cursor` |  | The mouse cursor shape to restore after panning ends. *untested* |
| float | `zoom` | `1.0` | The current zoom factor, where 1.0 is actual size. *untested* |
| int | `zoom_index` | `default_zoom_index` | The index of the current level in zoom_scales, or -1 between levels. *untested* |
| float | `pre_export_zoom` |  | The camera zoom saved before an export begins. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `pre_export_camera_position` |  | The camera position saved before an export begins. *untested* |
| bool | `edge_scrolling` | `false` | Whether pointing at the view edge scrolls the map. *untested* |
| float | `edge_pan_timer` | `0` | How long the pointer has rested at the view edge, in seconds. *untested* |
| float | `edge_pan_min_time` | `0.25` | The delay in seconds before edge scrolling starts. *untested* |
| float | `edge_pan_speed` | `240` | The edge scrolling speed in pixels per second. *untested* |
| int | `magnify_timer` | `0` | The time of the last pinch-zoom step, in milliseconds. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `min_margin` | `256` | A margin of 256 pixels; this script does not use it. *untested* |
| `default_zoom_index` | `7` | The index in zoom_scales of the default 100% zoom. *untested* |
| `edge_width` | `64` | The width in pixels of the view edge band that triggers edge scrolling. *untested* |
| `magnify_cooldown` | `100` | The minimum time in milliseconds between pinch-zoom steps. *untested* |
| `pan_gesture_sensitivity` | `8` | The multiplier applied to touchpad pan gestures. *untested* |
| `zoom_scales` | `[0.15, 0.2, 0.25, 0.333, 0.5, 0.667, 0.75, 1.0, 1.25, 1.5, …` | The zoom factors offered in the zoom list, from 0.15 to 8.0. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init(canvas)` | Connects the container to the canvas, fills the zoom list and centres the view. *untested* |
| void | `set_pan(delta)` | Moves the camera by a screen-space amount, keeping its centre inside the map. *untested* |
| void | `set_manual_zoom(value)` | Sets the zoom to a percentage such as 100, even between the preset levels; it finishes a frame later. *untested* |
| void | `recenter()` | Centres the camera on the map. *untested* |
| void | `fit_to_screen()` | Centres the map and zooms until the whole map fits in view; it finishes a frame later. *untested* |
| bool | `is_fitting_map()` | Returns true when the map is small enough to fit the view at 100% zoom. *untested* |
| void | `zoom_in()` | Moves to the next higher zoom level, around the pointer. *untested* |
| void | `zoom_out()` | Moves to the next lower zoom level, around the pointer. *untested* |
| void | `reset_zoom()` | Returns to the default zoom level. *untested* |
| void | `update_zoom()` | Applies the zoom level at zoom_index to the camera. *untested* |
| void | `update_zoom_on_mouse()` | Applies the zoom level at zoom_index while keeping the point under the pointer in place. *untested* |
| void | `setup_export(zoom)` | Switches the camera and viewport to render the whole map at the given scale for an export. *untested* |
| void | `revert_export()` | Restores the camera, zoom and viewport size saved by setup_export. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
