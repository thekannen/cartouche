# SaveSystem

Static functions that save and load map files and upgrade older save formats.

Extends: (none) · Script: `scripts/save/save_system.gd`

## Description

Static functions that save and load map files and upgrade older save formats. Global exposes it as the Save constant. Mods use make_map_data to read the map as a dictionary.

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `SAVE_PATH` | `"user://maps/"` | The folder maps are saved to by default. *untested* |
| `BACKUP_PATH` | `"user://maps/backup/"` | The folder automatic backups are written to. *untested* |
| `MAP_EXTENSION` | `"wonderdraft_map"` | The map file extension, without a dot. *untested* |
| `SAVE_VERSION` | `15` | The current map file format version. *untested* |
| `SaveAtom` | *set in code* | The script that performs a save on a thread. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `static get_absolute_save_path()` | Returns the absolute path of the default maps folder on disk. *untested* |
| void | `static save(path)` | Starts saving the map to a path on a worker thread. *untested* |
| void | `static load(path)` | Reads a map file and builds the map from it, upgrading older formats. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `static make_map_data()` | Returns the open map as the dictionary that is written to a map file. *untested* |
| void | `static clean_backups()` | Deletes the oldest backups beyond the configured limit. *untested* |
| void | `static queue_backup()` | Schedules an automatic backup of the open map. *untested* |
| void | `static convert_to_v2(data)` | Upgrades loaded map data to version 2 of the file format. *untested* |
| void | `static convert_to_v3(data)` | Upgrades loaded map data to version 3 of the file format. *untested* |
| void | `static convert_to_v4(data)` | Upgrades loaded map data to version 4 of the file format. *untested* |
| void | `static convert_to_v5(data)` | Upgrades loaded map data to version 5 of the file format. *untested* |
| void | `static convert_to_v6(data)` | Upgrades loaded map data to version 6 of the file format. *untested* |
| void | `static convert_to_v7(data)` | Upgrades loaded map data to version 7 of the file format. *untested* |
| void | `static convert_to_v8(data)` | Upgrades loaded map data to version 8 of the file format. *untested* |
| void | `static convert_to_v9(data)` | Upgrades loaded map data to version 9 of the file format. *untested* |
| void | `static convert_to_v12(data)` | Upgrades loaded map data to version 12 of the file format. *untested* |
| void | `static convert_to_v14(data)` | Upgrades loaded map data to version 14 of the file format. *untested* |
| void | `static convert_to_v15(data)` | Upgrades loaded map data to version 15 of the file format. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
