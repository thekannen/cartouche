# SaveIndicator

The small panel that shows a spinner, then a check mark or error mark, while a map saves.

Extends: [Panel](https://docs.godotengine.org/en/3.0/classes/class_panel.html) · Script: `scripts/ui/save_indicator.gd`

## Description

The small panel that shows a spinner, then a check mark or error mark, while a map saves. A mod can listen for transition_finished.

## Signals

| Signal | Description |
| --- | --- |
| `transition_finished()` | Emitted when the indicator has faded out after a save. *untested* |

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `whirlygig` (onready) | `$Whirlygig` | The spinner shown while saving. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `checkmark` (onready) | `$Checkmark` | The check mark shown after a successful save. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `errormark` (onready) | `$Errormark` | The error mark shown after a failed save. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `label` (onready) | `$Label` | The status text. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `success_SFX` (onready) | `$Success_SFX` | The sound played on a successful save. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `error_SFX` (onready) | `$Error_SFX` | The sound played on a failed save. *untested* |
| float | `timer` |  | The time the indicator has been animating. *untested* |
| int | `whirlygig_anim` |  | The current spinner animation step. *untested* |
| int | `label_anim` |  | The current status text animation step. *untested* |
| bool | `is_save_successful` |  | Whether the last save succeeded. *untested* |
| float | `fade_out_timer` | `0.0` | The pause before the indicator fades out. *untested* |
| bool | `is_fading_out` | `false` | True while the indicator is fading out. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `transit_out()` | Switches from the spinner to the result mark and starts fading out. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
