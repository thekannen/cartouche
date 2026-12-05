# ThemeDialog

The dialog for applying a map theme, with checkboxes for which parts of the theme to apply.

Extends: [WindowDialog](https://docs.godotengine.org/en/3.0/classes/class_windowdialog.html) · Script: `scripts/ui/theme_dialog.gd` · Node: `/root/Editor/Theme_Dialog`

## Description

The dialog for applying a map theme, with checkboxes for which parts of the theme to apply. A mod can add themes or filters.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `options` (onready) | `$VBoxContainer/OptionButton` | The theme drop-down. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `apply` (onready) | `$VBoxContainer/HBoxContainer/Apply_Button` | The Apply button. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `apply_checklist` (onready) | `$VBoxContainer/Panel/Apply_Checklist` | The container of apply checkboxes. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `check_all` (onready) | `$VBoxContainer/Align/Check_Button` | The check-all toggle. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `apply_filters` | `{}` | Which parts of the theme will be applied. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `add_filter_check(filter)` | Adds an apply checkbox for the given filter. *untested* |
| void | `add_theme(name)` | Adds a theme with the given name to the drop-down. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
