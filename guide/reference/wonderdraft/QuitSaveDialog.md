# QuitSaveDialog

The dialog that asks whether to save, discard or cancel when closing a map with unsaved changes.

Extends: [WindowDialog](https://docs.godotengine.org/en/3.0/classes/class_windowdialog.html) · Script: `scripts/ui/quit_save_dialog.gd`

## Description

The dialog that asks whether to save, discard or cancel when closing a map with unsaved changes. A caller sets the text and a callback to run afterwards.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `content` (onready) | `$VBoxContainer/HBoxContainer/Content` | The message text. *untested* |
| [FuncRef](https://docs.godotengine.org/en/3.0/classes/class_funcref.html) | `on_complete` |  | The function called after the user saves or discards. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `set_text(text)` | Sets the message text. *untested* |
| void | `set_callback(method)` | Sets the function called once saving or discarding is done. *untested* |
| void | `save_dialog_complete(value)` | Runs the callback once a save started from this dialog has finished. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
