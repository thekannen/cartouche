# ExportOptionsDialog

The dialog where the user picks the export type, format, quality and extras before choosing a file.

Extends: [ConfirmationDialog](https://docs.godotengine.org/en/3.0/classes/class_confirmationdialog.html) · Script: `scripts/ui/export_options_dialog.gd`

## Description

The dialog where the user picks the export type, format, quality and extras before choosing a file. A mod reads or sets its controls to script an export.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `type` (onready) | `$VBoxContainer/Type_OptionButton` | The export type drop-down. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `format_label` (onready) | `$VBoxContainer/Format_Label` | The label for the format drop-down. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `format` (onready) | `$VBoxContainer/Format_OptionButton` | The file format drop-down. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `quality_label` (onready) | `$VBoxContainer/Quality_Label` | The label for the quality slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `quality` (onready) | `$VBoxContainer/Quality_Slider` | The quality slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `open_folder` (onready) | `$VBoxContainer/OpenFolder_CheckBox` | The checkbox for opening the folder afterwards. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `export_trace` (onready) | `$VBoxContainer/ExportTrace_CheckBox` | The checkbox for including the trace image. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `save_settings()` | Stores the chosen options for the export. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
