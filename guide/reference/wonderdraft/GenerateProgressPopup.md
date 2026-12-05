# GenerateProgressPopup

The popup with a progress bar and a random message that shows while land or territories are being generated.

Extends: [PopupDialog](https://docs.godotengine.org/en/3.0/classes/class_popupdialog.html) · Script: `scripts/ui/generate_progress_popup.gd`

## Description

The popup with a progress bar and a random message that shows while land or territories are being generated. A mod resets it before showing it.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `text` (onready) | `$VBoxContainer/Label` | The message label. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `bar` (onready) | `$VBoxContainer/ProgressBar` | The progress bar. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `jokes` | `[ "Reticulating splines...", "Mining digital currencies..."…` | The pool of messages shown while generating. *untested* |
| bool | `territory` | `false` | True when the bar follows territory generation instead of land generation. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `reset(territory = false)` | Picks a new message, empties the bar and chooses which generation to follow. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
