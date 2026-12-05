# PckDirectory

A read-only stand-in for Godot's Directory that lists the folders inside Wonderdraft's pack files, which Wonderdraft uses to find its built-in asset folders.

Extends: [Directory](https://docs.godotengine.org/en/3.0/classes/class_directory.html) · Script: `scripts/save/pck_directory.gd`

## Description

A read-only stand-in for Godot's Directory that lists the folders inside Wonderdraft's pack files, which Wonderdraft uses to find its built-in asset folders. Mods have no need for it, and must never use it to read or copy Wonderdraft's own art. Its methods for reading files out of the pack are left out of this reference.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `files` | `{}` | The index of packed files, keyed by directory path. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `file_to_pck` | `{}` | Maps each packed file to the pack file that holds it. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `list_dirs` | `[]` | Folder names found by the current listing. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `list_files` | `[]` | File names found by the current listing. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `cur_dir` | `"res://"` | The folder the listing is positioned in. *untested* |
| bool | `is_cur_dir` | `false` | True when the last entry returned by get_next is a folder. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `reset()` | Clears the index of packed files. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `get_raw()` | Returns the raw file index. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `get_pck_files(pck_path)` | Returns the file index of one pack file. *untested* |
| void | `add_pck(pck_path, addToProject = true)` | Adds a pack file's contents to the index. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `get_common_paths(pck_path)` | Returns the folder paths a pack file shares with the index. *untested* |
| int | `change_dir(toDir)` | Moves the listing to a folder, like Directory.change_dir. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `get_current_dir()` | Returns the folder the listing is in. *untested* |
| bool | `current_is_dir()` | Returns true if the last entry returned is a folder. *untested* |
| bool | `dir_exists(path)` | Returns true if the folder exists in the packed files. *untested* |
| bool | `file_exists(path)` | Returns true if the file exists in the packed files. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `get_next()` | Returns the next entry of the listing, or an empty string at the end. *untested* |
| int | `list_dir_begin(skip_navigational = false, skip_hidden = false)` | Starts listing the current folder. *untested* |
| void | `list_dir_end()` | Ends the listing. *untested* |
| int | `get_space_left()` | Stand-in for Directory.get_space_left; not meaningful for packed files. *untested* |
| int | `get_drive_count()` | Stand-in for Directory.get_drive_count; not meaningful for packed files. *untested* |
| int | `get_current_drive()` | Stand-in for Directory.get_current_drive; not meaningful for packed files. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `get_drive(idx)` | Stand-in for Directory.get_drive; not meaningful for packed files. *untested* |
| int | `open(path)` | Stand-in for Directory.open; opens a path in the packed files. *untested* |
| int | `copy(from, to)` | Stand-in for Directory.copy; packed files are read-only. *untested* |
| int | `make_dir(path)` | Stand-in for Directory.make_dir; packed files are read-only. *untested* |
| int | `make_dir_recursive(path)` | Stand-in for Directory.make_dir_recursive; packed files are read-only. *untested* |
| int | `remove(path)` | Stand-in for Directory.remove; packed files are read-only. *untested* |
| int | `rename(from, to)` | Stand-in for Directory.rename; packed files are read-only. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
