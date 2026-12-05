# Canvas

The map itself: it holds every layer (water, land, paths, symbols, regions, labels, overlay), a reference to every tool, and the undo history.

Extends: [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) · Script: `scripts/canvas.gd` · Node: `/root/Editor/VBoxContainer/HBoxContainer/Map_Container/Viewport/Canvas`

## Description

The map itself: it holds every layer (water, land, paths, symbols, regions, labels, overlay), a reference to every tool, and the undo history. Mods reach nearly everything on the map through it, select tools with its on_ methods, and add undo steps through history.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [History](History.md) | `history` (onready) | *set at start-up* | The undo history for this map. *untested* |
| [Water](Water.md) | `water` (onready) | `$Water` | The water layer. *untested* |
| [Landmass](Landmass.md) | `landmass` (onready) | `$Landmass` | The land layer, holding the land mask, ground colours and coastline. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `paths` (onready) | `$Paths` | The layer that holds path nodes. *untested* |
| [YSort](https://docs.godotengine.org/en/3.0/classes/class_ysort.html) | `sprites` (onready) | `$Sprites` | The layer that holds placed symbols, trees and mountains. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `grid` (onready) | `$Grid` | The layer that holds the grid lines. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `boxes` (onready) | `$Boxes` | The layer that holds boxes. *untested* |
| [LabelTool](LabelTool.md) | `labels` (onready) | `$Labels` | The label layer, which is also the label tool. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `overlay` (onready) | `$Overlay` | The overlay layer that holds the frame, scale bar and trace image. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `rasterizer_container` (onready) | `$Rasterizer_Container` | The container for the rasterizer. *untested* |
| [Rasterizer](Rasterizer.md) | `rasterizer` (onready) | `$Rasterizer_Container/Rasterizer` | The rasterizer node. *untested* |
| [PaintLandmass](PaintLandmass.md) | `paint_landmass` (onready) | `$Landmass/Paint_Landmass` | The land painting tool. *untested* |
| [EraseLandmass](EraseLandmass.md) | `erase_landmass` (onready) | `$Landmass/Erase_Landmass` | The land eraser tool. *untested* |
| [RaiseLandmass](RaiseLandmass.md) | `raise_landmass` (onready) | `$Landmass/Raise_Landmass` | The tool that raises or lowers land. *untested* |
| [LandmassLasso](LandmassLasso.md) | `landmass_lasso` (onready) | `$Landmass/Landmass_Lasso` | The land lasso tool. *untested* |
| [PaintGround](PaintGround.md) | `paint_ground` (onready) | `$Landmass/Paint_Ground` | The ground colour brush. *untested* |
| [PaintWater](PaintWater.md) | `paint_water` (onready) | `$Water_Tools/Paint_Water` | The water colour brush. *untested* |
| [SpriteBrush](SpriteBrush.md) | `paint_sprite` (onready) | `$Sprite_Tools/Paint_Sprite` | The symbol, tree and mountain brush. *untested* |
| [SpriteEraser](SpriteEraser.md) | `erase_sprite` (onready) | `$Sprite_Tools/Erase_Sprite` | The symbol eraser. *untested* |
| [MoveSprite](MoveSprite.md) | `move_sprite` (onready) | `$Sprite_Tools/Move_Sprite` | The symbol move and edit tool. *untested* |
| [RiverTool](RiverTool.md) | `river_tool` (onready) | `$Rasterizer_Tools/River_Tool` | The river tool. *untested* |
| [LakeTool](LakeTool.md) | `lake_tool` (onready) | `$Landmass/Lake_Tool` | The lake tool. *untested* |
| [FreshwaterBrush](FreshwaterBrush.md) | `freshwater_brush` (onready) | `$Landmass/Freshwater_Brush` | The freshwater brush. *untested* |
| [EraseFreshwater](EraseFreshwater.md) | `erase_freshwater` (onready) | `$Landmass/Erase_Freshwater` | The freshwater eraser. *untested* |
| [DrawPath](DrawPath.md) | `draw_path` (onready) | `$Path_Tools/Draw_Path` | The path drawing tool. *untested* |
| [MovePath](MovePath.md) | `move_path` (onready) | `$Path_Tools/Move_Path` | The path move and edit tool. *untested* |
| [TerritoryTool](TerritoryTool.md) | `territory_tool` (onready) | `$Territories` | The region tool, which is also the region layer. *untested* |
| [LabelTool](LabelTool.md) | `label_tool` (onready) | `$Labels` | The label tool. *untested* |
| [MoveLabel](MoveLabel.md) | `move_label` (onready) | `$Label_Tools/Move_Label` | The label move tool. *untested* |
| [BoxTool](BoxTool.md) | `box_tool` (onready) | `$Label_Tools/Box_Tool` | The box tool. *untested* |
| [WindroseTool](WindroseTool.md) | `windrose_tool` (onready) | `$Water_Tools/Windrose_Tool` | The compass rose tool. *untested* |
| [MoveWindrose](MoveWindrose.md) | `move_windrose` (onready) | `$Water_Tools/Move_Windrose` | The compass rose move tool. *untested* |
| [TraceTool](TraceTool.md) | `trace_tool` (onready) | `$Overlay_Tools/Trace_Tool` | The trace image tool. *untested* |
| [GridTool](GridTool.md) | `grid_tool` (onready) | `$Overlay_Tools/Grid_Tool` | The grid tool. *untested* |
| [FrameTool](FrameTool.md) | `frame_tool` (onready) | `$Overlay_Tools/Frame_Tool` | The map frame tool. *untested* |
| [ScaleCreator](ScaleCreator.md) | `scale_creator` (onready) | `$Overlay_Tools/Scale_Creator` | The scale bar tool. *untested* |
| [MeasuringTool](MeasuringTool.md) | `measuring_tool` (onready) | `$Overlay_Tools/Measuring_Tool` | The measuring tool. *untested* |
| [PanTool](PanTool.md) | `pan_tool` (onready) | `$Misc/Pan` | The pan tool. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `screen_rect` (onready) | `$FX/ScreenRect` | The full-map rectangle that carries the vignette and colour grading effects. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `frame` (onready) | `$Overlay/Frame` | The map frame image. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `map_scale` (onready) | `$Overlay/Scale` | The node that holds the scale bar. *untested* |
| [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) | `trace_image` (onready) | `$Overlay/Trace_Image` | The trace image shown under the map. *untested* |
| [Cursor](Cursor.md) | `cursor` (onready) | `$Cursor` | The brush cursor. *untested* |
| [Polygon2D](https://docs.godotengine.org/en/3.0/classes/class_polygon2d.html) | `screen` (onready) | `$Screen` | The background shape that fills the area outside the map. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `last` (onready) | `$Last` | The node that holds the selected-area helper. *untested* |
| [SelectedArea](SelectedArea.md) | `selected_area` (onready) | `$Last/Selected_Area` | The selection box used when creating a detail map. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `current_tool` |  | The tool that currently receives input, or null when none is active. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `size` | `Vector2(1156, 720)` | The map size in pixels. *untested* |
| bool | `panning` | `false` | True while the user is panning the view, which pauses tool input. *untested* |
| bool | `is_resizing` | `false` | True while the window is being resized. *untested* |
| bool | `is_resizing_post_frame` | `false` | True for the frame after a window resize ends. *untested* |
| float | `vignette_strength` |  | The current vignette strength. *untested* |
| float | `old_vignette_strength` |  | The vignette strength at the last recorded undo step. *untested* |
| [Gradient](https://docs.godotengine.org/en/3.0/classes/class_gradient.html) | `screen_gradient` |  | The gradient used for colour grading. *untested* |
| [GradientTexture](https://docs.godotengine.org/en/3.0/classes/class_gradienttexture.html) | `screen_gradient_texture` |  | The texture made from the colour grading gradient. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `reset()` | Resets the canvas and its layers to the size set in size, for a new or freshly opened map. *untested* |
| void | `resize()` | Scales the canvas and every layer's contents to the new size. *untested* |
| void | `extend(anchor)` | Grows or crops the map to size, keeping the content at the given anchor position. *untested* |
| void | `post_change_map_size()` | Rebuilds land history and the symbol grid after the map size changes. *untested* |
| void | `translate_children(parent, offset)` | Moves every child of a layer node by an offset. *untested* |
| void | `rect_translate_children(parent, offset)` | Moves every Control child of a node by an offset. *untested* |
| void | `scale_children(parent, scale)` | Scales the position and scale of every child of a node. *untested* |
| void | `handle_input(event)` | Passes an input event to the current tool, unless the view is being panned. (verified: live 2026-11-29) |
| void | `set_tool(new_tool)` | Makes the given tool current, deactivating the previous one. (verified: live 2026-11-30) |
| void | `unset_tool()` | Deactivates the current tool and leaves none selected. (verified: live 2026-11-30) |
| void | `on_undo()` | Undoes the latest history record and lets the current tool react. (verified: live 2026-11-29) |
| void | `on_redo()` | Redoes the latest undone history record and lets the current tool react. (verified: live 2026-11-29) |
| void | `setup_export()` | Prepares labels and the trace image for rendering an export. *untested* |
| void | `revert_export()` | Restores labels and the trace image after an export. *untested* |
| void | `on_paint_landmass()` | Selects the land painting tool. (verified: live 2026-11-30) |
| void | `on_paint_ground()` | Selects the ground colour brush. (verified: live 2026-11-30) |
| void | `on_paint_water()` | Selects the water colour brush. *untested* |
| void | `on_generate(density, roughness, pattern, _seed)` | Runs the land generator with density, roughness, pattern and seed; the Wizard panel normally calls it. *untested* |
| void | `on_erase_landmass()` | Selects the land eraser. (verified: live 2026-11-30) |
| void | `on_carve_river()` | Selects the river tool. (verified: live 2026-11-30) |
| void | `on_lake()` | Selects the lake tool. (verified: live 2026-11-30) |
| void | `on_freshwater_brush()` | Selects the freshwater brush. (verified: live 2026-11-30) |
| void | `on_erase_freshwater()` | Selects the freshwater eraser. *untested* |
| void | `on_raise_landmass()` | Selects the land tool in raise mode. (verified: live 2026-11-30) |
| void | `on_lower_landmass()` | Selects the land tool in lower mode. *untested* |
| void | `on_landmass_lasso()` | Selects the land lasso. (verified: live 2026-11-30) |
| void | `on_paint_sprites(radius)` | Selects the symbol brush and sets its radius. (verified: live 2026-11-29) |
| void | `on_draw_path()` | Selects the path drawing tool. *untested* |
| void | `on_label()` | Selects the label tool. (verified: live 2026-11-30) |
| void | `on_box()` | Selects the box tool. *untested* |
| void | `on_move_label()` | Selects the label move tool. *untested* |
| void | `on_windrose()` | Selects the compass rose tool. *untested* |
| void | `on_move_windrose()` | Selects the compass rose move tool. *untested* |
| void | `on_erase_sprites()` | Selects the symbol eraser. *untested* |
| void | `on_move_sprite()` | Selects the symbol move tool. *untested* |
| void | `on_move_path()` | Selects the path move tool. *untested* |
| void | `on_territory_tool()` | Selects the region tool; press its toolbar button instead when the tool's side panel must be set up too. *untested* |
| void | `on_trace()` | Selects the trace image tool. *untested* |
| void | `on_grid()` | Selects the grid tool. *untested* |
| void | `on_frame()` | Selects the frame tool. *untested* |
| void | `on_scale_creator()` | Selects the scale bar tool. *untested* |
| void | `on_measuring()` | Selects the measuring tool. *untested* |
| void | `on_pan()` | Selects the pan tool. (verified: live 2026-11-30) |
| void | `on_water_layer_toggled(button_pressed)` | Shows or hides the water layer. *untested* |
| void | `on_land_layer_toggled(button_pressed)` | Shows or hides the land layer. *untested* |
| void | `on_paths_layer_toggled(button_pressed)` | Shows or hides the path layer. *untested* |
| void | `on_symbols_layer_toggled(button_pressed)` | Shows or hides the symbol layer. *untested* |
| void | `on_territories_layer_toggled(button_pressed)` | Shows or hides the region layer. *untested* |
| void | `on_labels_layer_toggled(button_pressed)` | Shows or hides the label and box layer. *untested* |
| void | `on_overlay_layer_toggled(button_pressed)` | Shows or hides the grid and overlay layer. *untested* |
| void | `on_vignette_opacity(value)` | Sets the vignette strength shown on the map; it records no undo step. *untested* |
| void | `record_vignette_strength_history()` | Adds an undo step for the vignette change since the last one. *untested* |
| void | `fix_sprite_grid()` | Rebuilds the symbol brush's lookup grid from the symbols on the map. *untested* |
| void | `set_unlock_symbol_scale_limits(value)` | Widens or restores the symbol brush and move tool scale limits. *untested* |
| void | `set_color_filters(offsets, colors)` | Sets the colour grading ramp from lists of offsets and colours. *untested* |
| void | `set_color_filters_strength(value)` | Sets how strongly the colour grading is mixed in. *untested* |

## Notes

Tutorials: [Reading the map](../../tutorials/reading-the-map.md), [Surviving Wonderdraft updates](../../tutorials/surviving-wonderdraft-updates.md).

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
