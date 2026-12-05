# LandSprite

A symbol placed on the map: a node holding one texture with its radius, layer, colours and outline.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/sprite/land_sprite.gd`

## Description

A symbol placed on the map: a node holding one texture with its radius, layer, colours and outline. The Sprites layer is full of these. Mods read them, and serialize or save them for undo and for the map file.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Sprite](https://docs.godotengine.org/en/3.0/classes/class_sprite.html) | `sprite` |  | The child sprite that draws the symbol's texture. *untested* |
| [Variant](https://docs.godotengine.org/en/3.0/classes/class_variant.html) | `shape` |  | Collision shape slot; not used for normal symbols. *untested* |
| int | `id` |  | The symbol's map object id. *untested* |
| float | `radius` |  | The symbol's selection radius in pixels. *untested* |
| float | `outline_width` |  | Width of the outline, 0 for none. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `outline_color` |  | Colour of the outline. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `sample` |  | The tint sampled from the map for a mountain or tree, or null. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `custom_colors` |  | The three custom colours, or null when the symbol is not recolourable. *untested* |
| int | `custom_color_mode` |  | Which custom colour shader the symbol uses. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `type` |  | The symbol kind: symbol, tree or mountain. *untested* |
| int | `layer` |  | The symbol's kind as a layer mask bit. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `grid_buckets` |  | The spatial grid cells the symbol is registered in. *untested* |
| bool | `embedded` | `false` | True when the texture is saved inside the map instead of by path. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `SerializedSprite` | *set in code* | The script that makes undo-ready copies of a symbol. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `resample()` | Takes a fresh tint from the map at the symbol's position and returns it. *untested* |
| void | `set_sample(sample)` | Sets the tint of a symbol that accepts colour. *untested* |
| void | `change_custom_color(index, color)` | Changes one of the three custom colours by index. *untested* |
| void | `update_custom_colors(colors)` | Replaces all three custom colours. *untested* |
| [SerializedSprite](SerializedSprite.md) | `serialize()` | Returns a copy of the symbol's state for undo records. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `save()` | Returns the symbol as the dictionary stored in a map file. *untested* |

## Notes

Tutorials: [Reading the map](../../tutorials/reading-the-map.md).

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
