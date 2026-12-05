# WarningDialog

A dialog that shows a warning message with an OK button or Yes and No buttons.

Extends: [WindowDialog](https://docs.godotengine.org/en/3.0/classes/class_windowdialog.html) · Script: `scripts/ui/warning_dialog.gd`

## Description

A dialog that shows a warning message with an OK button or Yes and No buttons. A mod can call it to ask the user a question in the game's own style.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `content` (onready) | `$VBoxContainer/HBoxContainer/Content` | The message text. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `ok_container` (onready) | `$VBoxContainer/OK_Container` | The container holding the OK button. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `yes_no_container` (onready) | `$VBoxContainer/Yes_No_Container` | The container holding the Yes and No buttons. *untested* |
| [FuncRef](https://docs.godotengine.org/en/3.0/classes/class_funcref.html) | `yes_callback` |  | The function called when the user chooses Yes. *untested* |
| [FuncRef](https://docs.godotengine.org/en/3.0/classes/class_funcref.html) | `no_callback` |  | The function called when the user chooses No. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `set_text(text)` | Sets the message text. *untested* |
| void | `set_ok()` | Shows the single OK button. *untested* |
| void | `set_yes_no(yes_callback, no_callback)` | Shows Yes and No buttons with the functions to call for each. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
