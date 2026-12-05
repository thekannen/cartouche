# Editor

The root of the editor interface: menu bar, toolbar, side panel, map view and every dialog.

Extends: [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) · Script: `scripts/ui/editor.gd` · Node: `/root/Editor`

## Description

The root of the editor interface: menu bar, toolbar, side panel, map view and every dialog. Mods use it to reach those controls, show warnings and errors, switch tool layers, and open or create maps through the same prompts the user sees.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [ButtonGroup](https://docs.godotengine.org/en/3.0/classes/class_buttongroup.html) | `toolbar_group` |  | The button group shared by the tool buttons; its pressed button is the user's current tool. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `water_layer_tools` (onready) | *set at start-up* | The group of water tool buttons, shown while the water layer is chosen. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `land_layer_tools` (onready) | *set at start-up* | The group of land tool buttons, shown while the land layer is chosen. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `paths_layer_tools` (onready) | *set at start-up* | The group of paths tool buttons, shown while the paths layer is chosen. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `symbols_layer_tools` (onready) | *set at start-up* | The group of symbols tool buttons, shown while the symbols layer is chosen. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `territories_layer_tools` (onready) | *set at start-up* | The group of territories tool buttons, shown while the territories layer is chosen. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `labels_layer_tools` (onready) | *set at start-up* | The group of labels tool buttons, shown while the labels layer is chosen. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `overlay_layer_tools` (onready) | *set at start-up* | The group of overlay tool buttons, shown while the overlay layer is chosen. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `splash_container` (onready) | `$SplashContainer` | The start screen container, visible until a map is open. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `splash` (onready) | `$SplashContainer/Splash` | The start screen content. *untested* |
| [Label](https://docs.godotengine.org/en/3.0/classes/class_label.html) | `version` (onready) | `$SplashContainer/Splash/Version` | The version label on the start screen. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `update` (onready) | `$VBoxContainer/Menu_Bar/HBoxContainer/Menu_Bar_Shelf/Update…` | The update button in the menu bar. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `menu_bar` (onready) | `$VBoxContainer/Menu_Bar` | The top menu bar. *untested* |
| [MenuButton](https://docs.godotengine.org/en/3.0/classes/class_menubutton.html) | `menu_button` (onready) | `$VBoxContainer/Menu_Bar/HBoxContainer/MenuButton` | The main menu button, whose popup lists Save As, Preferences and the other file items. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `new_button` (onready) | `$VBoxContainer/Menu_Bar/HBoxContainer/New_Button` | The New button in the menu bar. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `open_button` (onready) | `$VBoxContainer/Menu_Bar/HBoxContainer/Open_Button` | The Open button in the menu bar. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `save_button` (onready) | `$VBoxContainer/Menu_Bar/HBoxContainer/Save_Button` | The Save button in the menu bar. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `import_button` (onready) | `$VBoxContainer/Menu_Bar/HBoxContainer/Import_Button` | The Import button in the menu bar. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `export_button` (onready) | `$VBoxContainer/Menu_Bar/HBoxContainer/Export_Button` | The Export button in the menu bar. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `theme_button` (onready) | `$VBoxContainer/Menu_Bar/HBoxContainer/Theme_Button` | The Theme button in the menu bar. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `assets_button` (onready) | `$VBoxContainer/Menu_Bar/HBoxContainer/Assets_Button` | The Assets button in the menu bar. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `undo_button` (onready) | `$VBoxContainer/Menu_Bar/HBoxContainer/Undo_Button` | The Undo button in the menu bar. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `redo_button` (onready) | `$VBoxContainer/Menu_Bar/HBoxContainer/Redo_Button` | The Redo button in the menu bar. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `pan_button` (onready) | `$VBoxContainer/Menu_Bar/HBoxContainer/Menu_Bar_Shelf/Pan_Bu…` | The Pan button in the menu bar. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `zoom_button` (onready) | `$VBoxContainer/Menu_Bar/HBoxContainer/Menu_Bar_Shelf/Zoom_B…` | The Zoom button in the menu bar. *untested* |
| [OptionButton](https://docs.godotengine.org/en/3.0/classes/class_optionbutton.html) | `zoom_options` (onready) | `$VBoxContainer/Menu_Bar/HBoxContainer/Menu_Bar_Shelf/Zoom_O…` | The zoom level drop-down in the menu bar. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `main_panel` (onready) | `$VBoxContainer/HBoxContainer` | The container holding the tool panel, map view and side panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `tools_panel` (onready) | `$VBoxContainer/HBoxContainer/Tools_Panel` | The toolbar panel on the left. *untested* |
| [Canvas](Canvas.md) | `canvas` (onready) | `$VBoxContainer/HBoxContainer/Map_Container/Viewport/Canvas` | The map canvas. *untested* |
| [CanvasContainer](CanvasContainer.md) | `map_container` (onready) | `$VBoxContainer/HBoxContainer/Map_Container` | The container that shows the map, with its camera and zoom. *untested* |
| [Viewport](https://docs.godotengine.org/en/3.0/classes/class_viewport.html) | `viewport` (onready) | `$VBoxContainer/HBoxContainer/Map_Container/Viewport` | The viewport the map is drawn in. *untested* |
| [ContextualPanel](ContextualPanel.md) | `context_panel` (onready) | `$VBoxContainer/HBoxContainer/Contextual_Panel` | The side panel that shows the options for the current tool. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `panel_buttons` (onready) | `$VBoxContainer/HBoxContainer/Contextual_Panel/HBoxContainer…` | The row of buttons that switch side panel tabs. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `water_tools` (onready) | `$VBoxContainer/HBoxContainer/Tools_Panel/Tools_Sort/GridCon…` | The toolbar button that switches to the water layer. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `land_tools` (onready) | `$VBoxContainer/HBoxContainer/Tools_Panel/Tools_Sort/GridCon…` | The toolbar button that switches to the land layer. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `paths_tools` (onready) | `$VBoxContainer/HBoxContainer/Tools_Panel/Tools_Sort/GridCon…` | The toolbar button that switches to the paths layer. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `symbols_tools` (onready) | `$VBoxContainer/HBoxContainer/Tools_Panel/Tools_Sort/GridCon…` | The toolbar button that switches to the symbols layer. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `territories_tools` (onready) | `$VBoxContainer/HBoxContainer/Tools_Panel/Tools_Sort/GridCon…` | The toolbar button that switches to the territories layer. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `labels_tools` (onready) | `$VBoxContainer/HBoxContainer/Tools_Panel/Tools_Sort/GridCon…` | The toolbar button that switches to the labels layer. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `overlay_tools` (onready) | `$VBoxContainer/HBoxContainer/Tools_Panel/Tools_Sort/GridCon…` | The toolbar button that switches to the overlay layer. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `water_vis` (onready) | `$VBoxContainer/HBoxContainer/Tools_Panel/Tools_Sort/GridCon…` | The checkbox that shows or hides the water layer. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `land_vis` (onready) | `$VBoxContainer/HBoxContainer/Tools_Panel/Tools_Sort/GridCon…` | The checkbox that shows or hides the land layer. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `paths_vis` (onready) | `$VBoxContainer/HBoxContainer/Tools_Panel/Tools_Sort/GridCon…` | The checkbox that shows or hides the paths layer. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `symbols_vis` (onready) | `$VBoxContainer/HBoxContainer/Tools_Panel/Tools_Sort/GridCon…` | The checkbox that shows or hides the symbols layer. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `territories_vis` (onready) | `$VBoxContainer/HBoxContainer/Tools_Panel/Tools_Sort/GridCon…` | The checkbox that shows or hides the territories layer. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `labels_vis` (onready) | `$VBoxContainer/HBoxContainer/Tools_Panel/Tools_Sort/GridCon…` | The checkbox that shows or hides the labels layer. *untested* |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `overlay_vis` (onready) | `$VBoxContainer/HBoxContainer/Tools_Panel/Tools_Sort/GridCon…` | The checkbox that shows or hides the overlay layer. *untested* |
| [LoadingBar](LoadingBar.md) | `loading_bar` (onready) | `$Loading_Bar` | The loading bar shown while a map loads. *untested* |
| [GenerateProgressPopup](GenerateProgressPopup.md) | `generate_progress_popup` (onready) | `$Generate_Progress_Popup` | The popup shown while land is generated. *untested* |
| [Popup](https://docs.godotengine.org/en/3.0/classes/class_popup.html) | `convert_progress_popup` (onready) | `$Convert_Progress_Popup` | The popup shown while map data is extracted or reassembled. *untested* |
| [Popup](https://docs.godotengine.org/en/3.0/classes/class_popup.html) | `export_popup` (onready) | `$Export_Progress_Popup` | The popup shown while a map is exported. *untested* |
| [WelcomeDialog](WelcomeDialog.md) | `welcome_dialog` (onready) | `$Welcome_Dialog` | The welcome dialog. *untested* |
| [HelpDialog](HelpDialog.md) | `help_dialog` (onready) | `$Help_Dialog` | The help dialog. *untested* |
| [NewMapDialog](NewMapDialog.md) | `new_map_dialog` (onready) | `$New_Map_Dialog` | The new map dialog. *untested* |
| [ResizeMapDialog](ResizeMapDialog.md) | `resize_map_dialog` (onready) | `$Resize_Map_Dialog` | The map resize dialog. *untested* |
| [FileDialog](https://docs.godotengine.org/en/3.0/classes/class_filedialog.html) | `open_dialog` (onready) | `$Open_Dialog` | The file dialog for opening a map. *untested* |
| [FileDialog](https://docs.godotengine.org/en/3.0/classes/class_filedialog.html) | `save_dialog` (onready) | `$Save_Dialog` | The file dialog for saving a map. *untested* |
| [FileDialog](https://docs.godotengine.org/en/3.0/classes/class_filedialog.html) | `import_dialog` (onready) | `$Import_Dialog` | The file dialog for importing a heightmap image. *untested* |
| [ExportOptionsDialog](ExportOptionsDialog.md) | `export_options_dialog` (onready) | `$Export_Options_Dialog` | The export options dialog. *untested* |
| [ExportDialog](ExportDialog.md) | `export_dialog` (onready) | `$Export_Dialog` | The export file dialog. *untested* |
| [NamingDialog](NamingDialog.md) | `naming_dialog` (onready) | `$Naming_Dialog` | The naming dialog. *untested* |
| [ColorDialog](ColorDialog.md) | `color_dialog` (onready) | `$Color_Dialog` | The colour dialog. *untested* |
| [ThemeDialog](ThemeDialog.md) | `theme_dialog` (onready) | `$Theme_Dialog` | The theme dialog. *untested* |
| [AssetsDialog](AssetsDialog.md) | `assets_dialog` (onready) | `$Assets_Dialog` | The asset pack dialog. *untested* |
| [QuitSaveDialog](QuitSaveDialog.md) | `quit_save_dialog` (onready) | `$Quit_Save_Dialog` | The save-before-continuing dialog. *untested* |
| [PreferencesDialog](PreferencesDialog.md) | `preferences_dialog` (onready) | `$Preferences_Dialog` | The preferences dialog. *untested* |
| [WarningDialog](WarningDialog.md) | `warning_dialog` (onready) | `$Warning_Dialog` | The warning dialog. *untested* |
| [ErrorDialog](ErrorDialog.md) | `error_dialog` (onready) | `$Error_Dialog` | The error dialog. *untested* |
| [NewsDialog](NewsDialog.md) | `news_dialog` (onready) | `$News_Dialog` | The news dialog. *untested* |
| [UpdateDialog](UpdateDialog.md) | `update_dialog` (onready) | `$Update_Dialog` | The update dialog. *untested* |
| [AreaCreatorDialog](AreaCreatorDialog.md) | `area_creator_dialog` (onready) | `$Area_Creator_Dialog` | The detail map dialog. *untested* |
| [InspectDialog](InspectDialog.md) | `inspect_dialog` (onready) | `$Inspect_Dialog` | The inspect dialog. *untested* |
| [ZoomDialog](ZoomDialog.md) | `zoom_dialog` (onready) | `$Zoom_Dialog` | The zoom dialog. *untested* |
| [Http](Http.md) | `http` (onready) | `$HTTPRequest` | The node that checks for updates and news over the network. *untested* |
| [SaveIndicator](SaveIndicator.md) | `save_indicator` (onready) | `$VBoxContainer/HBoxContainer/Map_Container/Save_Indicator` | The indicator shown over the map while it saves. *untested* |
| int | `layer` |  | The tool layer currently chosen, as a ToolLayer value. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `layer_map` |  | The seven layer tool groups, in ToolLayer order. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `layer_buttons` |  | The seven layer toolbar buttons, in ToolLayer order. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `toolbar_buttons_lookup` |  | Maps each toolbar button to its icon, small icon, size and tooltip text. *untested* |
| [FuncRef](https://docs.godotengine.org/en/3.0/classes/class_funcref.html) | `import_method` |  | The function that receives the file chosen in the import dialog. *untested* |
| [PopupMenu](https://docs.godotengine.org/en/3.0/classes/class_popupmenu.html) | `open_recent_menu` |  | The Open Recent submenu of the main menu. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `queued_map_path` |  | The map path waiting to open once any unsaved changes are dealt with. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `hotkey_map` | *set in code* | Maps each tool hotkey action to its layer and toolbar button name. *untested* |

## Enums

| Name | Values | Description |
| --- | --- | --- |
| `ToolLayer` | `WATER, LAND, PATHS, SYMBOLS, TERRITORIES, LABELS, OVERLAY` | The seven tool layers, in order: water, land, paths, symbols, territories, labels, overlay. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `set_map_size(width, height, reset)` | Sets the canvas size; with reset true it also resets the canvas, effects panel and water panel. *untested* |
| void | `set_layer(layer)` | Chooses the active tool layer, given as a ToolLayer value, and shows that layer's tool buttons. *untested* |
| void | `set_context_panel(enable, type = null)` | Shows the side panel for a given panel type when enable is true, or hides the tool panel. *untested* |
| void | `setup_map_save_paths()` | Points the open, save and import dialogs at the remembered or default folders. *untested* |
| void | `apply_theme(theme)` | Applies a map theme dictionary to the water, ground, effects, path, label and symbol settings. *untested* |
| void | `reload_assets()` | Reloads all asset packs by restarting the editor scene; unsaved work is lost. *untested* |
| void | `self_update()` | Starts the external updater program and quits Wonderdraft. *untested* |
| void | `adjust_dialog_buttons()` | Sets the minimum button size on the file dialogs. *untested* |
| void | `show_warning_ok(text)` | Shows the warning dialog with the given text and an OK button. *untested* |
| void | `show_warning_yes_no(text, yes_callback, no_callback = null)` | Shows the warning dialog with Yes and No buttons that call the given callbacks. *untested* |
| void | `show_error_ok(title, description, text)` | Shows the error dialog with the given title, description and text. *untested* |
| void | `on_window_focus()` | Refreshes the file lists in the open, save, import and export dialogs when the window regains focus. *untested* |
| void | `update_symbol_scale_limits()` | Refreshes the symbol panel's scale limits after the unlock preference changes. *untested* |
| void | `setup_toolbar()` | Builds the lookup of toolbar buttons and their icons. *untested* |
| void | `generate_toolbar_lookup(toolset)` | Adds the buttons of one toolbar group to the toolbar lookup. *untested* |
| void | `unpress_toolbar_button()` | Releases the currently pressed tool button. *untested* |
| void | `set_toolbar_display(option)` | Sets how toolbar buttons show: 0 text only, 1 small icons, 2 large icons. *untested* |
| void | `add_menu_buttons()` | Builds the entries of the main menu. *untested* |
| void | `on_menu_index(index)` | Runs the main menu item at the given index, unless the editor is busy. *untested* |
| void | `on_open_recent_menu_index(index)` | Opens the recent map at the given index in the Open Recent menu. *untested* |
| void | `enable_menu_buttons(value)` | Enables or disables the buttons and menu items that need an open map. *untested* |
| void | `update_open_recent(recently_opened)` | Refreshes the Open Recent menu from a list of map paths. *untested* |
| void | `show_community_links()` | Shows the community links dialog. *untested* |
| void | `safe_new_map()` | Opens the New Map dialog, asking to save first when the map has unsaved changes. (verified: live 2026-11-29) |
| void | `safe_open()` | Opens the map chooser, asking to save first when the map has unsaved changes. *untested* |
| void | `safe_queued_open(path)` | Opens the map at the given path, asking to save first when the map has unsaved changes. *untested* |
| void | `safe_create_area()` | Opens the detail map dialog, asking to save first when the map has unsaved changes. *untested* |
| void | `safe_reload_assets()` | Reloads assets, asking to save first when the map has unsaved changes. *untested* |
| void | `safe_self_update()` | Opens the web page where purchased copies are downloaded. *untested* |
| void | `show_open_map_dialog()` | Shows the dialog for choosing a map to open. *untested* |
| void | `show_save_map_dialog(quit_save = false)` | Shows the save dialog and saves the map to the chosen path, adding the map extension if missing. *untested* |
| void | `show_extract_map_data()` | Asks for a map file and extracts its data to text. *untested* |
| void | `extract_map_data(path)` | Writes a map file's contents to a text file, with its images saved beside it, for editing outside the game. *untested* |
| void | `show_reassemble_map()` | Asks for an extracted text file and rebuilds a map from it. *untested* |
| void | `reassemble_map(path)` | Rebuilds a map file from extracted text and images, asking where to save it. *untested* |
| void | `open_queued_map()` | Opens the map whose path was stored in queued_map_path. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `zenity_open_dialog(title, filter, dir)` | Shows a zenity file-open dialog on Linux and returns the chosen path. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `zenity_save_dialog(title, filter)` | Shows a zenity file-save dialog on Linux and returns the chosen path. *untested* |
| void | `update_skin()` | Applies the chosen interface skin colours to the theme, layer checkboxes and background. *untested* |
| void | `rest_of_the_owl()` | Sets up the guided map start: selects the land brush, shows the Warlock panel and hides the toolbar. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
