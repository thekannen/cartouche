# SpriteBrush

The symbol brush: places terrain symbols such as trees and buildings, singly or by spraying, and owns the registry of every placed symbol by id.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/tools/sprite_brush.gd` · Node: `/root/Editor/VBoxContainer/HBoxContainer/Map_Container/Viewport/Canvas/Sprite_Tools/Paint_Sprite`

## Description

The symbol brush: places terrain symbols such as trees and buildings, singly or by spraying, and owns the registry of every placed symbol by id. Mods use it to place symbols from records, look symbols up by id, or change the brush settings.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [NodePath](https://docs.godotengine.org/en/3.0/classes/class_nodepath.html) | `sprites_layer_path` |  | Path to the symbol layer this brush places symbols into, set in the editor scene. *untested* |
| [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) | `sprites_layer` (onready) | *set at start-up* | The node that holds every placed symbol. *untested* |
| [Canvas](Canvas.md) | `canvas` (onready) | `$"../../../Canvas"` | The map canvas. *untested* |
| [Cursor](Cursor.md) | `cursor` (onready) | `$"../../Cursor"` | The shared brush cursor. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `prev_mouse_pos` |  | The pointer position at the last stamp. *untested* |
| bool | `painting` |  | True while a stroke is in progress. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `paint_origin` |  | Where the current stroke began. *untested* |
| bool | `brush_pressed` |  | True while the brush button is held for a stroke. *untested* |
| float | `brush_scale` | `1.0` | The scale new symbols are placed at. *untested* |
| float | `max_brush_scale` | `1` | The largest allowed symbol scale. *untested* |
| float | `min_brush_scale` | `0.1` | The smallest allowed symbol scale. *untested* |
| float | `min_sqr_distance` | `16` | The squared distance the pointer must travel before a stroke starts stamping. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `serialization_list` | `[]` | The symbols placed in the current stroke, kept for the undo record. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `sprite_set` |  | The textures the brush is currently choosing from. *untested* |
| int | `sprite_id` | `0` | The next id to hand to a new symbol. *untested* |
| int | `sprite_set_id` | *set in code* | Index of the texture in the set that will be stamped next. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `sprite_lookup` | `{}` | Maps symbol ids to the placed symbol nodes. *untested* |
| bool | `single` | `false` | True when one fixed symbol is selected rather than a random set. *untested* |
| float | `radius` | `16` | The collision radius given to new symbols. *untested* |
| bool | `sampling` | `false` | True when new symbols take their colour from the ground beneath them. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `default_sprite_color` | `Color(0.85, 0.8, 0.65)` | The colour used when sampling finds no ground. *untested* |
| int | `custom_color_mode` | `0` | How many custom colour channels the current symbol supports; 0 means none. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `custom_colors` |  | The custom colours applied to new symbols. *untested* |
| [FuncRef](https://docs.godotengine.org/en/3.0/classes/class_funcref.html) | `scale_callback` |  | Called with the new scale whenever the brush size changes. *untested* |
| bool | `mirror` | `false` | True when new symbols are flipped horizontally. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `offset` | `Vector2(0, 0)` | The texture offset given to new symbols. *untested* |
| float | `collision_scale` | `1` | A factor applied to symbol collision size. *untested* |
| float | `brush_intensity` | `1` | How densely the brush stamps while dragging. *untested* |
| float | `sprite_rotation` | `0.0` | The rotation, in radians, given to new symbols. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `type` | `"symbol"` | The symbol layer type new symbols belong to. *untested* |
| int | `custom_z_index` | `0` | The layer index used when a custom layer is enabled. *untested* |
| bool | `custom_z_index_enabled` | `false` | True when new symbols go on the chosen layer instead of the automatic one. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `missing_assets` |  | Texture paths that failed to load during the last map load. *untested* |
| bool | `spray` | `false` | True when the brush sprays many symbols in a circle. *untested* |
| float | `spray_size` | `256` | The diameter of the spray circle. *untested* |
| float | `spray_max_size` | `1024` | The largest allowed spray diameter. *untested* |
| float | `spray_min_size` | `64` | The smallest allowed spray diameter. *untested* |
| float | `spray_size_step` | `2` | How much one step changes the spray diameter. *untested* |
| [FuncRef](https://docs.godotengine.org/en/3.0/classes/class_funcref.html) | `spray_size_callback` |  | Called with the new spray size when it changes. *untested* |
| bool | `outline_allowed` | `false` | True when the current symbol set supports an outline. *untested* |
| float | `outline_width` | `0` | The outline width given to new symbols. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `outline_color` | `Color(1, 1, 1, 1)` | The outline colour given to new symbols. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `sprite_grid` |  | A coarse grid that lists which symbols sit in each map cell, used for collision tests. *untested* |
| int | `grid_width` |  | The number of grid columns. *untested* |
| int | `grid_height` |  | The number of grid rows. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `LandSprite` | *set in code* | The symbol script this brush instantiates. *untested* |
| `brush_scale_step` | `0.05` | The amount one size step changes the brush scale. *untested* |
| `grid_size` | `256` | The side length of one collision grid cell. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `activate()` | Called when the tool becomes the current tool. *untested* |
| void | `deactivate()` | Called when another tool replaces this one. *untested* |
| void | `assign_id(sprite)` | Gives a symbol node the next free id and registers it. *untested* |
| void | `set_spray(enabled)` | Turns spray mode on or off and switches the cursor to match. *untested* |
| void | `set_type(type)` | Sets the symbol layer type used for new symbols. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `save_sprites()` | Returns every placed symbol as save records. *untested* |
| void | `load_sprites(sprites)` | Places a list of symbol records, as when a map is opened. *untested* |
| void | `set_sprite(sprite)` | Selects one fixed texture for the brush. *untested* |
| void | `set_sprite_set(set)` | Selects a set of textures for the brush to pick from at random. *untested* |
| void | `set_sprite_custom_colors(colors)` | Sets the custom colours applied to new symbols and shown on the cursor. *untested* |
| void | `replace_all_custom_colors()` | Applies the current custom colours to every placed symbol. *untested* |
| void | `delete_all_sprites()` | Removes every placed symbol from the map. *untested* |
| void | `set_sprite_radius(radius)` | Sets the collision radius for new symbols. *untested* |
| void | `set_scale_callback(method)` | Registers a function to call when the brush scale changes. *untested* |
| void | `set_mirror(value)` | Sets whether new symbols are flipped. *untested* |
| void | `set_sprite_rotation(value)` | Sets the rotation, in degrees, for new symbols. *untested* |
| void | `handle_input(event)` | Receives mouse events while this tool is current. *untested* |
| void | `update(delta)` | Called every frame while this tool is current, to handle held keys and spraying. *untested* |
| [LandSprite](LandSprite.md) | `paint(mouse_pos, ignore_collisions = true, translation = Vector2(0, 0))` | Places one symbol at a position and returns it. *untested* |
| [LandSprite](LandSprite.md) | `create_sprite(texture, position, rotation, scale)` | Creates a symbol with the given texture, position, rotation and scale, and adds it to the map. *untested* |
| void | `deserialize_sprite(data)` | Rebuilds a symbol from a serialized record, as undo does. *untested* |
| [LandSprite](LandSprite.md) | `load_sprite(data)` | Places one symbol from a save-format record and returns it, or null when it cannot be loaded. (verified: live 2026-11-29) |
| [LandSprite](LandSprite.md) | `embed_sprite(texture, position)` | Adds a symbol whose image is embedded in the map rather than taken from an asset. *untested* |
| void | `delete_sprite(id)` | Removes the symbol with the given id. *untested* |
| void | `move_sprite(id, delta)` | Moves the symbol with the given id by an offset. *untested* |
| void | `set_sprite_position(id, pos)` | Moves the symbol with the given id to an absolute position. *untested* |
| void | `set_sprite_sample(id, sample)` | Sets the sampled ground colour of the symbol with the given id. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `sample(position)` | Returns the ground colour at a map position, or the default symbol colour when there is none. *untested* |
| void | `prev_sprite()` | Selects the previous texture in the set. *untested* |
| void | `next_sprite()` | Selects the next texture in the set. *untested* |
| void | `brush_size_up()` | Makes new symbols one step larger. *untested* |
| void | `brush_size_down()` | Makes new symbols one step smaller. *untested* |
| void | `set_scale(scale)` | Sets the brush scale within its allowed range. *untested* |
| int | `get_z_index(position)` | Returns the layer index a symbol placed at a position would receive. *untested* |
| void | `reset_grid()` | Empties the collision grid and sizes it for the current map. *untested* |
| void | `parse_sprites_to_grid()` | Rebuilds the collision grid from the symbols on the map. *untested* |
| void | `add_to_grid(sprite)` | Registers a symbol in the collision grid. *untested* |
| void | `remove_from_grid(sprite)` | Removes a symbol from the collision grid. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `position2grid(position)` | Returns the grid cell that contains a map position. *untested* |
| void | `set_spray_size(size)` | Sets the spray diameter. *untested* |
| void | `set_spray_size_callback(method)` | Registers a function to call when the spray size changes. *untested* |
| void | `spray_size_up()` | Makes the spray circle one step larger. *untested* |
| void | `spray_size_down()` | Makes the spray circle one step smaller. *untested* |
| void | `set_outline_width(value)` | Sets the outline width for new symbols. *untested* |
| void | `set_outline_color(color)` | Sets the outline colour for new symbols. *untested* |
| void | `reset_outline_cursor()` | Refreshes the cursor preview after the outline settings change. *untested* |

## Notes

Tutorials: [Placing symbols with undo](../../tutorials/placing-symbols-with-undo.md).

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
