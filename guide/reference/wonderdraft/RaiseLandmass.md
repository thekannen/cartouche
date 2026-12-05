# RaiseLandmass

The Raise and Lower brush, which roughens the coast by growing or eroding land near the water level.

Extends: [LandmassBrush](LandmassBrush.md) · Script: `scripts/tools/raise_landmass.gd` · Node: `/root/Editor/VBoxContainer/HBoxContainer/Map_Container/Viewport/Canvas/Landmass/Raise_Landmass`

## Description

The Raise and Lower brush, which roughens the coast by growing or eroding land near the water level. The same node serves both tools through its lower_mode flag. It extends LandmassBrush.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| bool | `lower_mode` (onready) | `false` | When true the brush erodes land instead of raising it. *untested* |
| float | `roughness` | `1.0` | How ragged the changes are. *untested* |
| int | `last_stamp` | `0` | The time of the last stamp, used to pace painting. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `coast_buffer` | `0.1` | How far past the water level the brush can push the land. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init_brush(file, size)` | Sets the brush size without loading a tip image. *untested* |
| void | `paint(mouse_pos)` | Raises or lowers land under the brush. *untested* |
| void | `set_roughness(roughness)` | Sets the roughness. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
