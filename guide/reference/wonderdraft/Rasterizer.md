# Rasterizer

A viewport used to draw shapes off-screen so their pixels can be read back as an image.

Extends: [Viewport](https://docs.godotengine.org/en/3.0/classes/class_viewport.html) · Script: `scripts/tools/rasterizer.gd`

## Description

A viewport used to draw shapes off-screen so their pixels can be read back as an image. Tools such as the river tool draw into it and then capture the result.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Texture](https://docs.godotengine.org/en/3.0/classes/class_texture.html) | `texture` |  | The viewport's rendered texture. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `capture()` | Returns the viewport's current contents as an image. *untested* |
| void | `clear()` | Removes every drawn child from the viewport. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
