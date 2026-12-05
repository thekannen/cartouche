# GridTool

Draws and manages the map's grid, which can be square or hexagonal in either orientation.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/tools/grid_tool.gd`

## Description

Draws and manages the map's grid, which can be square or hexagonal in either orientation. A mod uses it to read or restore grid settings and to redraw the grid after a change.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| float | `line_width` | `4` | Thickness of the grid lines. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `color` | `Color(0, 0, 0, 0.5)` | Colour and opacity of the grid lines. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `grid` |  | The node holding the drawn grid lines. *untested* |
| int | `pattern` | `common.GRID_NONE` | Grid type: none, square, flat hex or pointed hex. (verified: live 2026-11-30) |
| int | `layer` | `0` | Which layer the grid draws on: default, below symbols or water only. (verified: live 2026-11-30) |
| float | `size` | `128` | Size of one grid cell. *untested* |
| float | `half_size` | `64` | Half the cell size. *untested* |
| float | `min_size` | `16` | Smallest allowed cell size. *untested* |
| float | `max_size` | `512` | Largest allowed cell size. *untested* |
| float | `size_step` | `4` | Amount one size_up or size_down call changes the cell size. *untested* |
| [FuncRef](https://docs.godotengine.org/en/3.0/classes/class_funcref.html) | `size_callback` |  | Function called with the new size after size_up or size_down. *untested* |
| bool | `pressed` |  | True while the mouse button is held for dragging the grid. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `prev_position` |  | Cursor position at the previous drag step. *untested* |
| float | `hex_w` | *set in code* | Horizontal factor used for hexagon geometry. *untested* |
| float | `hex_h` | *set in code* | Vertical factor used for hexagon geometry. *untested* |
| float | `half_width` |  | Half the map width, cached for drawing. *untested* |
| float | `half_height` |  | Half the map height, cached for drawing. *untested* |
| float | `hex_size` | *set in code* | Hexagon radius derived from the cell size. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `inv_root_3` | `0.57735026919` | The constant one over the square root of three, used for hexagon spacing. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `activate()` | Called when the tool is selected. *untested* |
| void | `deactivate()` | Called when the tool is left. *untested* |
| void | `set_pattern(id)` | Chooses the grid type and redraws the grid. (verified: live 2026-11-30) |
| void | `set_layer(ID)` | Chooses the layer the grid draws on. *untested* |
| void | `cache_vars()` | Refreshes cached map dimensions used when drawing. *untested* |
| void | `create()` | Draws the grid for the current pattern. (verified: live 2026-11-30) |
| void | `clear()` | Removes the drawn grid lines. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `save()` | Returns the grid settings for saving, or null when no grid exists. (verified: live 2026-11-30) |
| void | `load_data(data)` | Applies saved grid settings. (verified: live 2026-11-30) |
| void | `handle_input(event)` | Receives input events while the tool is active. *untested* |
| void | `update(delta)` | Per-frame update while the tool is active. *untested* |
| void | `create_square_grid()` | Draws a square grid. (verified: live 2026-11-30) |
| void | `create_hex_grid_flat()` | Draws a hexagonal grid with flat-topped cells. (verified: live 2026-11-30) |
| void | `create_hex_column_flat(origin)` | Draws one column of flat-topped hexagons from the given origin. *untested* |
| void | `create_hex_tile_flat(origin)` | Draws one flat-topped hexagon at the given origin. *untested* |
| void | `create_hex_grid_pointed()` | Draws a hexagonal grid with pointed-top cells. (verified: live 2026-11-30) |
| void | `create_hex_row_pointed(origin)` | Draws one row of pointed-top hexagons from the given origin. *untested* |
| void | `create_hex_tile_pointed(origin)` | Draws one pointed-top hexagon at the given origin. *untested* |
| void | `set_color(color)` | Sets the grid colour. *untested* |
| void | `set_width(value)` | Sets the line thickness. *untested* |
| void | `set_size_callback(method)` | Sets the function called when the size changes. *untested* |
| void | `set_size(size)` | Sets the cell size and keeps dependent values in step. *untested* |
| void | `size_up()` | Increases the cell size by one step, up to the maximum. *untested* |
| void | `size_down()` | Decreases the cell size by one step, down to the minimum. *untested* |
| float | `get_half_grid_size()` | Returns half the cell size. *untested* |
| void | `resize(scale)` | Rescales the grid when the map is resized. *untested* |
| void | `extend(anchor)` | Extends the grid to cover newly added map area, from the given anchor. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
