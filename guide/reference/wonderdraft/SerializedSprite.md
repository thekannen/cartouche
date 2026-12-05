# SerializedSprite

A resource that captures one symbol's state so that undo can recreate it.

Extends: [Resource](https://docs.godotengine.org/en/3.0/classes/class_resource.html) · Script: `scripts/sprite/serialized_sprite.gd`

## Description

A resource that captures one symbol's state so that undo can recreate it. LandSprite.serialize and Common.serialize_sprites produce these.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| int | `id` |  | The symbol's map object id. *untested* |
| [Texture](https://docs.godotengine.org/en/3.0/classes/class_texture.html) | `texture` |  | The symbol's texture. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `position` |  | Where the symbol sits on the map. *untested* |
| float | `rotation` |  | Rotation in radians. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `scale` |  | The symbol's scale. *untested* |
| int | `z_index` |  | The drawing layer of the symbol. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `offset` |  | Offset of the texture from the symbol's position. *untested* |
| float | `radius` |  | The selection radius in pixels. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `type` |  | The symbol kind: symbol, tree or mountain. *untested* |
| bool | `mirror` |  | True when the symbol is flipped horizontally. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `outline_color` |  | Colour of the outline. *untested* |
| float | `outline_width` |  | Width of the outline, 0 for none. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `sample` |  | The sampled tint, or null. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `custom_colors` |  | The three custom colours, or null. *untested* |
| int | `custom_color_mode` |  | Which custom colour shader the symbol uses. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `grid_buckets` |  | The spatial grid cells the symbol is registered in. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
