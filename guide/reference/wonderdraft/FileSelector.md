# FileSelector

A small control with a path display and Select and Clear buttons, used where a panel asks for an image file.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/file_selector.gd`

## Description

A small control with a path display and Select and Clear buttons, used where a panel asks for an image file. A mod listens for the file_selected signal.

## Signals

| Signal | Description |
| --- | --- |
| `file_selected(path)` | Emitted with the chosen path, or null when the choice is cleared. *untested* |

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `line_display` (onready) | `$Line_Display` | The line showing the current path. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `default_text` |  | The text shown when no file is chosen. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `set_default_text(text)` | Sets the text shown when no file is chosen. *untested* |
| void | `on_file_chosen(path)` | Shows the given path and emits file_selected. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
