# Global

The main autoload singleton holding editor-wide state: the open map's path and size, the loaded asset tables, preferences, and the references to the editor, canvas and cursor.

Extends: [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) · Script: `scripts/global.gd` · Node: `/root/global`

## Description

The main autoload singleton holding editor-wide state: the open map's path and size, the loaded asset tables, preferences, and the references to the editor, canvas and cursor. It also loads asset packs and handles quitting. Mods read it constantly and write to it carefully.

## Signals

| Signal | Description |
| --- | --- |
| `on_editor_ready()` | Emitted once the editor scene has finished setting itself up; the editor is available from then on. *untested* |
| `load_finished()` | Emitted when an asset load or reload has finished and the asset tables are up to date. *untested* |

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `custom_user_path` |  | Replacement for the user data folder when the user chose a custom assets directory, or null. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `user_assets_path` | `"user://assets/"` | The user's asset pack folder. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `user_themes_path` | `"user://themes/"` | The user's theme folder. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `user_brushes_path` | `"user://brushes/"` | The user's custom brush folder. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `default_packs_path` | `"res://packs/"` | The folder holding the asset packs that ship with the game. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `first_time_safe_size` (onready) | `Vector2(1024, 600)` | Window size used on first run before a saved size exists. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `button_size` (onready) | `Vector2(96, 32)` | The standard size of dialog buttons. *untested* |
| [ConfigFile](https://docs.godotengine.org/en/3.0/classes/class_configfile.html) | `config` |  | The user's saved settings file, loaded at start-up and written on quit. *untested* |
| bool | `is_exported` | `false` | True when running from the shipped game rather than from the project. *untested* |
| bool | `is_exporting` | `false` | True while a map image export is running. (verified: live 2026-11-30) |
| bool | `is_saving` | `false` | True while a map save is in progress. *untested* |
| bool | `is_extracting` | `false` | True while an asset or file extraction is in progress. *untested* |
| bool | `is_generating` | `false` | True while the land generator is running. (verified: live 2026-11-30) |
| bool | `is_backup_queued` | `false` | True while an automatic backup is waiting to be written. *untested* |
| bool | `is_modified` | `false` | True when the open map has unsaved changes. (verified: live 2026-11-29) |
| bool | `is_creating` | `false` | True when a map is open for editing. (verified: live 2026-11-29) |
| bool | `is_logging` | `false` | True when verbose logging is turned on. *untested* |
| bool | `is_reloading` | `false` | True while the asset tables are being rebuilt. *untested* |
| bool | `is_windows` | `false` | True on Windows. *untested* |
| bool | `is_osx` | `false` | True on macOS. *untested* |
| bool | `is_hidpi` | `false` | True on a high-density display. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `recently_opened` | `[]` | Paths of recently opened maps, newest first. *untested* |
| int | `map_width` | `1024` | Width of the open map in pixels. *untested* |
| int | `map_height` | `1024` | Height of the open map in pixels. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `map_theme` |  | The theme applied to the open map. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `map_file_path` |  | Path of the open map's file, or null for a map that has not been saved. (verified: live 2026-11-29) |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `map_data` |  | The loaded map's data while it is being opened. *untested* |
| [Editor](Editor.md) | `editor` |  | The main editor node. *untested* |
| [Theme](https://docs.godotengine.org/en/3.0/classes/class_theme.html) | `skin` |  | The interface skin in use. *untested* |
| [Http](Http.md) | `http` |  | The update-check node. *untested* |
| [Canvas](Canvas.md) | `canvas` |  | The open map's canvas, or null when no map is open. *untested* |
| [Cursor](Cursor.md) | `cursor` |  | The brush cursor drawn over the map. *untested* |
| [PaintGround](PaintGround.md) | `paint_ground` |  | The ground painting tool. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `water_textures` | `{}` | Water textures from all loaded packs, keyed by name. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `ground_textures` | `{}` | Ground textures from all loaded packs, keyed by name. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `pattern_textures` | `{}` | Pattern textures from all loaded packs, keyed by name. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `frame_textures` | `{}` | Map frame textures from all loaded packs, keyed by name. (verified: live 2026-11-30) |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `frame_data` | `{}` | Nine-patch settings for the frame textures, keyed by name. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `box_textures` | `{}` | Text box textures from all loaded packs, keyed by name. (verified: live 2026-11-30) |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `box_data` | `{}` | Nine-patch settings for the box textures, keyed by name. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `sprites_lookup` | *set in code* | Every loaded symbol texture, grouped by kind (symbols, trees, mountains) and then by set. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `default_texture_cache` | `{}` | Textures loaded from the built-in files, keyed by path. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `custom_texture_cache` | `{}` | Textures loaded from user asset packs, keyed by path. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `symbol_sets` | `{}` | Settings for each tree or mountain set, such as radius and offset. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `symbol_data` | `{}` | Per-symbol settings for each symbol folder. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `path_styles` | `[]` | The loaded path style textures. (verified: live 2026-11-30) |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `border_styles` | `[]` | The loaded region border style textures. (verified: live 2026-11-30) |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `fonts` | `{}` | Fonts from all loaded packs, keyed by name. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `names` | `{}` | Name lists for the name generator, keyed by list name. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `input_map` | `{}` | The editor's input actions and their current bindings. *untested* |
| int | `object_id` | `0` | The last map object id handed out. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `object_map` | `{}` | Map objects keyed by their id. *untested* |
| int | `symbol_layer_offset` | `5` | Index of the default symbol layer within the layer lists. *untested* |
| bool | `symbol_layers_enabled` | `false` | True when the symbol layers feature is turned on. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `symbol_layer_names` | `[ "+5", "+4", "+3", "+2", "+1", "Default", "-1", "-2", "-3"…` | Display names of the symbol layers. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `symbol_layer_vis` | `[ true, true, true, true, true, true, true, true, true, tru…` | Visibility flag of each symbol layer. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `symbol_layer_lock` | `[ false, false, false, false, false, false, false, false, f…` | Lock flag of each symbol layer. *untested* |
| bool | `enable_auto_backup` | `true` | True when automatic backups are enabled. *untested* |
| int | `auto_backup_frequency` | `5` | Minutes between automatic backups. *untested* |
| int | `auto_backup_limit` | `10` | How many automatic backups are kept. *untested* |
| float | `auto_backup_timer` | `0` | Seconds since the last automatic backup. *untested* |
| bool | `play_save_sound` | `true` | True when a sound plays after saving. *untested* |
| bool | `has_unbackuped_changes` | `false` | True when the map changed since the last backup. *untested* |
| bool | `use_optimized_landmass_shader` | `false` | True when the faster landmass shader is chosen in preferences. *untested* |
| int | `optimized_landmass_shader_level` | `2` | Quality level for the optimized landmass shader. *untested* |
| float | `coastal_pattern_scale` | `1.0` | Scale of the coastal pattern texture. *untested* |
| bool | `simple_custom_colors_preview` | `false` | True when custom colour previews use the simple shader. *untested* |
| int | `export_chunk_size` | `1024` | Tile size in pixels used when exporting large images. *untested* |
| float | `viewport_scale` | `1.0` | The display scaling factor for the map view. *untested* |
| float | `rotation_step` | `5.0` | Degrees a symbol rotates per rotation key press. *untested* |
| bool | `clickless_spacebar_panning` | `false` | True when holding space pans the map without a click. *untested* |
| bool | `owl_mode` | `false` | True when the map was started from the one-click Owl option. *untested* |
| bool | `preload_all_assets` | `false` | True when every asset pack loads at start-up. *untested* |
| bool | `are_all_loaded` | `false` | True once every asset pack has been loaded. *untested* |
| bool | `default_not_symbols_loaded` | `false` | True once the built-in textures other than symbols are loaded. *untested* |
| bool | `default_symbols_loaded` | `false` | True once the built-in symbols are loaded. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `loaded` | `[]` | Names of the user asset packs loaded so far. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `loaded_defaults` | `[]` | Names of the built-in packs loaded so far. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `default_packs` |  | Names of the built-in packs available. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `custom_packs` |  | Names of the user asset packs available. *untested* |
| bool | `fit_map_to_screen_on_open` | `true` | True when opening a map fits it to the window. *untested* |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `landmass_clipping` |  | The land copied by the clipboard tools, or null. *untested* |
| bool | `equirectangular_water` | `false` | True when water textures wrap for an equirectangular map. *untested* |
| bool | `is_sequential_saving` | `false` | True when saves create numbered files instead of overwriting. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `default_hotkeys` | `{}` | The built-in keyboard shortcuts. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `hotkey_overrides` | `{}` | Keyboard shortcuts the user has changed. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `VERSION` | `"1.1.8.2"` | The full game version. *untested* |
| `STABLE_VERSION` | `"1.1.8"` | The game version used for update comparison. *untested* |
| `common` | *set in code* | The shared helper script. *untested* |
| `PCKDirectory` | *set in code* | The script for reading the game's packed files. *untested* |
| `Save` | *set in code* | The map save and load script. *untested* |
| `MountainShader` | *set in code* | Shader that tints mountain symbols. *untested* |
| `CustomColorsShader` | *set in code* | Shader for symbols with three custom colours. *untested* |
| `CustomColors2Shader` | *set in code* | Shader for symbols using the second custom colour mode. *untested* |
| `CustomColorsPreviewShader` | *set in code* | Shader that previews custom colours. *untested* |
| `OutlineShader` | *set in code* | Shader that draws an outline around a symbol. *untested* |
| `NormalShader` | *set in code* | Shader for normal blending. *untested* |
| `AdditiveShader` | *set in code* | Shader for additive blending. *untested* |
| `ColorizeShader` | *set in code* | Shader that tints an image a single colour. *untested* |
| `LandmassShader` | *set in code* | The main landmass shader. *untested* |
| `LandmassOptimizedShader` | *set in code* | The faster landmass shader. *untested* |
| `HeightmapShader` | *set in code* | Shader that renders land height as an image. *untested* |
| `WaterShader` | *set in code* | The water shader. *untested* |
| `WaterTintableShader` | *set in code* | The water shader that accepts a tint. *untested* |
| `FontMaterial` | *set in code* | Material for ordinary label text. *untested* |
| `FontSDFShader` | *set in code* | Shader for sharpened label text. *untested* |
| `FontSDFMaterial` | *set in code* | Material for sharpened label text. *untested* |
| `CONFIG_FILE` | `"user://config.ini"` | Location of the user settings file. *untested* |
| `SYMBOLS_FILE` | `"/.wonderdraft_symbols"` | Name of the per-folder symbol settings file. *untested* |
| `NINE_PATCH_FILE` | `"/.wonderdraft_9patch"` | Name of the per-folder nine-patch settings file. *untested* |
| `THEMES_PATH` | `"res://themes/"` | Location of the built-in themes. *untested* |
| `EXTERNAL_IMAGE_EXTENSION` | `"png"` | File extension of images in user packs. *untested* |
| `INTERNAL_IMAGE_EXTENSION` | `"wonderdraft_image"` | File extension of images in the built-in packs. *untested* |
| `THEME_EXTENSION` | `"wonderdraft_theme"` | File extension of theme files. *untested* |
| `MAP_FILE_FILTER` | `"Map (*.wonderdraft_map)\|*.wonderdraft_map\|"` | File dialog filter for map files. *untested* |
| `OSX_MAP_FILE_FILTER` | `"wonderdraft_map"` | File dialog filter for map files on macOS. *untested* |
| `IMAGE_FILE_FILTER` | `"All supported formats (*.jpg, *.jpeg, *.png)\|*.jpg;*.jpeg;…` | File dialog filter for image files. *untested* |
| `OSX_IMAGE_FILE_FILTER` | `"jpg,png"` | File dialog filter for image files on macOS. *untested* |
| `ignored_actions` | `["ui_accept", "ui_select", "ui_cancel", "ui_focus_next", "u…` | Input actions left out of the hotkey settings. *untested* |

## Enums

| Name | Values | Description |
| --- | --- | --- |
| `ExportImageType` | `Normal, TwoZoom, Multiplane, Heightmap` | Enum of export image kinds: Normal, TwoZoom, Multiplane and Heightmap. *untested* |
| `ShaderMode` | `Normal, Additive` | Enum of blending modes: Normal and Additive. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `on_files_dropped(files, screen)` | Handles files dropped onto the window, opening a map or embedding a PNG. *untested* |
| bool | `is_busy()` | Returns true while a save, backup, export, generation or extraction is running. *untested* |
| void | `try_load_threaded(bundle)` | Loads the listed packs from a worker thread; takes one array of the four load arguments. *untested* |
| void | `try_load(load_default_symbols, load_default_not_symbols, default_packs_to_load, custom_packs_to_load)` | Loads the built-in symbols, textures and the named packs that are not loaded yet. *untested* |
| void | `load_all(stub = null)` | Loads every built-in and user pack that is not yet loaded. *untested* |
| void | `unload()` | Clears the asset tables and frees the open map's canvas. *untested* |
| void | `reload()` | Unloads and reloads every asset, then reopens the current map. *untested* |
| void | `init_welcome()` | Shows the first-run welcome dialog. *untested* |
| void | `init_from_config()` | Applies the saved window settings from the config file. *untested* |
| void | `load_assets(path, image_extension, use_pck)` | Loads both symbols and other textures from one pack folder. *untested* |
| void | `load_not_symbols(path, image_extension, use_pck)` | Loads the textures, frames, boxes, fonts and name lists from a pack folder. *untested* |
| void | `load_symbols(path, image_extension, use_pck)` | Loads the symbol, tree and mountain textures from a pack folder. *untested* |
| void | `save_display_information()` | Stores the current window size and position in the config. *untested* |
| void | `save_config()` | Writes the config to disk. *untested* |
| void | `handle_quit()` | Handles a quit request, offering to save an unsaved map first. *untested* |
| void | `safe_quit()` | Waits for any save to finish, then quits. *untested* |
| [Editor](Editor.md) | `get_editor()` | Returns the editor node. *untested* |
| void | `parse_config()` | Applies preferences stored in the config, such as the custom assets directory. *untested* |
| void | `setup_cursors()` | Prepares the custom mouse cursors. *untested* |
| void | `set_ground_color(color)` | Selects a ground colour for the ground painting tool and turns its eraser off. *untested* |
| void | `set_ground_color_eraser()` | Switches the ground painting tool to its eraser. *untested* |
| void | `set_cursor(type)` | Sets the mouse cursor shape shown over the map. *untested* |
| int | `get_cursor()` | Returns the mouse cursor shape currently shown over the map. *untested* |
| void | `open_map(path)` | Opens a map file, makes it the current map and adds it to the recent list. (verified: live 2026-11-29) |
| void | `save_map(path = null)` | Saves the map to a path, or with no path applies the sequential-save naming. (verified: live 2026-11-29) |
| void | `add_to_recently_opened(path)` | Puts a map path at the front of the recent maps list and updates the Open Recent menu. *untested* |
| void | `set_modified()` | Marks the map as changed and updates the window title. *untested* |
| void | `set_titlebar_name(var path, var modified = false)` | Sets the window title from a map path, with a star when modified. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `get_font_data(font)` | Returns the label panel's data for a font, or for the first font if unknown. *untested* |
| void | `load_theme(file_name)` | Loads a theme by name from the user or built-in theme folders and applies it. *untested* |
| void | `save_theme(theme, name)` | Writes a theme dictionary to the user theme folder under a name. *untested* |
| void | `parse_theme_colors(theme)` | Converts the colour entries of a loaded theme dictionary from text to Color values. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `extract_theme()` | Returns the editor's current look as a theme dictionary. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `extract_layers()` | Returns the symbol layer settings (enabled, names, visibility, lock) as a dictionary for saving. *untested* |
| bool | `is_input_pressed(alias, interval)` | Returns true if an input action is held and the given interval in milliseconds has passed since it last returned true. *untested* |
| [Texture](https://docs.godotengine.org/en/3.0/classes/class_texture.html) | `find_texture_by_name(set, set_name, sprite_name)` | Returns the texture with the given name from a symbol set, or null. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `create_symbol_meta_file(path, lookup, set)` | Writes the per-symbol settings file for a symbol folder and returns its data. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `create_symbol_set_meta_file(path, name, texture)` | Writes the settings file for a tree or mountain set and returns its data. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `create_nine_patch_meta_file(path, lookup)` | Writes a nine-patch settings file for a folder of textures and returns its data. *untested* |
| void | `repair_symbol_meta_file(data, path, lookup, set)` | Fills in missing entries of a symbol settings file for a folder. *untested* |
| int | `issue_id(object)` | Gives a map object a new id, registers it, and returns the id. *untested* |
| void | `set_id(object, id)` | Registers a map object under the given id and stores the id on the node. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `get_by_id(id)` | Returns the map object with the given id, or null. *untested* |
| void | `delete_by_id(id)` | Frees the map object with the given id and forgets it. *untested* |
| void | `queue_delete_by_id(id)` | Queues the map object with the given id for deletion and forgets it. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `get_zoom()` | Returns the map camera's current zoom. *untested* |
| [Shader](https://docs.godotengine.org/en/3.0/classes/class_shader.html) | `get_shader(mode)` | Returns the shader for a ShaderMode value, or null. *untested* |
| void | `show_meta_error(file)` | Shows an alert that a symbol or texture settings file is malformed. *untested* |
| void | `save_default_hotkeys()` | Records the built-in shortcuts so overrides can be reset. *untested* |
| void | `change_hotkeys(modified_hotkeys)` | Applies a dictionary of changed shortcuts, remapping each action and saving it to the config. *untested* |
| void | `remap_hotkey(hotkey, event)` | Replaces the key binding of an input action with one event. *untested* |
| int | `layer_to_z_index(layer)` | Converts a symbol layer number to the z_index used to draw it. *untested* |
| int | `z_index_to_layer(index)` | Converts a symbol's z_index to its layer number. *untested* |
| bool | `is_object_locked(object)` | Returns true if the symbol's layer is locked. *untested* |
| void | `set_unlock_symbol_scale_limits(value)` | Turns the extended symbol scale limits on or off. *untested* |
| void | `open_manual()` | Opens the online manual in the browser. *untested* |

## Notes

Tutorials: [Reading the map](../../tutorials/reading-the-map.md), [Reacting to map open and save](../../tutorials/reacting-to-map-open-and-save.md).

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
