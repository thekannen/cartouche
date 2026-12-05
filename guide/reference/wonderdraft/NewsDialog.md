# NewsDialog

A window showing a description and a text block, used for community links.

Extends: [WindowDialog](https://docs.godotengine.org/en/3.0/classes/class_windowdialog.html) · Script: `scripts/ui/news_dialog.gd`

## Description

A window showing a description and a text block, used for community links. It also offers OK and Yes/No buttons.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `description` (onready) | `$VBoxContainer/HBoxContainer/VBoxContainer/HBoxContainer/De…` | The label with the short description. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `content` (onready) | `$VBoxContainer/HBoxContainer/VBoxContainer/Panel/Margins/Co…` | The text area with the content. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `ok_container` (onready) | `$VBoxContainer/OK_Container` | The container holding the OK button. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `yes_no_container` (onready) | `$VBoxContainer/Yes_No_Container` | The container holding the Yes and No buttons. *untested* |
| [FuncRef](https://docs.godotengine.org/en/3.0/classes/class_funcref.html) | `yes_callback` |  | The function called when the user chooses Yes. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `set_description(text)` | Sets the short description text. *untested* |
| void | `set_text(text)` | Sets the content text. *untested* |
| void | `set_ok()` | Shows the single OK button. *untested* |
| void | `set_yes_no(callback)` | Shows Yes and No buttons and sets the function called on Yes. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
