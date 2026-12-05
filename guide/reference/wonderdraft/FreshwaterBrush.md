# FreshwaterBrush

The brush that paints rivers and lakes into the land mask's freshwater channel, and removes them while a modifier key is held.

Extends: [LandmassBrush](LandmassBrush.md) · Script: `scripts/tools/freshwater_brush.gd` · Node: `/root/Editor/VBoxContainer/HBoxContainer/Map_Container/Viewport/Canvas/Landmass/Freshwater_Brush`

## Description

The brush that paints rivers and lakes into the land mask's freshwater channel, and removes them while a modifier key is held. It extends LandmassBrush.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| float | `roughness` | `0.6` | How ragged the painted water edge is. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init_brush(file, size)` | Sets the brush size without loading a tip image. *untested* |
| void | `paint(mouse_pos)` | Adds freshwater under the brush, or removes it when the modifier key is held. *untested* |
| void | `set_roughness(roughness)` | Sets the roughness. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
