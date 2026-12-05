# ColorDialog

A shared colour-picker dialog.

Extends: [ConfirmationDialog](https://docs.godotengine.org/en/3.0/classes/class_confirmationdialog.html) · Script: `scripts/ui/color_dialog.gd`

## Description

A shared colour-picker dialog. A tool opens it with a colour and a callback, and gets the chosen colour back when the user confirms.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `color_picker` (onready) | `$ColorPicker` | The colour picker control. *untested* |
| [FuncRef](https://docs.godotengine.org/en/3.0/classes/class_funcref.html) | `method` |  | The callback that receives the confirmed colour. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `set_callback(method)` | Sets the function called with the colour when the user confirms. *untested* |
| void | `set_color(color)` | Sets the colour shown in the picker. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
