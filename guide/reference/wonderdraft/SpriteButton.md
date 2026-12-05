# SpriteButton

A button in the symbol panel that selects a symbol or symbol set for the brush, with a highlight and optional custom-colour preview.

Extends: [TextureButton](https://docs.godotengine.org/en/3.0/classes/class_texturebutton.html) · Script: `scripts/ui/sprite_button.gd`

## Description

A button in the symbol panel that selects a symbol or symbol set for the brush, with a highlight and optional custom-colour preview. A mod can call select to pick one.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `hover_color` |  | The highlight colour shown while the pointer is over the button. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `pressed_color` |  | The highlight colour shown while the button is selected. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `highlight` (onready) | `$Highlight` | The highlight overlay. *untested* |
| [Variant](https://docs.godotengine.org/en/3.0/classes/class_variant.html) | `sprites` |  | The texture or set of textures this button stands for. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `data` |  | The symbol's settings, such as name, radius and offset. *untested* |
| [FuncRef](https://docs.godotengine.org/en/3.0/classes/class_funcref.html) | `on_sprite_selected` |  | The function called when this button is selected. *untested* |
| int | `custom_color_mode` | `0` | Which custom colour scheme the symbol uses, or 0 for none. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `set_callback(method)` | Sets the function called when this button is selected. *untested* |
| void | `set_sprites(sprites)` | Sets the texture or textures and the button image. *untested* |
| void | `set_data(data)` | Sets the symbol's settings, tooltip and colour mode. *untested* |
| void | `update_custom_colors(colors)` | Updates the preview tint from the given colours. *untested* |
| void | `update_custom_colors_shaders()` | Rebuilds the preview colouring from the brush's current custom colours. *untested* |
| void | `select()` | Selects this symbol and sets it on the symbol brush. *untested* |
| void | `unselect()` | Clears the selection and hides the highlight. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
