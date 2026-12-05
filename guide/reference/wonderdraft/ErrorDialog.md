# ErrorDialog

A dialog that shows an error with a short description and details.

Extends: [WindowDialog](https://docs.godotengine.org/en/3.0/classes/class_windowdialog.html) · Script: `scripts/ui/error_dialog.gd`

## Description

A dialog that shows an error with a short description and details. A mod can call it to report a problem in the game's own style.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `description` (onready) | `$VBoxContainer/HBoxContainer/VBoxContainer/Description` | The label with the short description. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `content` (onready) | `$VBoxContainer/HBoxContainer/VBoxContainer/Content` | The text area with the details. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `ok_container` (onready) | `$VBoxContainer/OK_Container` | The container holding the OK button. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `yes_no_container` (onready) | `$VBoxContainer/Yes_No_Container` | The container holding the Yes and No buttons. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `sfx` (onready) | `$SFX` | The sound player for the dialog. *untested* |
| [FuncRef](https://docs.godotengine.org/en/3.0/classes/class_funcref.html) | `yes_callback` |  | The function called when the user chooses Yes. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `set_description(text)` | Sets the short description text. *untested* |
| void | `set_text(text)` | Sets the detail text. *untested* |
| void | `set_ok()` | Shows the single OK button. *untested* |
| void | `set_yes_no(callback)` | Shows Yes and No buttons and sets the function called on Yes. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
