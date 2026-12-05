# PaintGround

The ground colour brush, which paints or erases colour in the land's ground image and can also recolour or resample the symbols under it.

Extends: [LandmassBrush](LandmassBrush.md) · Script: `scripts/tools/paint_ground.gd` · Node: `/root/Editor/VBoxContainer/HBoxContainer/Map_Container/Viewport/Canvas/Landmass/Paint_Ground`

## Description

The ground colour brush, which paints or erases colour in the land's ground image and can also recolour or resample the symbols under it. It extends LandmassBrush.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `color` | `Color(0.825, 0.775, 0.65)` | The colour being painted. *untested* |
| bool | `eraser` | `false` | True when the brush erases ground colour instead of painting it. *untested* |
| float | `opacity` | `1.0` | The paint strength from 0 to 1. *untested* |
| float | `velocity` | `1.0` | How fast the brush lays down paint while dragging. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `resampled_sprites` | `{}` | Symbols recoloured by the current stroke, keyed by their ids, for undo. *untested* |
| bool | `is_painting_ground` | `true` | True when strokes change the ground; false when they only recolour symbols. *untested* |
| int | `last_stamp` | `0` | The time of the last stamp, used to pace painting. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `LandSprite` | *set in code* | Preloaded script for ground-coloured symbols. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `activate()` | Shows the cursor and sets it to see all symbol layers. *untested* |
| void | `set_brush(file)` | Loads a brush tip from a file at the current size. *untested* |
| void | `set_color(color)` | Sets the paint colour. *untested* |
| void | `set_eraser(value)` | Turns eraser mode on or off. *untested* |
| void | `set_layer(layer)` | Sets which symbol layers the brush affects. *untested* |
| void | `paint(mouse_pos)` | Paints or erases ground colour along the stroke, or recolours symbols. *untested* |
| void | `record_history()` | Records the finished stroke as one undo step. *untested* |
| void | `resample_selected_sprites()` | Re-reads the ground colour for symbols under the cursor. *untested* |
| void | `color_selected_sprites()` | Tints symbols under the cursor toward the brush colour. *untested* |
| void | `resample_all_sprites()` | Re-reads the ground colour for every symbol in the chosen layers. *untested* |
| void | `color_all_sprites()` | Tints every symbol in the chosen layers toward the brush colour. *untested* |
| void | `fill(color = null)` | Fills the whole ground with a colour (the brush colour if none is given) as one undo step. *untested* |
| void | `fill_erase()` | Clears the whole ground colour as one undo step. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
