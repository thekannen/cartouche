# LandmassLassoPanel

The side panel for the landmass lasso, with buttons to fill, erase, cut, copy, paste and mirror the lassoed area.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/landmass_lasso_panel.gd`

## Description

The side panel for the landmass lasso, with buttons to fill, erase, cut, copy, paste and mirror the lassoed area.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `buttons` | `[]` | The action buttons that need an active lasso selection. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `paste_button` (onready) | `$Paste_Button` | The Paste button. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `mirror_button` (onready) | `$Mirror_Button` | The Mirror button. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Collects the action buttons and disables them until a selection exists. *untested* |
| void | `on_show()` | Called when the panel is shown; refreshes the Paste button. *untested* |
| void | `update_buttons_from_tool(enable_buttons)` | Enables or disables the selection buttons to match whether the lasso has a selection. *untested* |
| void | `update_paste_button()` | Enables Paste only when something has been copied. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
