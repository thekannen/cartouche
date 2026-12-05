# Common

A helper autoload with static functions for loading textures and name lists, comparing layer bits, resizing anchors, and blending images.

Extends: [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) · Script: `scripts/common.gd` · Node: `/root/common`

## Description

A helper autoload with static functions for loading textures and name lists, comparing layer bits, resizing anchors, and blending images. It also defines the symbol layer masks and the anchor and grid enums. Mods call it for the same tasks.

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `soft_noise_script` | *set in code* | The noise script used by the brush helpers. *untested* |
| `white_color` | `Color(1, 1, 1)` | Plain white. *untested* |
| `black_color` | `Color(0, 0, 0)` | Plain black. *untested* |
| `selected_color` | `Color(0.0, 0.75, 1.0)` | The highlight colour for selected objects. *untested* |
| `hidpi_scale` | `1.375` | Interface scale on high-density displays. *untested* |
| `hidpi_scale_s` | `1.125` | Smaller interface scale on high-density displays. *untested* |
| `SYMBOL_LAYER` | `1` | Layer mask bit for ordinary symbols. *untested* |
| `TREE_LAYER` | `2` | Layer mask bit for trees. *untested* |
| `MOUNTAIN_LAYER` | `4` | Layer mask bit for mountains. *untested* |
| `ALL_LAYER` | `7` | Layer mask with every symbol kind set. *untested* |
| `layer_lookup` | *set in code* | Maps a symbol kind name to its layer mask bit. *untested* |
| `file_error_lookup` | *set in code* | Maps common file error codes to a message for the user. *untested* |

## Enums

| Name | Values | Description |
| --- | --- | --- |
| `ANCHOR` | `ANCHOR_NW, ANCHOR_N, ANCHOR_NE, ANCHOR_W, ANCHOR_C, ANCHOR_E, ANCHOR_SW, ANCHOR_S, ANCHOR_SE` | Enum of nine anchor positions from ANCHOR_NW to ANCHOR_SE, used when resizing a map. *untested* |
| `GRID` | `GRID_NONE, GRID_SQUARE, GRID_FLAT_HEX, GRID_POINTED_HEX` | Enum of grid types: none, square, flat hex and pointed hex. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `static get_anchor_offset(anchor, old_size, new_size)` | Returns how far the old content moves when a map is resized with the given anchor. *untested* |
| bool | `static dir_exists(path, use_pck = false)` | Returns true if a folder exists, on disk or inside the game's packed files. *untested* |
| [Texture](https://docs.godotengine.org/en/3.0/classes/class_texture.html) | `static load_texture(path, flags)` | Loads an image file as a texture and registers it in the texture caches. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `static load_pngs(path, extension, use_pck = false, flags = …)` | Loads every image of one extension in a folder, including subfolders, and returns the textures. *untested* |
| void | `static merge_dictionary(destination, source)` | Copies every entry of the source dictionary into the destination. *untested* |
| void | `static load_pngs_into_dictionary(dictionary, path, extension, use_pck = false, flags = …)` | Loads the images in a folder into a dictionary keyed by file name. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `static load_directory_contents(path, extension = null, use_pck = false)` | Loads every resource in a folder and returns them in an array. *untested* |
| void | `static load_directory_contents_into_dictionary(dictionary, path, extension = null, use_pck = false)` | Loads the resources in a folder into a dictionary keyed by file name. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `static load_directory_paths_as_dictionary(path, extension = null)` | Returns the files in a folder as a dictionary mapping name to full path. *untested* |
| void | `static load_name_files_into_dictionary(dictionary, path, use_pck = false)` | Loads the name list files in a folder into a dictionary keyed by file name. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `static load_names(csv_file)` | Reads a name list file and returns two lists, one per column. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `static get_subdirectories(path)` | Returns the names of the folders directly inside a path. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `static get_directory_contents(path, extension = null, subfolder = "")` | Returns the file names in a folder, including subfolders, optionally filtered by extension. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `static interpolate_brush_points(p1, p2, interval)` | Returns evenly spaced points between two brush positions. *untested* |
| void | `static stamp(destination, source, s_rect, offset)` | Blends part of a source image onto a destination image at an offset. *untested* |
| float | `static separate(source, level)` | Returns 1 if the value reaches the level, otherwise 0. *untested* |
| void | `static level_alpha(destination, source, level)` | Writes a copy of an image whose alpha is cut to fully on or off at a level. *untested* |
| void | `static raise_alpha_noised(mask, brush, s_rect, offset)` | Raises a mask's alpha with a brush image, adding noise at the edge. *untested* |
| void | `static lower_alpha_noised(mask, brush, s_rect, offset)` | Lowers a mask's alpha with a brush image, adding noise at the edge. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `static parse_color_array(string)` | Converts a text list of colours into an array of Color values. *untested* |
| [Rect2](https://docs.godotengine.org/en/3.0/classes/class_rect2.html) | `static vector2rect(var vec1, var vec2)` | Returns the rectangle spanned by two points. *untested* |
| [Rect2](https://docs.godotengine.org/en/3.0/classes/class_rect2.html) | `static patch2rect(var patch)` | Returns the rectangle described by a nine-patch margin entry. *untested* |
| bool | `static bit_check(data, mask)` | Returns true if the data has any bit of the mask set. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `static error2string(var error)` | Returns a readable message for an error code. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `static get_font_name(var font)` | Returns the display name of a font. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `static serialize_sprites(var sprites)` | Returns undo-ready serialized copies of the given symbol nodes. (verified: live 2026-11-29) |

## Notes

Tutorials: [Placing symbols with undo](../../tutorials/placing-symbols-with-undo.md).

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
