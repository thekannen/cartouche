# PaintWater

The water colour brush, which paints or erases a tint on the ocean layer.

Extends: [LandmassBrush](LandmassBrush.md) · Script: `scripts/tools/paint_water.gd` · Node: `/root/Editor/VBoxContainer/HBoxContainer/Map_Container/Viewport/Canvas/Water_Tools/Paint_Water`

## Description

The water colour brush, which paints or erases a tint on the ocean layer. It extends LandmassBrush.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `color` | `Color(0.825, 0.775, 0.65)` | The tint colour being painted. *untested* |
| bool | `eraser` | `false` | True when the brush erases tint instead of painting it. *untested* |
| float | `opacity` | `1.0` | The paint strength from 0 to 1. *untested* |
| float | `velocity` | `1.0` | How fast the brush lays down paint while dragging. *untested* |
| int | `last_stamp` | `0` | The time of the last stamp, used to pace painting. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `activate()` | Shows the cursor for the tool. *untested* |
| void | `set_brush(file)` | Loads a brush tip from a file at the current size. *untested* |
| void | `set_color(color)` | Sets the tint colour. *untested* |
| void | `set_eraser(value)` | Turns eraser mode on or off. *untested* |
| void | `set_layer(layer)` | Sets the cursor's layer mask. *untested* |
| void | `paint(mouse_pos)` | Paints or erases water tint along the stroke. (verified: live 2026-11-30) |
| void | `record_history()` | Records the finished stroke as one undo step. (verified: live 2026-11-30) |
| void | `fill(color = null)` | Tints the whole ocean with a colour (the brush colour if none is given) as one undo step. *untested* |
| void | `fill_erase()` | Clears the whole water tint as one undo step. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
