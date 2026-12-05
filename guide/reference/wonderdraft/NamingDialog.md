# NamingDialog

A dialog with one text box for naming something.

Extends: [ConfirmationDialog](https://docs.godotengine.org/en/3.0/classes/class_confirmationdialog.html) · Script: `scripts/ui/naming_dialog.gd`

## Description

A dialog with one text box for naming something. A caller sets a callback and receives the typed name on OK or Enter.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `name_edit` (onready) | `$CenterContainer/Name_Edit` | The text box for the name. *untested* |
| [FuncRef](https://docs.godotengine.org/en/3.0/classes/class_funcref.html) | `method` |  | The callback that receives the entered name. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `set_callback(method)` | Sets the function called with the entered name. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
