# InspectDialog

A window that shows a description and a block of text, used for inspecting details.

Extends: [WindowDialog](https://docs.godotengine.org/en/3.0/classes/class_windowdialog.html) · Script: `scripts/ui/inspect_dialog.gd`

## Description

A window that shows a description and a block of text, used for inspecting details. A mod can fill it with its own text.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `description` (onready) | `$VBoxContainer/HBoxContainer/VBoxContainer/HBoxContainer/De…` | The label with the short description. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `content` (onready) | `$VBoxContainer/HBoxContainer/VBoxContainer/Panel/Margins/Co…` | The text area with the details. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `set_description(text)` | Sets the short description text. *untested* |
| void | `set_text(text)` | Sets the detail text. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
