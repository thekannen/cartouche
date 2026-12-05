# EraseLandmass

The brush that removes land, turning it back into water.

Extends: [LandmassBrush](LandmassBrush.md) · Script: `scripts/tools/erase_landmass.gd`

## Description

The brush that removes land, turning it back into water. It extends LandmassBrush.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `brush_mask` | *set in code* | The hard-edged tip used to cut the land. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init_brush(file, size)` | Prepares the cutting tip and an empty brush image at a size. *untested* |
| void | `paint(mouse_pos)` | Cuts land away under the brush along the stroke. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
