# ContextualPanel

The side panel that holds one settings panel per tool, plus the effects and layers panels.

Extends: [PanelContainer](https://docs.godotengine.org/en/3.0/classes/class_panelcontainer.html) · Script: `scripts/ui/contextual_panel.gd`

## Description

The side panel that holds one settings panel per tool, plus the effects and layers panels. A mod switches panels or reaches a tool's controls through it.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `panel_button` (onready) | `$"/root/Editor/Open_Context_Panel"` | The button that opens and closes the side panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `fx_button` (onready) | `$HBoxContainer/Panel_V/Panel_Buttons/FX_Button` | The button that switches to the effects panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `tool_button` (onready) | `$HBoxContainer/Panel_V/Panel_Buttons/Tool_Button` | The button that switches to the current tool's panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `layers_button` (onready) | `$HBoxContainer/Panel_V/Panel_Buttons/Layers_Button` | The button that switches to the layers panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `fx_panel` (onready) | `$HBoxContainer/Panel_V/FX_Scroll/Margin/FX_Panel` | The effects panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `layers_panel` (onready) | `$HBoxContainer/Panel_V/Layers_Panel` | The layers panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `water_panel` (onready) | `$HBoxContainer/Panel_V/Water_Panel` | The water panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `wizard_panel` (onready) | `$HBoxContainer/Panel_V/Wizard_Panel` | The wizard panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `warlock_panel` (onready) | `$HBoxContainer/Panel_V/Warlock_Panel` | The warlock panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `paint_landmass_panel` (onready) | `$HBoxContainer/Panel_V/Paint_Landmass_Panel` | The paint landmass panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `erase_landmass_panel` (onready) | `$HBoxContainer/Panel_V/Erase_Landmass_Panel` | The erase landmass panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `magic_landmass_panel` (onready) | `$HBoxContainer/Panel_V/Magic_Landmass_Panel` | The magic landmass panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `landmass_lasso_panel` (onready) | `$HBoxContainer/Panel_V/Landmass_Lasso_Panel` | The landmass lasso panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `ground_color_panel` (onready) | `$HBoxContainer/Panel_V/Ground_Color_Panel` | The ground colour panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `water_color_panel` (onready) | `$HBoxContainer/Panel_V/Water_Color_Panel` | The water colour panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `river_panel` (onready) | `$HBoxContainer/Panel_V/River_Panel` | The river panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `lake_panel` (onready) | `$HBoxContainer/Panel_V/Lake_Panel` | The lake panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `freshwater_brush_panel` (onready) | `$HBoxContainer/Panel_V/Freshwater_Brush_Panel` | The freshwater brush panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `erase_freshwater_panel` (onready) | `$HBoxContainer/Panel_V/Erase_Freshwater_Panel` | The erase freshwater panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `sprite_panel` (onready) | `$HBoxContainer/Panel_V/Sprite_Panel` | The symbol panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `sprite_eraser_panel` (onready) | `$HBoxContainer/Panel_V/Sprite_Eraser_Panel` | The symbol eraser panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `move_sprite_panel` (onready) | `$HBoxContainer/Panel_V/Move_Sprite_Scroll/Move_Sprite_Panel` | The move symbol panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `path_panel` (onready) | `$HBoxContainer/Panel_V/Path_Panel` | The path panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `territory_panel` (onready) | `$HBoxContainer/Panel_V/Territory_Panel` | The territory panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `label_panel` (onready) | `$HBoxContainer/Panel_V/Label_Scroll/Label_Margin/Label_Panel` | The label panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `box_panel` (onready) | `$HBoxContainer/Panel_V/Box_Panel` | The box panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `windrose_panel` (onready) | `$HBoxContainer/Panel_V/Windrose_Panel` | The windrose panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `trace_panel` (onready) | `$HBoxContainer/Panel_V/Trace_Panel` | The trace image panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `grid_panel` (onready) | `$HBoxContainer/Panel_V/Grid_Panel` | The grid panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `frame_panel` (onready) | `$HBoxContainer/Panel_V/Frame_Panel` | The frame panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `scale_creator_panel` (onready) | `$HBoxContainer/Panel_V/Scale_Creator_Scroll/Margin/Scale_Cr…` | The scale bar panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `measuring_panel` (onready) | `$HBoxContainer/Panel_V/Measuring_Panel` | The measuring panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `pan_panel` (onready) | `$HBoxContainer/Panel_V/Pan_Panel` | The pan panel. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `current_panel` |  | The panel currently showing. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `current_tool_panel` |  | The tool panel most recently shown for a tool. *untested* |

## Enums

| Name | Values | Description |
| --- | --- | --- |
| `PanelType` | `FX, LAYERS, WATER, WIZARD, WARLOCK, PAINT_LANDMASS, ERASE_LANDMASS, MAGIC_LANDMASS, LANDMASS_LASSO, GROUND_COLOR, WATER_COLOR, RIVER, LAKE, FRESHWATER_BRUSH, ERASE_FRESHWATER, SPRITE, SPRITE_ERASER, MOVE_SPRITE, PATH, TERRITORY, LABEL, BOX, WINDROSE, TRACE, GRID, FRAME, SCALE, MEASURING, PAN` | Enum naming each panel the side panel can show, such as FX, LAYERS, WATER and PAN. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Sets up the side panel and its child panels once the editor is ready. *untested* |
| void | `update_theme()` | Refreshes the side panel's look after the UI skin changes. *untested* |
| void | `switch(panel)` | Switches the side panel to the given panel. *untested* |
| void | `set_panel(panel)` | Shows the given panel and hides the others. *untested* |
| void | `set_fx_panel()` | Shows the effects panel. *untested* |
| void | `set_tool_panel(panel)` | Shows the given tool's panel and remembers it. *untested* |
| void | `show_tool_panel(type)` | Shows the tool panel for the given PanelType value. *untested* |
| void | `hide_tool_panel()` | Hides the current tool panel. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
