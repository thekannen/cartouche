# PathStyleRadio

A radio button in the path and territory style lists.

Extends: [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) · Script: `scripts/ui/path_style_radio.gd`

## Description

A radio button in the path and territory style lists. It shows a small wavy preview of its texture and, when chosen, tells its tool to use that style.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `panel` (onready) | *set at start-up* | The panel that holds this button. *untested* |
| [Line2D](https://docs.godotengine.org/en/3.0/classes/class_line2d.html) | `line` (onready) | `$Line2D` | The preview line drawn with the style texture. *untested* |
| [Texture](https://docs.godotengine.org/en/3.0/classes/class_texture.html) | `style` |  | The style texture this button stands for. *untested* |
| [SoftNoise](SoftNoise.md) | `noise` |  | The noise generator used to wobble the preview line. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `soft_noise_script` | *set in code* | The noise script the preview uses. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `set_style(style)` | Sets the style texture and shows it on the preview line. *untested* |
| void | `select()` | Presses the button and tells its tool to use this style. *untested* |
| float | `perlin(x, y, detail)` | Returns a smooth noise value for the given coordinates and detail level. *untested* |
| void | `resize_line(length)` | Gives the preview line the requested number of points. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
