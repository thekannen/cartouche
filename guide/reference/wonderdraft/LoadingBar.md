# LoadingBar

The popup with a label and progress bar shown while the game loads or converts something.

Extends: [PopupDialog](https://docs.godotengine.org/en/3.0/classes/class_popupdialog.html) · Script: `scripts/ui/loading_bar.gd`

## Description

The popup with a label and progress bar shown while the game loads or converts something. A mod resets it and updates its bar.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `text` (onready) | `$VBoxContainer/Label` | The message label. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `bar` (onready) | `$VBoxContainer/ProgressBar` | The progress bar. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `reset()` | Sets the bar back to empty. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
