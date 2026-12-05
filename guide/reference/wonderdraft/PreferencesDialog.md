# PreferencesDialog

The preferences window with general, interface and hotkey settings and UI skins.

Extends: [WindowDialog](https://docs.godotengine.org/en/3.0/classes/class_windowdialog.html) · Script: `scripts/ui/preferences_dialog.gd`

## Description

The preferences window with general, interface and hotkey settings and UI skins. A mod can read its controls or add a skin.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `update_link` (onready) | *set at start-up* | The update link control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `custom_assets_dir` (onready) | *set at start-up* | The custom assets folder control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `preload_all_assets` (onready) | *set at start-up* | The preload all assets option control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `undo_limit` (onready) | *set at start-up* | The undo limit control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `enable_auto_backup` (onready) | *set at start-up* | The auto backup option control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `auto_backup_frequency` (onready) | *set at start-up* | The auto backup frequency control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `auto_backup_limit` (onready) | *set at start-up* | The auto backup limit control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `save_sequentially` (onready) | *set at start-up* | The save sequentially option control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `play_save_sound` (onready) | *set at start-up* | The play save sound option control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `fit_map_to_screen_on_open` (onready) | *set at start-up* | The fit map to screen on open option control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `clickless_spacebar_panning` (onready) | *set at start-up* | The clickless spacebar panning option control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `toolbar_display_options` (onready) | *set at start-up* | The toolbar display options control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `skin_options` (onready) | *set at start-up* | The UI skin drop-down control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `skin_save_as` (onready) | *set at start-up* | The skin save button control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `font_size` (onready) | *set at start-up* | The font size control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `font_color` (onready) | *set at start-up* | The font colour button control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `font_hover_color` (onready) | *set at start-up* | The font hover colour button control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `icon_color` (onready) | *set at start-up* | The icon colour button control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `icon_hover_color` (onready) | *set at start-up* | The icon hover colour button control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `panel_color` (onready) | *set at start-up* | The panel colour button control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `edit_panel_color` (onready) | *set at start-up* | The edit panel colour button control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `background_color` (onready) | *set at start-up* | The background colour button control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `button_hover_color` (onready) | *set at start-up* | The button hover colour button control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `button_pressed_color` (onready) | *set at start-up* | The button pressed colour button control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `slider_bg_color` (onready) | *set at start-up* | The slider background colour button control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `select_color` (onready) | *set at start-up* | The selection colour button control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `symbol_pressed_color` (onready) | *set at start-up* | The symbol pressed colour button control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `symbol_hover_color` (onready) | *set at start-up* | The symbol hover colour button control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `window_title_color` (onready) | *set at start-up* | The window title colour button control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `enable_logging` (onready) | *set at start-up* | The enable logging option control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `unlock_symbol_scale_limits` (onready) | *set at start-up* | The unlock symbol scale limits option control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `coastal_pattern_scale` (onready) | *set at start-up* | The coastal pattern scale control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `rotation_step` (onready) | *set at start-up* | The rotation step control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `edge_scrolling` (onready) | *set at start-up* | The edge scrolling option control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `edge_scroll_delay` (onready) | *set at start-up* | The edge scroll delay slider control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `edge_scroll_speed` (onready) | *set at start-up* | The edge scroll speed slider control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `hotkeys` (onready) | `$Margins/Container/Tabs/Hotkeys/List` | The hotkeys list control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `optimized_coast_fx` (onready) | *set at start-up* | The optimized coast effects option control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `optimized_coast_fx_box` (onready) | *set at start-up* | The box around the coast effects slider control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `optimized_coast_fx_level` (onready) | *set at start-up* | The coast effects level slider control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `simple_custom_colors_preview` (onready) | *set at start-up* | The simple custom colours preview option control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `force_standard_dpi` (onready) | *set at start-up* | The force standard DPI option control. *untested* |
| bool | `is_waiting_for_input` | `false` | True while the dialog waits for a key press to assign a hotkey. *untested* |
| int | `selected_hotkey_index` |  | The index of the hotkey being rebound. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `modified_hotkeys` | `{}` | The hotkeys the user has changed and not yet applied. *untested* |
| bool | `initial_force_dpi` |  | The standard DPI setting when the dialog opened. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `skins` | *set in code* | The built-in UI skins by name. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init_from_config(config)` | Fills the controls from the given settings. *untested* |
| void | `apply()` | Applies the dialog's settings to the game. *untested* |
| void | `on_optimized_coast_fx(value)` | Shows or hides the coast effects level slider. *untested* |
| void | `load_ui_skin(skin_name)` | Loads the named skin into the colour controls. *untested* |
| void | `save_ui_skin(skin_name)` | Saves the current colours as the named skin. *untested* |
| void | `add_skin(name)` | Adds a skin with the given name to the drop-down. *untested* |
| void | `parse_skin_data(name, data)` | Stores skin data read from a file under the given name. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `get_selected_skin()` | Returns the name of the selected skin. *untested* |
| void | `select_skin_option(name)` | Selects the named skin in the drop-down. *untested* |
| void | `on_color_changed(color)` | Handles a colour change from one of the skin colour buttons. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
